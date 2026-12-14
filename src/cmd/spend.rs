// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Spending from the pool. The transfer is proved on this machine, its
//! settle call is read back against what was asked, and the settle account
//! sends it itself: no relayer, no bundler. The commands that spend are in
//! pay.rs and withdraw.rs.

use shield_pool_wallet::{prove, Built, Session};

use super::open::{session, settler, unlock};
use super::Ctx;
use crate::keys::eth::Signer;
use crate::pool::amount::{base_of, shown, units_of};
use crate::pool::asset::Asset;
use crate::pool::check::{settle_ok, Asked, NOT_ASKED};
use crate::pool::POOL;
use crate::tx::send::{send as sign_and_send, Call};
use crate::ui::{meter, panel};

pub struct Spend<'a> {
    pub c: &'a mut Ctx,
    pub s: Session,
    /// The settle account: it sends and pays for every transfer.
    pub signer: Signer,
}

/// What the review shows above the transaction: label and value.
pub type Rows = Vec<(&'static str, String)>;

/// The wallet, with its settle account held to `fits` and checked to hold
/// gas and to have no transaction waiting, before the pool is read or any
/// proof is made.
pub fn open<'a>(c: &'a mut Ctx, fits: &dyn Fn(&[u8; 20]) -> Result<(), String>) -> Result<Spend<'a>, String> {
    let (words, deposit) = unlock(c.home.as_deref())?;
    fits(&Signer::settle(&words)?.address)?;
    let signer = settler(&c.rpc, &words, &deposit)?;
    crate::tx::pending::guard(&c.how.dir, &signer.address, &mut c.rpc.apart()?, c.how.replace)?;
    let s = session(&mut c.rpc, &words)?;
    Ok(Spend { c, s, signer })
}

impl Spend<'_> {
    /// `amount` of `a` in units of the pool, refused past what one transfer
    /// can move: one note of a token, the two largest of ETH.
    pub fn units(&mut self, amount: &str, a: &Asset) -> Result<(u64, u128), String> {
        let unit = crate::pool::unit::checked(&mut self.c.rpc.apart()?, a)?;
        let units = units_of(base_of(amount, a.decimals)?, unit, a.decimals)?;
        let held = self.s.held().into_iter().find(|h| h.asset == a.address);
        let (spendable, pending) = held.map_or((0, 0), |h| (h.spendable, h.pending));
        let (most, notes) = super::notes::most(&self.s, &a.address);
        let label = |u: u128| format!("{} {}", shown(u.saturating_mul(unit), a.decimals, 9), a.name);
        within(u128::from(units), (spendable, pending), (most, notes), &label)?;
        Ok((units, unit))
    }

    /// Proves `built`, reads its settle back against `asked`, and sends it
    /// with `rows` in its review and `tail` to type back.
    pub fn settle(
        &mut self,
        built: Built,
        asked: Asked,
        what: String,
        rows: Rows,
        tail: Option<String>,
    ) -> Result<(), String> {
        let proved =
            prove(built, &|stage| meter::spin("proving", stage as usize, &format!("{stage:?} on this machine")));
        meter::clear();
        let proved = proved.map_err(|_| String::from("The proof could not be made."))?;
        panel::row("proof", &format!("{} bytes, verified here before it is sent", proved.proof.len()));
        let call = self.s.settle(&proved, self.signer.address).map_err(|_| String::from(NOT_ASKED))?;
        if call.to != POOL || call.value != 0 || !settle_ok(&call.data, &asked) {
            return Err(String::from(NOT_ASKED));
        }
        let call = Call { to: call.to, value: 0, data: call.data, what, rows, tail };
        sign_and_send(&self.c.rpc, &self.signer, call, &self.c.how).map(|_| ())
    }
}

/// Whether `units` can move in one transfer: within what is spendable, of
/// which `most` is what `notes` notes allow; what is pending is named only
/// where there is some.
fn within(
    units: u128,
    (spendable, pending): (u128, u128),
    (most, notes): (u128, usize),
    label: &dyn Fn(u128) -> String,
) -> Result<(), String> {
    if units > spendable {
        let mut why = format!("This wallet can spend {} now, less than that.", label(spendable));
        if pending > 0 {
            why.push_str(&format!(
                " {} more is pending: it becomes spendable once any later transfer inserts it.",
                label(pending)
            ));
        }
        return Err(why);
    }
    if units > most {
        let which = if notes == 1 { "your largest note" } else { "your two largest notes" };
        return Err(format!(
            "The most one transfer can move is {} ({which}); send it in several payments.",
            label(most)
        ));
    }
    Ok(())
}

#[cfg(test)]
#[path = "spend_test.rs"]
mod tests;
