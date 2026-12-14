// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A block explorer in the terminal, over the same route as everything
//! else: an explorer website learns what its visitor looks at, a node
//! reached over Tor learns it from nobody in particular.

use serde_json::json;

use super::read::{address, eth_balance, token_balance};
use super::Ctx;
use crate::keys::eth::checksummed;
use crate::pool::amount::shown;
use crate::pool::asset::KNOWN;
use crate::pool::POOL;
use crate::ui::panel;

pub fn run(c: &mut Ctx, what: &str, target: Option<&str>) -> Result<(), String> {
    match (what, target) {
        ("me", _) => me(c),
        ("address", Some(a)) => account(c, &address(a)?),
        ("tx", Some(h)) => super::explore_tx::tx(c, h),
        ("block", n) => super::explore_tx::block(c, n),
        ("pool", _) => super::explore_tx::pool(c),
        _ => Err(String::from("Explore me, tx HASH, address 0x..., block [N] or pool.")),
    }
}

/// The account of the vault, read from its public header: no password.
/// It is asked over circuits of its own, apart from any other read.
fn me(c: &mut Ctx) -> Result<(), String> {
    let mine = super::open::vault_account(c.home.as_deref())?;
    let apart = c.rpc.apart()?;
    let pool = std::mem::replace(&mut c.rpc, apart);
    let shown = account(c, &mine);
    if shown.is_ok() {
        panel::row("source", "the public header of the vault, read without its password");
        if let Err(why) = super::explore_tx::transfers(c, &mine) {
            panel::warn(&why);
        }
    }
    c.rpc = pool;
    shown
}

pub fn account(c: &mut Ctx, who: &[u8; 20]) -> Result<(), String> {
    let name = checksummed(who);
    panel::heading(&format!("Address {name}"));
    if *who == POOL {
        panel::row("is", "the NØNOS shielded pool");
    }
    let nonce = c.rpc.number("eth_getTransactionCount", json!([name, "latest"]))?;
    let code = c.rpc.call("eth_getCode", json!([name, "latest"]))?;
    let code_len = code.as_str().map_or(0, |s| s.len().saturating_sub(2) / 2);
    let kind = match code.as_str() {
        Some(s) if s.starts_with("0xef0100") => String::from("an account that delegates to code (EIP-7702)"),
        _ if code_len > 0 => format!("a contract, {code_len} bytes of code"),
        _ => String::from("an account"),
    };
    panel::row("kind", &kind);
    // A contract starts at nonce 1 and counts only the contracts it creates.
    let contract = code_len > 0 && !code.as_str().is_some_and(|s| s.starts_with("0xef0100"));
    match contract {
        true => panel::row("created", &format!("{} contracts", nonce.saturating_sub(1))),
        false => panel::row("sent", &format!("{nonce} transactions")),
    }
    for a in KNOWN {
        let held = if a.address == [0; 20] {
            eth_balance(&mut c.rpc, who)?
        } else {
            token_balance(&mut c.rpc, &a.address, who)?
        };
        panel::row(a.name, &format!("{} {}", shown(held, a.decimals, 9), a.name));
    }
    Ok(())
}
