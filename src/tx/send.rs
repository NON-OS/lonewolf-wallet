// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! One call from the account to the chain: priced under the cap, checked
//! against the balance, shown in full, confirmed by a typed word, signed,
//! sent to a private relay and followed until its receipt says it held.
//! Every question about the account goes over circuits of its own, apart
//! from those that read the pool.

use std::path::PathBuf;

use serde_json::{json, Value};

use super::fees::{shown, Fees};
use super::gas::{priced, Gas};
use super::sign::Tx;
use crate::keys::eth::{checksummed, Signer};
use crate::net::hosts::CHAIN_ID;
use crate::net::reply::quantity;
use crate::net::Rpc;
use crate::pool::amount;
use crate::ui::{ask, panel};

/// A call to make: where, the wei it carries, its data, what it does, the
/// rows the review shows above the transaction itself, and the characters
/// of a receiver to type back at the confirmation, if any.
pub struct Call {
    pub to: [u8; 20],
    pub value: u128,
    pub data: Vec<u8>,
    pub what: String,
    pub rows: Vec<(&'static str, String)>,
    pub tail: Option<String>,
}

/// How a call is paid and confirmed, and the wallet folder its marker goes to.
pub struct How {
    pub gas: Gas,
    pub yes: bool,
    pub replace: bool,
    pub dir: PathBuf,
}

/// Prices, shows, confirms, signs and sends `call`, then waits for its receipt.
pub fn send(rpc: &Rpc, signer: &Signer, call: Call, how: &How) -> Result<Value, String> {
    let mut id = rpc.apart()?;
    let replacing = super::pending::guard(&how.dir, &signer.address, &mut id, how.replace)?;
    let from = checksummed(&signer.address);
    let f = raised(priced(&mut id, &how.gas)?, replacing.as_ref(), how.gas.cap)?;
    let (to, value, data) = (checksummed(&call.to), format!("0x{:x}", call.value), crate::keys::seal::hex(&call.data));
    let ask_gas = json!([{"from": from, "to": to, "value": value, "data": format!("0x{data}")}]);
    let estimate = id.number("eth_estimateGas", ask_gas).map_err(|why| {
        let stale = "\nAnother transfer moved the pool after this proof was made. Nothing was signed or paid; \
                     run the same command again to prove against the new state.";
        format!("The call would fail: {why}{}", if why.contains("stale") { stale } else { "" })
    })?;
    let limit = u64::try_from(estimate.saturating_mul(6) / 5).map_err(|_| "The gas estimate is too large.")?;
    if limit > 16_777_216 {
        return Err(format!("The call needs {limit} gas, past the 16,777,216 one transaction may use."));
    }
    let nonce = match &replacing {
        Some(m) => u128::from(m.nonce),
        None => nonce_of(&mut id, &from)?,
    };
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
    let fee = estimate.saturating_mul(f.base.saturating_add(f.tip));
    let held = id.number("eth_getBalance", json!([from, "latest"]))?;
    let eth = |wei: u128| format!("{} ETH", amount::shown(wei, 18, 9));
    let mut rows = call.rows;
    rows.extend([
        ("from", from.clone()),
        ("to", to),
        ("sends", eth(call.value)),
        ("data", format!("{} bytes", tx.data.len())),
        ("gas", format!("{limit} at most, {estimate} estimated")),
        ("fee per gas", format!("{} base + {} tip, cap {}", shown(f.base), shown(f.tip), shown(f.max_fee))),
        ("gas fee", format!("{} likely, {} at most", eth(fee), eth(most.saturating_sub(call.value)))),
        ("total at most", eth(most)),
    ]);
    if replacing.is_some() {
        rows.push(("replaces", format!("the waiting transaction of nonce {nonce}")));
    }
    panel::review(&call.what, &rows);
    if held < most {
        return Err(format!("The account holds {}; this can cost up to {}.", eth(held), eth(most)));
    }
    ask::confirm("sign", how.yes, call.tail.as_deref())?;
    super::broadcast::out(&mut id, signer, &tx, &call.what, &how.dir)
}

/// The next nonce of the account, the same at two nodes where there are two.
fn nonce_of(id: &mut Rpc, from: &str) -> Result<u128, String> {
    let nonce = id.number("eth_getTransactionCount", json!([from, "pending"]))?;
    if let Some(v) = id.second("eth_getTransactionCount", json!([from, "pending"]))? {
        if quantity(&v) != Some(nonce) {
            return Err(String::from("Two nodes disagree on the nonce of the account. Nothing was signed; try again."));
        }
    }
    Ok(nonce)
}

/// The fees, raised over a transaction it replaces by an eighth and one
/// wei, as nodes require of a replacement; refused above the cap.
fn raised(f: Fees, old: Option<&super::pending::Marker>, cap: u128) -> Result<Fees, String> {
    let Some(m) = old else { return Ok(f) };
    let up = |v: u128| v.saturating_add(v / 8).saturating_add(1);
    let (tip, max_fee) = (f.tip.max(up(m.tip)), f.max_fee.max(up(m.max_fee)));
    if max_fee > cap || tip > max_fee {
        return Err(format!("A replacement must offer at least {}; raise --max-fee-gwei.", shown(max_fee)));
    }
    Ok(Fees { tip, max_fee, ..f })
}
