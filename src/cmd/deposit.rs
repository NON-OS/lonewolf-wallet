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
    let label = format!("{} {}", shown(base, a.decimals, 9), a.name);
    super::notes::deposit(base, &crate::ui::hero::trimmed(&label));
    let (words, signer) = unlock(c.home.as_deref())?;
    // Every question about the deposit account goes over circuits of its own.
    let mut id = c.rpc.apart()?;
    let unit = crate::pool::unit::checked(&mut id, &a)?;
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
    panel::heading(&format!("Deposit {label} into the pool"));
    panel::row("pool fee", "none: the pool takes exactly the amount");
    if !eth && token_balance(&mut id, &a.address, &signer.address)? < base {
        return Err(format!("The account holds less than {label}. Nothing was signed."));
    }
    if let Some(ap) = d.approve {
        let mut ask = selector("allowance(address,address)");
        ask.extend(padded(&signer.address));
        ask.extend(padded(&POOL));
        if word(&call(&mut id, &a.address, &ask)?) != Some(base) {
            let what = format!("APPROVE {label} TO THE POOL");
            let rows = vec![("allows", format!("the pool to take {label}"))];
            let approve = Call { to: ap.to, value: 0, data: ap.data, what, rows, tail: None };
            send(&c.rpc, &signer, approve, &c.how)?;
        }
    }
    let what = format!("DEPOSIT {label}");
    let rows = vec![("pays in", format!("{label}, from the deposit account, in the open"))];
    send(&c.rpc, &signer, Call { to: d.pay.to, value: d.pay.value, data: d.pay.data, what, rows, tail: None }, &c.how)?;
    panel::done(&format!(
        "{label} deposited. The note waits in the queue and becomes spendable when any later transfer, \
         of anyone, inserts it."
    ));
    panel::tip(
        "A deposit is public. Inserting it yourself soon after paying links the payment to the settle account; \
         let a later transfer insert it. Wait hours or days before you withdraw, and withdraw a different amount.",
    );
    Ok(())
}
