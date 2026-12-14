// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A payout the pool could not deliver. The pool pays ETH with 2,300 gas;
//! a receiver that refuses it, such as a contract, is credited instead,
//! and `claim(to, asset)`, which anyone may call, pays the credit out with
//! all the gas it needs. Here the settle account calls it, reviewed and
//! confirmed like any other transaction.

use super::open::{settler, unlock};
use super::read::{call, padded, receiver_of, selector, word};
use super::Ctx;
use crate::keys::eth::checksummed;
use crate::net::Rpc;
use crate::pool::amount::shown;
use crate::pool::asset::{named, Asset};
use crate::pool::check::{claim_ok, NOT_ASKED};
use crate::pool::POOL;
use crate::tx::send::{send, Call};
use crate::ui::panel;

/// What the pool holds for `who` in `asset`, in base units.
pub fn owed(rpc: &mut Rpc, who: &[u8; 20], asset: &[u8; 20]) -> Result<u128, String> {
    let mut data = selector("owed(address,address)");
    data.extend(padded(who));
    data.extend(padded(asset));
    word(&call(rpc, &POOL, &data)?).ok_or_else(|| String::from("The pool gave no amount owed."))
}

/// After a withdrawal: a warning, with the command, where the receiver
/// refused the payout and the pool holds it. Asked over circuits of its own.
pub fn after(rpc: &Rpc, who: &[u8; 20], a: &Asset) -> Result<(), String> {
    let held = owed(&mut rpc.apart()?, who, &a.address)?;
    if held > 0 {
        panel::warn(&format!(
            "The receiver refused the payout: the pool holds {} {} for {}. Anyone can pay it out, \
             with all the gas it needs: lonewolf claim {} {}",
            shown(held, a.decimals, 9),
            a.name,
            checksummed(who),
            checksummed(who),
            a.name.to_lowercase()
        ));
    }
    Ok(())
}

pub fn run(c: &mut Ctx, to: &str, asset_name: &str) -> Result<(), String> {
    let a = named(asset_name)?;
    let who = receiver_of(to)?;
    let held = owed(&mut c.rpc.apart()?, &who, &a.address)?;
    let label = format!("{} {}", shown(held, a.decimals, 9), a.name);
    if held == 0 {
        return Err(format!("The pool holds no {} for {}. Nothing was signed.", a.name, checksummed(&who)));
    }
    let (words, deposit) = unlock(c.home.as_deref())?;
    let signer = settler(&c.rpc, &words, &deposit)?;
    let mut data = selector("claim(address,address)");
    data.extend(padded(&who));
    data.extend(padded(&a.address));
    if !claim_ok(&data, &who, &a.address) {
        return Err(String::from(NOT_ASKED));
    }
    panel::heading(&format!("Claim {label} for {}", checksummed(&who)));
    let call = Call {
        to: POOL,
        value: 0,
        data,
        what: format!("CLAIM {label} FOR {}", checksummed(&who)),
        rows: vec![("pays out", label.clone()), ("receiver", checksummed(&who))],
        tail: None,
    };
    send(&c.rpc, &signer, call, &c.how)?;
    panel::done(&format!("{label} paid out to {}.", checksummed(&who)));
    panel::tip("The chain shows the settle account calling claim for this receiver.");
    Ok(())
}
