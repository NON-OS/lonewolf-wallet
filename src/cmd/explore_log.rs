// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A log in words: the events of the pool and the transfers of the known
//! tokens are named; any other log names only its contract.

use serde_json::{json, Value};

use super::read::address;
use super::Ctx;
use crate::keys::eth::checksummed;
use crate::keys::seal::{hex, unhex};
use crate::pool::amount::shown;
use crate::pool::asset;
use crate::pool::POOL;

pub fn topic(signature: &str) -> String {
    format!("0x{}", hex(&stark8::keccak::keccak256(signature.as_bytes())))
}

fn addr_of(word: &str) -> Option<[u8; 20]> {
    address(&format!("0x{}", word.get(word.len().saturating_sub(40)..)?)).ok()
}

/// One log, in words.
pub fn said(log: &Value) -> String {
    let at = log.get("address").and_then(Value::as_str).and_then(|a| address(a).ok()).unwrap_or_default();
    let topics: Vec<&str> = log
        .get("topics")
        .and_then(Value::as_array)
        .map(|t| t.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let first = topics.first().copied().unwrap_or("");
    let data = unhex(log.get("data").and_then(Value::as_str).and_then(|d| d.strip_prefix("0x")).unwrap_or(""))
        .unwrap_or_default();
    let index = topics.get(1).and_then(|t| u128::from_str_radix(t.trim_start_matches("0x"), 16).ok()).unwrap_or(0);
    if at == POOL && first == topic("Pay(uint256,bytes32,address,bytes)") {
        return format!("pool: a deposit queued, payment {index}");
    }
    if at == POOL && first == topic("Transfer(uint256,bytes,uint256[])") {
        return transfer(index, &data);
    }
    if first == topic("Transfer(address,address,uint256)") && topics.len() == 3 {
        let (from, to) = (topics.get(1).and_then(|t| addr_of(t)), topics.get(2).and_then(|t| addr_of(t)));
        let value = data.get(16..32).and_then(|b| b.try_into().ok()).map_or(0, u128::from_be_bytes);
        let (name, dec) = asset::of(&at).map_or(("tokens", 0), |a| (a.name, a.decimals));
        let who = |a: Option<[u8; 20]>| {
            a.map_or(String::from("?"), |a| if a == POOL { String::from("the pool") } else { checksummed(&a) })
        };
        return format!("{} {name}: {} → {}", shown(value, dec, 9), who(from), who(to));
    }
    format!("a log of {}", checksummed(&at))
}

/// Logs matching `filter` from block `from` to the head, 10,000 blocks a
/// page; a page a node refuses is asked again in quarters, down to 625.
/// The head is bounded by the clock, and at most 100,000 logs and 16 MiB
/// of them are held.
pub fn logs(c: &mut Ctx, filter: Value, from: u64) -> Result<Vec<Value>, String> {
    let head = c.rpc.head()?;
    let (mut out, mut start, mut span, mut bytes) = (Vec::new(), from, 10_000u64, 0usize);
    while start <= head {
        let end = head.min(start.saturating_add(span.saturating_sub(1)));
        let mut f = filter.clone();
        if let Some(o) = f.as_object_mut() {
            o.insert(String::from("fromBlock"), json!(format!("0x{start:x}")));
            o.insert(String::from("toBlock"), json!(format!("0x{end:x}")));
        }
        let page = match c.rpc.call("eth_getLogs", json!([f])) {
            Ok(page) => page,
            Err(_) if span > 625 => {
                span /= 4;
                continue;
            }
            Err(_) => return Err(String::from("The node would not list these logs. Your own node can: --rpc.")),
        };
        bytes = bytes.saturating_add(page.to_string().len());
        out.extend(page.as_array().cloned().ok_or("The node gave no list of logs.")?);
        if out.len() > 100_000 || bytes > 16_777_216 {
            return Err(String::from(
                "More than 100,000 logs or 16 MiB: the node or the filter is not what was asked.",
            ));
        }
        let Some(next) = end.checked_add(1) else { break };
        start = next;
    }
    Ok(out)
}

/// The record inside the data of a pool `Transfer`: ABI bytes, first field.
fn record(data: &[u8]) -> Option<&[u8]> {
    let at = |i: usize| -> Option<usize> {
        let word: [u8; 8] = data.get(i.checked_add(24)?..i.checked_add(32)?)?.try_into().ok()?;
        usize::try_from(u64::from_be_bytes(word)).ok()
    };
    let start = at(0)?;
    let len = at(start)?;
    let from = start.checked_add(32)?;
    data.get(from..from.checked_add(len)?)
}

fn number(rec: &[u8], at: usize) -> u64 {
    rec.get(at..at.saturating_add(8)).and_then(|b| b.try_into().ok()).map_or(0, u64::from_be_bytes)
}

/// A transfer in words. A withdrawal shows its recipient and amount, so the
/// explorer shows them too; a payment inside the pool shows neither.
fn transfer(index: u128, data: &[u8]) -> String {
    let Some(rec) = record(data) else { return format!("pool: transfer {index}") };
    let (asset_at, out) = (rec.get(216..236).and_then(|b| <[u8; 20]>::try_from(b).ok()), number(rec, 244));
    let to = rec.get(252..272).and_then(|b| <[u8; 20]>::try_from(b).ok()).unwrap_or_default();
    if out == 0 {
        return format!("pool: private transfer {index}; who and how much stay hidden");
    }
    let known = asset_at.and_then(|a| asset::of(&a));
    let amount = known.map_or(format!("{out} units"), |a| {
        let base = u128::from(out).saturating_mul(shielded_pool_core::pool::unit_for(Some(a.decimals)).unwrap_or(1));
        format!("{} {}", shown(base, a.decimals, 9), a.name)
    });
    format!("pool: withdrawal {index}, {amount} to {}", checksummed(&to))
}

#[cfg(test)]
#[path = "explore_log_test.rs"]
mod tests;
