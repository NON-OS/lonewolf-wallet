// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! One call from the account to the chain: priced under the cap, checked
//! against the balance, shown in full, confirmed by a typed word, signed,
//! sent to a private relay and followed until its receipt says it held.

use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::fees::shown;
use super::gas::{priced, Gas};
use super::sign::Tx;
use crate::keys::eth::{checksummed, Signer};
use crate::net::hosts::CHAIN_ID;
use crate::net::reply::quantity;
use crate::net::Rpc;
use crate::pool::amount;
use crate::ui::{ask, meter, motion, panel};

/// A call to make: where, the wei it carries, its data, and what it does.
pub struct Call {
    pub to: [u8; 20],
    pub value: u128,
    pub data: Vec<u8>,
    pub what: String,
}

/// Prices, shows, confirms, signs and sends `call`, then waits for its receipt.
pub fn send(rpc: &mut Rpc, signer: &Signer, call: Call, gas: &Gas, yes: bool) -> Result<Value, String> {
    let from = checksummed(&signer.address);
    let f = priced(rpc, gas)?;
    let (to, value, data) = (checksummed(&call.to), format!("0x{:x}", call.value), crate::keys::seal::hex(&call.data));
    let ask_gas = json!([{"from": from, "to": to, "value": value, "data": format!("0x{data}")}]);
    let estimate = rpc.number("eth_estimateGas", ask_gas).map_err(|why| format!("The call would fail: {why}"))?;
    let limit = u64::try_from(estimate.saturating_mul(6) / 5).map_err(|_| "The gas estimate is too large.")?;
    if limit > 16_777_216 {
        return Err(format!("The call needs {limit} gas, past the 16,777,216 one transaction may use."));
    }
    let nonce = rpc.number("eth_getTransactionCount", json!([from, "pending"]))?;
    let other = rpc.second("eth_getTransactionCount", json!([from, "pending"]));
    if let Some(Ok(v)) = other {
        if quantity(&v) != Some(nonce) {
            return Err(String::from("Two nodes disagree on the nonce of the account. Nothing was signed; try again."));
        }
    }
    let tx = Tx {
        chain_id: CHAIN_ID,
        nonce: u64::try_from(nonce).map_err(|_| "The nonce is too large.")?,
        tip: f.tip,
        max_fee: f.max_fee,
        gas: limit,
        to: call.to,
        value: call.value,
        data: call.data,
    };
    let most = tx.most().ok_or("The cost does not fit a number.")?;
    let likely = estimate.saturating_mul(f.base.saturating_add(f.tip)).saturating_add(call.value);
    let held = rpc.number("eth_getBalance", json!([from, "latest"]))?;
    let eth = |wei: u128| format!("{} ETH", amount::shown(wei, 18, 9));
    panel::review(
        &call.what,
        &[
            ("from", from.clone()),
            ("to", to),
            ("sends", eth(call.value)),
            ("data", format!("{} bytes", tx.data.len())),
            ("gas", format!("{limit} at most, {estimate} estimated")),
            ("fee", format!("{} base + {} tip, cap {}", shown(f.base), shown(f.tip), shown(f.max_fee))),
            ("likely cost", eth(likely)),
            ("at most", eth(most)),
        ],
    );
    if held < most {
        return Err(format!("The account holds {}; this can cost up to {}.", eth(held), eth(most)));
    }
    ask::confirm("sign", yes)?;
    let signed = tx.signed(signer)?;
    let raw = format!("0x{}", crate::keys::seal::hex(&signed));
    let hash = format!("0x{}", crate::keys::seal::hex(&stark8::keccak::keccak256(&signed)));
    let told = rpc.send_raw(&raw)?;
    if !told.eq_ignore_ascii_case(&hash) {
        panel::warn(&format!("The node answered another hash, {told}; following the true one."));
    }
    panel::heading("Broadcast");
    panel::row("sent", &hash);
    receipt(rpc, &hash)
}

/// Follows `hash` until its receipt: status 1, or why not.
pub fn receipt(rpc: &mut Rpc, hash: &str) -> Result<Value, String> {
    let start = Instant::now();
    let mut tick = 0usize;
    while start.elapsed() < Duration::from_secs(1800) {
        if let Ok(r) = rpc.call("eth_getTransactionReceipt", json!([hash])) {
            if !r.is_null() {
                meter::clear();
                let block = r.get("blockNumber").and_then(quantity).map_or(String::from("?"), |b| b.to_string());
                if r.get("status").and_then(quantity) != Some(1) {
                    return Err(format!("The transaction reverted in block {block}: {hash}"));
                }
                let used = r.get("gasUsed").and_then(quantity).map_or(String::from("?"), |g| g.to_string());
                panel::row("landed", &format!("block {block}, {used} gas"));
                return Ok(r);
            }
        }
        meter::spin("waiting for a block", tick, hash);
        motion::wait("waiting for a block", hash, Duration::from_secs(3), &mut tick);
    }
    Err(format!("No receipt after 30 minutes; it may still land: {hash}"))
}
