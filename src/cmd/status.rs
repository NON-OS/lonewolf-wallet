// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The pool on chain: its code held to the hash of the checked deployment,
//! how many notes its tree holds, its queue, and its stake.

use serde_json::json;
use stark8::keccak::keccak256;

use super::read::{call, selector, word};
use super::Ctx;
use crate::keys::eth::checksummed;
use crate::keys::seal::{hex, unhex};
use crate::net::Rpc;
use crate::pool::amount::shown;
use crate::pool::{CODEHASH, POOL};
use crate::ui::{panel, style};

pub struct Health {
    pub code_ok: bool,
    pub count: u128,
    pub queued: u128,
    pub stake: u128,
    pub head: u128,
}

pub fn read(rpc: &mut Rpc) -> Result<Health, String> {
    let code = rpc.call("eth_getCode", json!([checksummed(&POOL), "latest"]))?;
    let code = unhex(code.as_str().and_then(|s| s.strip_prefix("0x")).unwrap_or(""))?;
    let code_ok = format!("0x{}", hex(&keccak256(&code))) == CODEHASH;
    let number = |rpc: &mut Rpc, sig: &str| -> Result<u128, String> {
        word(&call(rpc, &POOL, &selector(sig))?).ok_or_else(|| format!("The pool gave no {sig}."))
    };
    let (count, tail) = (number(rpc, "count()")?, number(rpc, "tail()")?);
    let stake = shield_pool_wallet::stake(rpc, &POOL).map_err(|e| e.to_string())?;
    let head = u128::from(rpc.head()?);
    Ok(Health { code_ok, count, queued: tail, stake, head })
}

/// Stops a command when the code at the pool address is not the checked
/// deployment: nothing is read as the pool, nothing is signed for it.
pub fn guard(rpc: &mut Rpc) -> Result<(), String> {
    let code = rpc.call("eth_getCode", json!([checksummed(&POOL), "latest"]))?;
    let code = unhex(code.as_str().and_then(|s| s.strip_prefix("0x")).unwrap_or(""))?;
    let refused = || String::from("The code at the pool address is not the checked deployment. Nothing was done.");
    if format!("0x{}", hex(&keccak256(&code))) != CODEHASH {
        return Err(refused());
    }
    if let Some(Ok(other)) = rpc.second("eth_getCode", json!([checksummed(&POOL), "latest"])) {
        let other = unhex(other.as_str().and_then(|s| s.strip_prefix("0x")).unwrap_or(""))?;
        if format!("0x{}", hex(&keccak256(&other))) != CODEHASH {
            return Err(refused());
        }
    }
    Ok(())
}

pub fn run(c: &mut Ctx) -> Result<(), String> {
    let h = read(&mut c.rpc)?;
    if style::json() {
        println!(
            "{}",
            json!({"pool": checksummed(&POOL), "code_ok": h.code_ok, "notes": h.count.to_string(),
                              "payments": h.queued.to_string(), "stake_wei": h.stake.to_string(), "head": h.head})
        );
        return Ok(());
    }
    panel::heading("The pool");
    panel::row("address", &checksummed(&POOL));
    let code = if h.code_ok {
        style::venom("the deployed code, checked against its source")
    } else {
        style::blood("NOT THE DEPLOYED CODE")
    };
    panel::row("code", &code);
    panel::row("tree", &format!("{} notes", h.count));
    panel::row("payments", &format!("{} paid in so far", h.queued));
    let stake = if h.stake == 0 {
        String::from("none: withdrawals go as transactions of an account")
    } else {
        format!("{} ETH", shown(h.stake, 18, 9))
    };
    panel::row("stake", &stake);
    panel::row("admin", "none: no owner, no pause, no upgrade, no fee");
    panel::row("head", &format!("block {}", h.head));
    if !h.code_ok {
        return Err(String::from("The code at the pool address is not the checked deployment. Stop and ask."));
    }
    Ok(())
}
