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
//! is required.

use serde_json::{json, Value};
use shield_pool_wallet::Session;

use super::POOL;
use crate::cmd::read::selector;
use crate::keys::eth::checksummed;
use crate::keys::seal::{hex, unhex};
use crate::net::Rpc;

const HIDDEN: &str = "The events a node gave do not build the tree the pool holds: a node hid or made up \
                      events. Nothing was shown or signed; run it again.";
const MOVED: &str = "Two nodes count a different number of transfers in the pool: a node held back the newest, \
                     or one landed while reading. Nothing was shown or signed; run it again.";

/// An `eth_call` to the pool of `signature`, with one word argument if any.
fn pool_call(signature: &str, arg: Option<u64>) -> Value {
    let mut data = selector(signature);
    if let Some(a) = arg {
        data.extend([0u8; 24]);
        data.extend(a.to_be_bytes());
    }
    json!([{"to": checksummed(&POOL), "data": format!("0x{}", hex(&data))}, "latest"])
}

fn word(v: &Value) -> Option<Vec<u8>> {
    unhex(v.as_str()?.strip_prefix("0x")?).ok().filter(|w| w.len() == 32)
}

/// The same word from this node and, where the route has two, another.
fn agreed(rpc: &mut Rpc, call: Value, want: &[u8], why: &str) -> Result<(), String> {
    if word(&rpc.call("eth_call", call.clone())?).as_deref() != Some(want) {
        return Err(String::from(why));
    }
    match rpc.second("eth_call", call)? {
        Some(other) if word(&other).as_deref() != Some(want) => Err(String::from(why)),
        _ => Ok(()),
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
/// payments that wait in the queue, by two nodes where there are two.
pub fn held(rpc: &mut Rpc, s: &Session) -> Result<(), String> {
    let view = s.parts().1;
    let tree = view.tree();
    let count = tree.count();
    agreed(rpc, pool_call("root(uint256)", Some(count)), &tree.root(), HIDDEN)?;
    agreed(rpc, pool_call("count()", None), &count_word(count), MOVED)?;
    for i in asked(&view.waiting()) {
        let [leaf, ..] = view.window(&[*i]).ok_or(HIDDEN)?;
        agreed(rpc, pool_call("queued(uint256)", Some(*i)), &leaf, HIDDEN)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_queue_asked_is_the_oldest_of_everyone() {
        let all: Vec<u64> = (10..200).collect();
        assert_eq!(super::asked(&all), &all[..64]);
        assert_eq!(super::asked(&all[..3]), &[10, 11, 12]);
    }
}
