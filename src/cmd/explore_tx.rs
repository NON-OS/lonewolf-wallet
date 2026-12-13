// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The explorer views of a transaction, a block, the pool and the NOX
//! transfers of an account.

use serde_json::{json, Value};

use super::explore_log::{logs, said, topic};
use super::read::address;
use super::Ctx;
use crate::keys::eth::checksummed;
use crate::keys::seal::hex;
use crate::net::reply::quantity;
use crate::pool::amount::shown;
use crate::pool::asset::NOX;
use crate::pool::{FROM_BLOCK, POOL};
use crate::ui::{panel, timeline};

pub fn tx(c: &mut Ctx, hash: &str) -> Result<(), String> {
    if !crate::ui::text::is_hash(hash) {
        return Err(String::from("A transaction hash is 0x and 64 hex digits."));
    }
    let t = c.rpc.call("eth_getTransactionByHash", json!([hash]))?;
    let r = c.rpc.call("eth_getTransactionReceipt", json!([hash]))?;
    if t.is_null() {
        return Err(format!("No transaction {hash} on mainnet."));
    }
    let get = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    panel::heading(&format!("Transaction {hash}"));
    let status = match r.get("status").and_then(quantity) {
        Some(1) => "succeeded",
        Some(_) => "REVERTED",
        None => "pending",
    };
    panel::row("status", status);
    panel::row("block", &r.get("blockNumber").and_then(quantity).map_or(String::from("pending"), |b| b.to_string()));
    panel::row("from", &address(&get(&t, "from")).map_or_else(|_| String::from("not an address"), |a| checksummed(&a)));
    let to = address(&get(&t, "to")).ok();
    panel::row(
        "to",
        &to.map_or(String::from("a new contract"), |a| {
            if a == POOL {
                String::from("the NØNOS shielded pool")
            } else {
                checksummed(&a)
            }
        }),
    );
    panel::row("value", &format!("{} ETH", shown(t.get("value").and_then(quantity).unwrap_or(0), 18, 9)));
    let (used, price) =
        (r.get("gasUsed").and_then(quantity).unwrap_or(0), r.get("effectiveGasPrice").and_then(quantity).unwrap_or(0));
    panel::row("fee", &format!("{} ETH, {used} gas", shown(used.saturating_mul(price), 18, 9)));
    for log in r.get("logs").and_then(Value::as_array).cloned().unwrap_or_default() {
        panel::row("event", &said(&log));
    }
    Ok(())
}

pub fn block(c: &mut Ctx, n: Option<&str>) -> Result<(), String> {
    let tag = match n {
        Some(n) => format!("0x{:x}", n.parse::<u64>().map_err(|_| "A block is a number.")?),
        None => String::from("latest"),
    };
    let b = c.rpc.call("eth_getBlockByNumber", json!([tag, false]))?;
    if b.is_null() {
        return Err(String::from("No such block yet."));
    }
    let q = |k: &str| b.get(k).and_then(quantity).unwrap_or(0);
    panel::heading(&format!("Block {}", q("number")));
    panel::row("time", &crate::ui::time::utc(u64::try_from(q("timestamp")).unwrap_or(0)));
    panel::row("transactions", &b.get("transactions").and_then(Value::as_array).map_or(0, Vec::len).to_string());
    panel::row("gas", &format!("{} of {}", q("gasUsed"), q("gasLimit")));
    panel::row("base fee", &crate::tx::fees::shown(q("baseFeePerGas")));
    Ok(())
}

pub fn pool(c: &mut Ctx) -> Result<(), String> {
    super::status::run(c)?;
    let logs = logs(c, json!({"address": checksummed(&POOL)}), FROM_BLOCK)?;
    panel::heading("Latest events of the pool");
    for log in logs.iter().rev().take(12) {
        timeline::event(log.get("blockNumber").and_then(quantity).unwrap_or(0), &said(log));
    }
    Ok(())
}

/// The NOX transfers of `who` in the last 50,000 blocks, a week or so.
pub fn transfers(c: &mut Ctx, who: &[u8; 20]) -> Result<(), String> {
    let from = c.rpc.head()?.saturating_sub(50_000);
    let me = format!("0x{}{}", "0".repeat(24), hex(who));
    let mut all = logs(
        c,
        json!({"address": checksummed(&NOX.address), "topics": [topic("Transfer(address,address,uint256)"), me]}),
        from,
    )?;
    all.extend(logs(
        c,
        json!({"address": checksummed(&NOX.address), "topics": [topic("Transfer(address,address,uint256)"), null, me]}),
        from,
    )?);
    all.sort_by_key(|l| l.get("blockNumber").and_then(quantity).unwrap_or(0));
    panel::heading("NOX transfers of this account, last 50,000 blocks");
    if all.is_empty() {
        panel::row("none", "");
    }
    for log in all.iter().rev().take(20) {
        timeline::event(log.get("blockNumber").and_then(quantity).unwrap_or(0), &said(log));
    }
    Ok(())
}
