// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Following a sent transaction to its receipt, held by two nodes where
//! there are two. While no receipt comes, the nonce of the account is
//! watched: once it moves past the transaction and still no node holds a
//! receipt of this hash, another transaction took the nonce, and this one
//! will never land; where the route has two nodes, both must say so before
//! the marker goes.

use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::pending::{self, advice};
use crate::keys::eth::checksummed;
use crate::net::reply::quantity;
use crate::net::Rpc;
use crate::ui::{meter, motion, panel};

/// Follows `hash`, of nonce `nonce` from `from`, until its receipt: status
/// 1, or why not. The marker goes once the nonce is spent either way.
pub fn follow(id: &mut Rpc, hash: &str, from: &[u8; 20], nonce: u64, dir: &Path) -> Result<Value, String> {
    let start = Instant::now();
    let mut tick = 0usize;
    while start.elapsed() < Duration::from_secs(1800) {
        if let Some(r) = held(id, hash)? {
            pending::clear(dir, from);
            meter::clear();
            let block = r.get("blockNumber").and_then(quantity).map_or(String::from("?"), |b| b.to_string());
            if r.get("status").and_then(quantity) != Some(1) {
                return Err(format!(
                    "The transaction reverted in block {block}: {hash}\n\
                     The gas fee was paid; nothing else moved."
                ));
            }
            let used = r.get("gasUsed").and_then(quantity).map_or(String::from("?"), |g| g.to_string());
            panel::row("landed", &format!("block {block}, {used} gas"));
            return Ok(r);
        }
        let latest = id.number("eth_getTransactionCount", json!([checksummed(from), "latest"])).unwrap_or(0);
        let moved = latest > u128::from(nonce);
        if moved && id.call("eth_getTransactionReceipt", json!([hash])).is_ok_and(|r| r.is_null()) {
            if !dropped_at_second(id, hash, from, nonce) {
                meter::clear();
                return Err(format!(
                    "One node says another transaction took nonce {nonce} and holds no receipt of this one; \
                     a second node does not agree. Whether it landed is unknown, so the wallet still \
                     counts it as waiting.\n{}",
                    advice(hash, &checksummed(from), nonce)
                ));
            }
            pending::clear(dir, from);
            meter::clear();
            return Err(format!(
                "Replaced or dropped; nothing was paid by this transaction: {hash}\n\
                 Another transaction of the account took nonce {nonce}. Read the balance before anything else."
            ));
        }
        meter::spin("waiting for a block", tick, hash);
        motion::wait("waiting for a block", hash, Duration::from_secs(3), &mut tick);
    }
    meter::clear();
    Err(format!("No receipt after 30 minutes.\n{}", advice(hash, &checksummed(from), nonce)))
}

/// Whether a second node, where the route has one, also holds no receipt
/// of `hash` and counts the nonce of `from` past `nonce`.
fn dropped_at_second(id: &mut Rpc, hash: &str, from: &[u8; 20], nonce: u64) -> bool {
    let count = id.second("eth_getTransactionCount", json!([checksummed(from), "latest"]));
    match (count, id.second("eth_getTransactionReceipt", json!([hash]))) {
        (Ok(None), Ok(None)) => true,
        (Ok(Some(n)), Ok(Some(r))) => r.is_null() && quantity(&n).is_some_and(|n| n > u128::from(nonce)),
        _ => false,
    }
}

/// The receipt of `hash` where a node holds it and a second agrees.
fn held(id: &mut Rpc, hash: &str) -> Result<Option<Value>, String> {
    match id.call("eth_getTransactionReceipt", json!([hash])) {
        Ok(r) if !r.is_null() && confirmed(id, hash, &r)? => Ok(Some(r)),
        _ => Ok(None),
    }
}

/// Whether a second node holds the same receipt: not yet while it has none.
fn confirmed(rpc: &mut Rpc, hash: &str, r: &Value) -> Result<bool, String> {
    let key = |v: &Value| (v.get("transactionHash").cloned(), v.get("blockHash").cloned(), v.get("status").cloned());
    if key(r).0.as_ref().and_then(Value::as_str).map(str::to_lowercase) != Some(hash.to_lowercase()) {
        return Err(format!("A node gave the receipt of another transaction for {hash}."));
    }
    match rpc.second("eth_getTransactionReceipt", json!([hash])) {
        Ok(Some(other)) if other.is_null() => Ok(false),
        Ok(Some(other)) if key(&other) != key(r) => Err(format!("Two nodes give different receipts for {hash}.")),
        Ok(_) => Ok(true),
        Err(_) => Ok(false),
    }
}

#[cfg(test)]
#[path = "receipt_test.rs"]
mod tests;
