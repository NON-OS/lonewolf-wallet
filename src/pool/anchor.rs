// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! After every read of the pool, the tree the wallet built from the events
//! of one node is held to the root the pool itself keeps for that count,
//! `root(count)`, read from that node and from a second one. A node that
//! hid an event, made one up or mixed nodes mid read cannot match it: the
//! read is refused before anything is shown or signed.

use serde_json::json;
use shield_pool_wallet::Session;

use super::POOL;
use crate::cmd::read::selector;
use crate::keys::eth::checksummed;
use crate::keys::seal::{hex, unhex};
use crate::net::Rpc;

const HIDDEN: &str = "The events a node gave do not build the tree the pool holds: a node hid or made up \
                      events. Nothing was shown or signed; run it again.";

fn root_call(count: u64) -> serde_json::Value {
    let mut data = selector("root(uint256)");
    data.extend([0u8; 24]);
    data.extend(count.to_be_bytes());
    json!([{"to": checksummed(&POOL), "data": format!("0x{}", hex(&data))}, "latest"])
}

fn word(v: &serde_json::Value) -> Option<Vec<u8>> {
    unhex(v.as_str()?.strip_prefix("0x")?).ok().filter(|w| w.len() == 32)
}

/// Holds the tree of `s` to the root of the pool, by two nodes where the
/// route has two. A second node that has not seen that count yet is not
/// counted against the read; one that answers another root is.
pub fn held(rpc: &mut Rpc, s: &Session) -> Result<(), String> {
    let tree = s.parts().1.tree();
    let (count, mine) = (tree.count(), tree.root().to_vec());
    let said = rpc.call("eth_call", root_call(count))?;
    if word(&said) != Some(mine.clone()) {
        return Err(String::from(HIDDEN));
    }
    if let Some(Ok(other)) = rpc.second("eth_call", root_call(count)) {
        if word(&other).is_some_and(|w| w != mine) {
            return Err(String::from(HIDDEN));
        }
    }
    Ok(())
}
