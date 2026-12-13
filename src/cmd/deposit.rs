// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A deposit: a public balance into a private note of this wallet. The
//! calls come from the wallet core and are read back before signing: for
//! ETH one `pay` carrying exactly the amount, for a token an approval of
//! exactly the amount to the pool and then the `pay`.

use super::open::{account, unlock};
use super::read::{call, padded, selector, token_balance, word};
use super::Ctx;
use crate::pool::amount::{base_of, shown, units_of};
use crate::pool::asset::{self, named};
use crate::pool::check::{approve_ok, pay_ok, NOT_ASKED};
use crate::pool::POOL;
use crate::tx::send::{send, Call};
use crate::ui::panel;

pub fn run(c: &mut Ctx, amount: &str, asset_name: &str) -> Result<(), String> {
    let a = named(asset_name)?;
    let base = base_of(amount, a.decimals)?;
    let (words, signer) = unlock(c.home.as_deref())?;
    let unit = crate::pool::unit::checked(&mut c.rpc, &a)?;
    let units = units_of(base, unit, a.decimals)?;
    let d = account(&words)?.deposit(&a.address, units, unit).map_err(|e| e.to_string())?;
    let eth = asset::is_eth(&a);
    let pay_right =
        d.pay.to == POOL && d.pay.value == if eth { base } else { 0 } && pay_ok(&d.pay.data, &a.address, units);
    let approve_right = match &d.approve {
        None => eth,
        Some(ap) => !eth && ap.to == a.address && ap.value == 0 && approve_ok(&ap.data, &POOL, base),
    };
    if d.cost != base || !pay_right || !approve_right {
        return Err(String::from(NOT_ASKED));
    }
    let label = format!("{} {}", shown(base, a.decimals, 9), a.name);
    panel::heading(&format!("Deposit {label} into the pool"));
    panel::row("pool fee", "none: the pool takes exactly the amount");
    if !eth && token_balance(&mut c.rpc, &a.address, &signer.address)? < base {
        return Err(format!("The account holds less than {label}. Nothing was signed."));
    }
    if let Some(ap) = d.approve {
        let mut ask = selector("allowance(address,address)");
        ask.extend(padded(&signer.address));
        ask.extend(padded(&POOL));
        if word(&call(&mut c.rpc, &a.address, &ask)?) != Some(base) {
            let what = format!("APPROVE {label} TO THE POOL");
            send(&mut c.rpc, &signer, Call { to: ap.to, value: 0, data: ap.data, what }, &c.gas, c.yes)?;
        }
    }
    let what = format!("DEPOSIT {label}");
    send(&mut c.rpc, &signer, Call { to: d.pay.to, value: d.pay.value, data: d.pay.data, what }, &c.gas, c.yes)?;
    panel::done(&format!("{label} deposited. The note is pending until it is inserted."));
    panel::tip("A deposit is public. Wait hours or days before you withdraw, and withdraw a different amount.");
    Ok(())
}
