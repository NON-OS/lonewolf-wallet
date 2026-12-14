// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A pool on a node on this machine for the tests of forged logs: what the
//! pool keeps, answered to `eth_call` one by one or through Multicall3, and
//! the logs the node chooses to give, honest or not.

use serde_json::{json, Value};
use shielded_pool_core::field::Word;
use shielded_pool_core::record::Record;
use shielded_pool_core::scan::{Paid, Settled};
use stark8::keccak::keccak256;

use super::forged_at::{pool_at, within};
use super::{FROM_BLOCK, POOL};
use crate::cmd::read::selector;
use crate::keys::seal::{hex, unhex};
use crate::net::fake_node::{ok, serve};

/// What the pool really holds.
#[derive(Clone)]
pub struct Pool {
    pub count: u64,
    pub tail: u64,
    pub roots: Vec<Word>,
    pub queued: Vec<Word>,
}

pub fn word(x: u64) -> Vec<u8> {
    [vec![0u8; 24], x.to_be_bytes().to_vec()].concat()
}

fn padded(b: &[u8]) -> Vec<u8> {
    let mut v = b.to_vec();
    v.resize(b.len().div_ceil(32).wrapping_mul(32), 0);
    v
}

fn log(signature: &str, index: u64, at: u64, data: Vec<u8>) -> Value {
    log_in(FROM_BLOCK.wrapping_add(1), signature, index, at, data)
}

fn log_in(block: u64, signature: &str, index: u64, at: u64, data: Vec<u8>) -> Value {
    json!({"address": format!("0x{}", hex(&POOL)), "topics": [format!("0x{}", hex(&keccak256(signature.as_bytes()))),
           format!("0x{}", hex(&word(index)))], "data": format!("0x{}", hex(&data)),
           "blockNumber": format!("0x{block:x}"), "logIndex": format!("0x{at:x}"),
           "transactionHash": format!("0x{}", "07".repeat(32)), "removed": false})
}

pub fn pay_log(p: &Paid) -> Value {
    pay_log_in(FROM_BLOCK.wrapping_add(1), p)
}

/// The `Pay` log of `p` in `block`.
pub fn pay_log_in(block: u64, p: &Paid) -> Value {
    let data = [p.cm.to_vec(), [vec![0; 12], p.asset.to_vec()].concat(), word(0x60), word(p.payment.len() as u64)];
    log_in(block, "Pay(uint256,bytes32,address,bytes)", p.index, p.index, [data.concat(), padded(&p.payment)].concat())
}

pub fn transfer_log(s: &Settled) -> Value {
    let rec = padded(&s.record);
    let mut d = [word(0x40), word((rec.len() as u64).wrapping_add(0x60)), word(s.record.len() as u64), rec].concat();
    d.extend(word(s.idx.len() as u64));
    s.idx.iter().for_each(|i| d.extend(word(*i)));
    let n = u64::from(Record::decode(&s.record).unwrap().insert_index);
    log("Transfer(uint256,bytes,uint256[])", n, n.wrapping_add(1000), d)
}

/// The word the pool answers to the call `data`.
fn answer(p: &Pool, data: &[u8]) -> Vec<u8> {
    let arg = data.get(28..36).map_or(0, |b| u64::from_be_bytes(b.try_into().unwrap()) as usize);
    let s = &data[..4];
    match () {
        _ if s == selector("count()") => word(p.count),
        _ if s == selector("tail()") => word(p.tail),
        _ if s == selector("root(uint256)") => p.roots.get(arg).map_or(vec![0; 32], |w| w.to_vec()),
        _ if s == selector("queued(uint256)") => p.queued.get(arg).map_or(vec![0; 32], |w| w.to_vec()),
        _ => vec![0; 32],
    }
}

/// The answer of `aggregate((address,bytes)[])` of Multicall3 to `data`.
fn aggregate(p: &Pool, data: &[u8]) -> Vec<u8> {
    let (add, mul) = (usize::wrapping_add, usize::wrapping_mul);
    let at = |i: usize| u64::from_be_bytes(data[add(i, 24)..add(i, 32)].try_into().unwrap()) as usize;
    let (base, n) = (68, at(36));
    let mut out = [word(1), word(0x40), word(n as u64)].concat();
    (0..n).for_each(|i| out.extend(word(add(mul(n, 32), mul(i, 64)) as u64)));
    for i in 0..n {
        let call = add(base, at(add(base, mul(i, 32))));
        let len = at(add(call, 64));
        out.extend(word(32));
        out.extend(answer(p, &data[add(call, 96)..add(add(call, 96), len)]));
    }
    out
}

/// The reply of a node of `pool` at block `head` that gives `pays` and
/// `transfers` as its logs.
pub fn reply(pool: &Pool, logs: (&[Value], &[Value]), head: u64, ask: &Value) -> Value {
    let pay_topic = format!("0x{}", hex(&keccak256(b"Pay(uint256,bytes32,address,bytes)")));
    let params = &ask["params"];
    ok(
        ask,
        match ask["method"].as_str().unwrap() {
            "eth_chainId" => json!("0x1"),
            "eth_blockNumber" => json!(format!("0x{head:x}")),
            "eth_getLogs" if params[0]["topics"][0] == pay_topic.as_str() => json!(within(logs.0, &params[0])),
            "eth_getLogs" => json!(within(logs.1, &params[0])),
            "eth_call" => {
                let pool = &pool_at(pool, logs, &params[1]);
                let data = unhex(params[0]["data"].as_str().unwrap().trim_start_matches("0x")).unwrap();
                let to = params[0]["to"].as_str().unwrap().to_ascii_lowercase();
                let multi = to == format!("0x{}", hex(&super::multicall::MULTICALL3));
                json!(format!("0x{}", hex(&if multi { aggregate(pool, &data) } else { answer(pool, &data) })))
            }
            other => panic!("the pool node was not asked {other}"),
        },
    )
}

/// A node of `pool` that gives `pays` and `transfers` as its logs.
pub fn node(pool: Pool, pays: Vec<Value>, transfers: Vec<Value>) -> String {
    serve(move |ask| Some(reply(&pool, (&pays, &transfers), FROM_BLOCK.wrapping_add(10), ask))).0
}
