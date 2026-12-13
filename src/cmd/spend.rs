// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Spending from the pool: a private payment, a withdrawal, an insert. The
//! transfer is proved on this machine, its settle call is read back against
//! what was asked, and the account sends it itself: no relayer, no bundler.

use shield_pool_wallet::{prove, Built, Session};

use super::open::{session, settler, unlock};
use super::read::{receiver_of, short};
use super::Ctx;
use crate::keys::eth::{checksummed, Signer};
use crate::pool::amount::{base_of, shown, units_of};
use crate::pool::asset::{named, Asset};
use crate::pool::check::{settle_ok, Asked, NOT_ASKED};
use crate::pool::POOL;
use crate::tx::send::{send as sign_and_send, Call};
use crate::ui::{meter, panel};

struct Spend<'a> {
    c: &'a mut Ctx,
    s: Session,
    /// The settle account: it sends and pays for every transfer.
    signer: Signer,
    /// The deposit account, which never sends a transfer.
    deposit: [u8; 20],
}

/// The wallet, with its settle account checked to hold gas before any
/// proof is made.
fn open(c: &mut Ctx) -> Result<Spend<'_>, String> {
    let (words, deposit) = unlock(c.home.as_deref())?;
    let signer = settler(&mut c.rpc, &words, &deposit)?;
    let s = session(&mut c.rpc, &words)?;
    Ok(Spend { c, s, signer, deposit: deposit.address })
}

impl Spend<'_> {
    fn units(&mut self, amount: &str, a: &Asset) -> Result<(u64, u128), String> {
        let unit = crate::pool::unit::checked(&mut self.c.rpc, a)?;
        let units = units_of(base_of(amount, a.decimals)?, unit, a.decimals)?;
        let spendable = self.s.held().iter().find(|h| h.asset == a.address).map_or(0, |h| h.spendable);
        if u128::from(units) > spendable {
            return Err(String::from(
                "The pool holds less than that for this wallet to spend; pending notes need an insert first.",
            ));
        }
        Ok((units, unit))
    }

    /// Proves `built`, reads its settle back against `asked`, and sends it.
    fn settle(&mut self, built: Built, asked: Asked, what: String) -> Result<(), String> {
        let proved =
            prove(built, &|stage| meter::spin("proving", stage as usize, &format!("{stage:?} on this machine")));
        meter::clear();
        let proved = proved.map_err(|_| String::from("The proof could not be made."))?;
        panel::row("proof", &format!("{} bytes, verified here before it is sent", proved.proof.len()));
        let call = self.s.settle(&proved);
        if call.to != POOL || call.value != 0 || !settle_ok(&call.data, &asked) {
            return Err(String::from(NOT_ASKED));
        }
        let call = Call { to: call.to, value: 0, data: call.data, what };
        sign_and_send(&mut self.c.rpc, &self.signer, call, &self.c.gas, self.c.yes).map(|_| ())
    }
}

pub fn send(c: &mut Ctx, amount: &str, asset_name: &str, to: &str) -> Result<(), String> {
    let a = named(asset_name)?;
    let mut w = open(c)?;
    let (units, unit) = w.units(amount, &a)?;
    let own = w.signer.address;
    let built = w.s.send(to, &a.address, units, own).map_err(|e| e.to_string())?;
    let label = format!("{} {}", shown(u128::from(units).saturating_mul(unit), a.decimals, 9), a.name);
    panel::heading(&format!("Pay {label} privately"));
    w.settle(
        built,
        Asked { asset: a.address, out: 0, receiver: [0; 20], own },
        format!("PRIVATE PAYMENT OF {label} TO {}", short(to)),
    )?;
    panel::done(&format!("{label} paid privately. The chain shows a transfer, not who or how much."));
    panel::tip("The receiver sees the payment when the wallet reads the pool. Nothing links it to this account.");
    Ok(())
}

pub fn withdraw(c: &mut Ctx, amount: &str, asset_name: &str, to: Option<&str>) -> Result<(), String> {
    let a = named(asset_name)?;
    let mut w = open(c)?;
    let receiver = to.map(receiver_of).transpose()?.unwrap_or(w.deposit);
    let (units, unit) = w.units(amount, &a)?;
    let own = w.signer.address;
    let built = w.s.withdraw(receiver, &a.address, units, own).map_err(|e| e.to_string())?;
    let label = format!("{} {}", shown(u128::from(units).saturating_mul(unit), a.decimals, 9), a.name);
    panel::heading(&format!("Withdraw {label} to {}", checksummed(&receiver)));
    w.settle(
        built,
        Asked { asset: a.address, out: units, receiver, own },
        format!("WITHDRAW {label} TO {}", checksummed(&receiver)),
    )?;
    panel::done(&format!("{label} withdrawn to {}.", checksummed(&receiver)));
    if receiver == w.deposit || receiver == own {
        panel::tip("This withdrawal paid an account of this wallet. Withdraw to a fresh address to keep them apart.");
    }
    Ok(())
}

pub fn insert(c: &mut Ctx, asset_name: Option<&str>) -> Result<(), String> {
    let mut w = open(c)?;
    let wanted = asset_name.map(named).transpose()?;
    let held = w.s.held();
    let pending = held.iter().find(|h| h.pending > 0 && wanted.is_none_or(|a| a.address == h.asset));
    let Some(asset) = pending.map(|h| h.asset) else {
        panel::done("Nothing of this wallet is pending.");
        return Ok(());
    };
    let own = w.signer.address;
    let built = w.s.insert(&asset, own).map_err(|e| e.to_string())?;
    panel::heading("Insert pending notes into the tree");
    w.settle(built, Asked { asset, out: 0, receiver: [0; 20], own }, String::from("INSERT PENDING NOTES"))?;
    panel::done("Inserted. What was pending can be spent now.");
    Ok(())
}
