// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the wallet holds: public balances of the account, and the private
//! notes the pool holds for it, spendable and pending.

use serde_json::json;

use super::open::{session, unlock};
use super::read::{eth_balance, token_balance};
use super::Ctx;
use crate::keys::eth::checksummed;
use crate::keys::eth::Signer;
use crate::pool::amount::shown;
use crate::pool::asset::{self, KNOWN};
use crate::ui::{hero, panel, style};

pub fn run(c: &mut Ctx) -> Result<(), String> {
    let (words, signer) = unlock(c.home.as_deref())?;
    let s = session(&mut c.rpc, &words)?;
    // Each account, and the assets held in the pool, over circuits of their
    // own; the account and the settle account each go first to a node of
    // their own, so no node is asked both.
    let mut id = c.rpc.apart_by(1)?;
    let mut public = Vec::new();
    for a in KNOWN {
        let held = if asset::is_eth(&a) {
            eth_balance(&mut id, &signer.address)?
        } else {
            token_balance(&mut id, &a.address, &signer.address)?
        };
        public.push((a, held));
    }
    let settle = Signer::settle(&words)?;
    let gas = eth_balance(&mut c.rpc.apart_by(2)?, &settle.address)?;
    let mut units = c.rpc.apart()?;
    let mut private = Vec::new();
    let mut unknown = Vec::new();
    for h in s.held() {
        let Some(a) = asset::of(&h.asset) else {
            unknown.push(checksummed(&h.asset));
            continue;
        };
        let unit = crate::pool::unit::checked(&mut units, &a)?;
        let line = |u: u128| format!("{} {}", shown(u.saturating_mul(unit), a.decimals, 9), a.name);
        let (most, used) = super::notes::most(&s, &a.address);
        let which = if used > 1 { "the two largest notes" } else { "the largest note" };
        private.push((a.name, line(h.spendable), line(h.pending), h.notes, format!("{}, {which}", line(most))));
    }
    if style::json() {
        let public: Vec<_> = public.iter().map(|(a, b)| json!({"asset": a.name, "base": b.to_string()})).collect();
        let private: Vec<_> = private
            .iter()
            .map(|(n, s, p, k, m)| json!({"asset": n, "spendable": s, "pending": p, "notes": k, "one_transfer": m}))
            .collect();
        let (gas, read_to, one_node) = (gas.to_string(), s.read_to(), c.rpc.alone());
        let all = json!({"public": public, "settle_wei": gas, "private": private, "unknown": unknown,
            "read_to": read_to, "one_node": one_node});
        println!("{all}");
        return Ok(());
    }
    let (lead, total) = private.first().map_or(("ETH", String::from("0 ETH")), |(n, s, ..)| (*n, s.clone()));
    hero::hero(&format!("PRIVATE {lead}"), &total, "spendable inside the pool, seen by no one");
    panel::heading("Public, on the account");
    for (a, held) in &public {
        panel::row(a.name, &format!("{} {}", shown(*held, a.decimals, 9), a.name));
    }
    panel::row("ETH · settle", &format!("{} ETH", shown(gas, 18, 9)));
    panel::heading("Private, in the pool");
    if private.is_empty() {
        panel::row("nothing yet", "lonewolf deposit 0.01 eth");
    }
    for (name, spendable, pending, notes, largest) in &private {
        let noted = if *notes == 1 { String::from("1 note") } else { format!("{notes} notes") };
        panel::row(name, &format!("{spendable} spendable · {pending} pending · {noted}"));
        panel::row("one transfer", &format!("at most {largest}"));
    }
    for token in &unknown {
        panel::row("token", &format!("{token}: notes this version cannot spend"));
    }
    panel::row("read to", &format!("block {}", s.read_to().saturating_sub(1)));
    if c.rpc.alone() {
        panel::row("checked by", "one node only: unverified");
    }
    if s.held().iter().any(|h| h.pending > 0) {
        panel::tip("Pending notes wait in the queue until any later transfer, of anyone, inserts them. Inserting them yourself soon after a deposit links it to the settle account.");
    } else {
        panel::tip("Leave change inside the pool, and withdraw amounts unlike any deposit: round figures blend in.");
    }
    Ok(())
}
