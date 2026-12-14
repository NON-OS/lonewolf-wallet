// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A withdrawal to an Ethereum account the person names. The receiver is
//! checked before the password and before any proof (receiver.rs); after
//! the receipt, the pool is asked whether the receiver refused the payout.

use super::receiver::{checked, not_settle, Allow};
use super::spend::open;
use super::Ctx;
use crate::keys::eth::checksummed;
use crate::pool::amount::{base_of, shown};
use crate::pool::asset::named;
use crate::pool::check::Asked;
use crate::ui::panel;

pub fn run(c: &mut Ctx, amount: &str, asset_name: &str, to: &str, allow: Allow) -> Result<(), String> {
    let a = named(asset_name)?;
    base_of(amount, a.decimals)?;
    let r = checked(c, to, &a.name.to_lowercase(), allow)?;
    let receiver = r.address;
    let mut w = open(c, &|settle| not_settle(&receiver, settle, allow))?;
    let (units, unit) = w.units(amount, &a)?;
    super::notes::withdrawal(w.c, &w.s, &a.address, units)?;
    let own = w.signer.address;
    let built = w.s.withdraw(receiver, &a.address, units, own).map_err(|e| e.to_string())?;
    let label = format!("{} {}", shown(u128::from(units).saturating_mul(unit), a.decimals, 9), a.name);
    let to = checksummed(&receiver);
    panel::heading(&format!("Withdraw {label} to {to}"));
    let mut rows = vec![("pays out", label.clone()), ("receiver", to.clone())];
    if receiver == own {
        rows.push(("warn", String::from("RECEIVER your settle account: links this withdrawal to your transfers")));
    }
    rows.extend(r.rows);
    let asked = Asked { asset: a.address, out: units, receiver, own };
    w.settle(built, asked, format!("WITHDRAW {label} TO {to}"), rows, r.tail)?;
    panel::done(&format!("{label} withdrawn to {to}."));
    super::claim::after(&w.c.rpc, &receiver, &a)?;
    if allow.to_self {
        panel::tip("This withdrawal paid an account of this wallet. Withdraw to a fresh address to keep them apart.");
    }
    Ok(())
}
