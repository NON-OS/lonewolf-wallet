// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later
#![cfg(unix)]

//! What the node of the stop tests answers, and the transactions it took.

use std::path::PathBuf;

use serde_json::{json, Value};

use super::pending::{self, Marker};
use crate::keys::seal::{hex, unhex};

/// The request held: the last read before signing, a signed transaction
/// lost on its way, one taken whose answer never comes, or the first
/// question for its receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hold {
    Balance,
    SendLost,
    SendTaken,
    Receipt,
    Never,
}

/// A signed transaction the node took, and the marker on disk when it came.
pub struct Sent {
    pub nonce: u64,
    pub hash: String,
    pub marker: Option<Marker>,
}

pub struct State {
    pub hold: Hold,
    /// Whether a transaction taken is mined at once.
    pub mine: bool,
    pub count: u64,
    pub sent: Vec<Sent>,
    pub mined: Vec<String>,
    pub dir: PathBuf,
    pub from: [u8; 20],
}

/// Whether `step` is the one held, held once.
fn held(s: &mut State, step: Hold) -> bool {
    s.hold == step && std::mem::replace(&mut s.hold, Hold::Never) == step
}

/// The answer to `ask`, or none for the request held.
pub fn answer(s: &mut State, ask: &Value) -> Option<Value> {
    let (method, params) = (ask["method"].as_str().unwrap(), &ask["params"]);
    Some(match method {
        "eth_chainId" => json!("0x1"),
        "eth_feeHistory" => {
            json!({"baseFeePerGas": ["0x3b9aca00"], "reward": [["0x5f5e100", "0x5f5e100", "0x5f5e100"]]})
        }
        "eth_estimateGas" => json!("0x5208"),
        "eth_getBalance" if held(s, Hold::Balance) => return None,
        "eth_getBalance" => json!("0xde0b6b3a7640000"),
        "eth_getTransactionCount" if params[1] == "latest" => json!(format!("0x{:x}", s.count)),
        "eth_getTransactionCount" => {
            let next = s.sent.iter().map(|t| t.nonce.saturating_add(1)).max().unwrap_or(0).max(s.count);
            json!(format!("0x{next:x}"))
        }
        "eth_sendRawTransaction" if held(s, Hold::SendLost) => return None,
        "eth_sendRawTransaction" => {
            let raw = unhex(params[0].as_str().unwrap().trim_start_matches("0x")).unwrap();
            let hash = format!("0x{}", hex(&stark8::keccak::keccak256(&raw)));
            let marker = pending::read(&s.dir, &s.from).unwrap();
            s.sent.push(Sent { nonce: nonce_of(&raw), hash: hash.clone(), marker });
            if s.mine {
                s.count = s.count.max(nonce_of(&raw).saturating_add(1));
                s.mined.push(hash.clone());
            }
            if held(s, Hold::SendTaken) {
                return None;
            }
            json!(hash)
        }
        "eth_getTransactionReceipt" if held(s, Hold::Receipt) => return None,
        "eth_getTransactionReceipt" if s.mined.iter().any(|h| *h == params[0]) => json!({
            "transactionHash": params[0], "blockHash": format!("0x{}", "11".repeat(32)),
            "blockNumber": "0x10", "status": "0x1", "gasUsed": "0x5208"}),
        "eth_getTransactionReceipt" => Value::Null,
        other => panic!("the node was not asked {other} in a send"),
    })
}

/// The nonce of a signed EIP-1559 transaction: 0x02, a list, the chain id,
/// then the nonce.
fn nonce_of(raw: &[u8]) -> u64 {
    let skip = |b: &[u8]| -> usize { usize::from(b[0]).saturating_sub(0xf6).max(1) };
    let list = &raw[1..];
    let items = &list[skip(list)..];
    let nonce = &items[skip(items)..];
    match nonce[0] {
        0x80 => 0,
        b @ 0..=0x7f => u64::from(b),
        b => nonce[1..=usize::from(b).saturating_sub(0x80)].iter().fold(0, |n, d| n.wrapping_shl(8) | u64::from(*d)),
    }
}
