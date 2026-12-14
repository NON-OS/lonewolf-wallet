// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! After every read of the pool, the tree the wallet built from the events
//! of one node is held to the pool itself, at that node and at a second
//! one: the root the pool keeps for that count, the count, and the oldest
//! 64 payments still waiting in the queue, of every wallet alike, so which
//! are asked never depends on which are of this wallet. A node that hid an
//! event, made one up, held back the newest transfers or mixed nodes mid
//! read cannot match all three: the read is refused before anything is
//! shown or signed. Where the route has more than one node, a second answer
//! is required. Each node is asked all of it in one call, at one block.

use serde_json::{json, Value};
use shield_pool_wallet::Session;

use super::{multicall, POOL};
use crate::cmd::read::selector;
use crate::keys::eth::checksummed;
use crate::keys::seal::{hex, unhex};
use crate::net::Rpc;

const HIDDEN: &str = "The events a node gave do not build the tree the pool holds: a node hid or made up \
                      events. Nothing was shown or signed; run it again.";
const MOVED: &str = "Two nodes count a different number of transfers in the pool: a node held back the newest, \
                     or one landed while reading. Nothing was shown or signed; run it again.";

/// The data of a call to the pool of `signature`, with one word argument if any.
fn pool_data(signature: &str, arg: Option<u64>) -> Vec<u8> {
    let mut data = selector(signature);
    if let Some(a) = arg {
        data.extend([0u8; 24]);
        data.extend(a.to_be_bytes());
    }
    data
}

/// The answer of `aggregate` held to `want` in order: the first word that
/// differs names why.
fn check(v: &Value, want: &[(Vec<u8>, &str)]) -> Result<(), String> {
    let bytes = v.as_str().and_then(|s| s.strip_prefix("0x")).and_then(|h| unhex(h).ok()).ok_or(HIDDEN)?;
    let words = multicall::decode(&bytes, want.len()).ok_or(HIDDEN)?;
    match words.iter().zip(want).find(|(got, (w, _))| got.as_slice() != w.as_slice()) {
        Some((_, (_, why))) => Err(String::from(*why)),
        None => Ok(()),
    }
}

/// The words of `call` from this node and, where the route has two, another.
fn agreed(rpc: &mut Rpc, call: Value, want: &[(Vec<u8>, &str)]) -> Result<(), String> {
    check(&rpc.call("eth_call", call.clone())?, want)?;
    match rpc.second("eth_call", call)? {
        Some(other) => check(&other, want),
        None => Ok(()),
    }
}

fn count_word(count: u64) -> Vec<u8> {
    let mut w = vec![0u8; 24];
    w.extend(count.to_be_bytes());
    w
}

/// The most waiting payments held to the pool in one read.
pub const CHECKED: usize = 64;

/// The queue indices a read holds to the pool: the oldest `CHECKED` that
/// wait, whoever they pay. The set is the same for every wallet.
pub fn asked(waiting: &[u64]) -> &[u64] {
    waiting.get(..CHECKED).unwrap_or(waiting)
}

/// Holds the tree of `s` to the pool: its root and count, and the oldest
/// payments that wait in the queue, all read in one call at one block, by
/// two nodes where there are two.
pub fn held(rpc: &mut Rpc, s: &Session) -> Result<(), String> {
    let view = s.parts().1;
    let tree = view.tree();
    let count = tree.count();
    let mut calls = vec![pool_data("root(uint256)", Some(count)), pool_data("count()", None)];
    let mut want = vec![(tree.root().to_vec(), HIDDEN), (count_word(count), MOVED)];
    for i in asked(&view.waiting()) {
        let [leaf, ..] = view.window(&[*i]).ok_or(HIDDEN)?;
        calls.push(pool_data("queued(uint256)", Some(*i)));
        want.push((leaf.to_vec(), HIDDEN));
    }
    let data = format!("0x{}", hex(&multicall::encode(&POOL, &calls)));
    agreed(rpc, json!([{"to": checksummed(&multicall::MULTICALL3), "data": data}, "latest"]), &want)
}

#[cfg(test)]
#[path = "anchor_test.rs"]
mod tests;
