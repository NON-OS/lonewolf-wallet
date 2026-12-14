// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A private payment to a nox1 address, and the insert of pending notes.
//! Both are transfers the settle account sends; neither pays anything out.

use shielded_pool_core::keys::Address;

use super::read::nox_shown;
use super::spend::open;
use super::Ctx;
use crate::pool::amount::shown;
use crate::pool::asset::{named, ETH};
use crate::pool::check::Asked;
use crate::ui::panel;

pub fn send(c: &mut Ctx, amount: &str, asset_name: &str, to: &str) -> Result<(), String> {
    let a = named(asset_name)?;
    let canonical = Address::parse(to).map(|t| t.text()).map_err(|_| String::from("That is not a nox1 address."))?;
    let mut w = open(c, &|_| Ok(()))?;
    if w.s.address().is_ok_and(|mine| mine == canonical) {
        panel::warn("That is the nox1 address of this wallet: the payment only moves notes to yourself, for gas.");
    }
    let (units, unit) = w.units(amount, &a)?;
    let own = w.signer.address;
    let built = w.s.send(to, &a.address, units, own).map_err(|e| e.to_string())?;
    let label = format!("{} {}", shown(u128::from(units).saturating_mul(unit), a.decimals, 9), a.name);
    panel::heading(&format!("Pay {label} privately"));
    let rows = vec![("pays out", format!("{label}, inside the pool")), ("receiver", nox_shown(to))];
    let asked = Asked { asset: a.address, out: 0, receiver: [0; 20], own };
    w.settle(built, asked, format!("PRIVATE PAYMENT OF {label}"), rows, None)?;
    panel::done(&format!("{label} paid privately. The chain shows a transfer, not who was paid or how much."));
    panel::tip(
        "The receiver sees the payment when the wallet reads the pool. The chain shows the settle account \
         of this wallet as the sender of the transfer.",
    );
    Ok(())
}

pub fn insert(c: &mut Ctx) -> Result<(), String> {
    let mut w = open(c, &|_| Ok(()))?;
    let view = w.s.parts().1;
    let mine: Vec<u64> = view.queued().iter().map(|(i, _)| *i).collect();
    if mine.is_empty() {
        panel::done("Nothing of this wallet is pending.");
        return Ok(());
    }
    if view.waiting().iter().take(4).all(|i| mine.contains(i)) {
        panel::warn(
            "The oldest waiting notes are all of this wallet: this insert shows the settle account inserting \
             your own deposit. Any later transfer, of anyone, inserts it too; waiting for one is more private.",
        );
    }
    let own = w.signer.address;
    // An insert moves no value, so it is built in ETH whatever the notes it inserts.
    let built = w.s.insert(&ETH.address, own).map_err(|e| e.to_string())?;
    panel::heading("Insert pending notes into the tree");
    let asked = Asked { asset: ETH.address, out: 0, receiver: [0; 20], own };
    w.settle(built, asked, String::from("INSERT PENDING NOTES"), Vec::new(), None)?;
    panel::done(
        "Inserted. One transfer inserts at most four waiting notes, those of this wallet first; \
         the balance shows what is spendable now.",
    );
    Ok(())
}
