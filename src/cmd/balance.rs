// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the wallet holds: public balances of the account, and the private
//! notes the pool holds for it, spendable and pending.

use serde_json::json;

use super::open::{session, unlock};
use super::read::{eth_balance, token_balance};
use super::Ctx;
use crate::keys::eth::Signer;
use crate::pool::amount::shown;
use crate::pool::asset::{self, KNOWN};
use crate::ui::{hero, panel, style};

pub fn run(c: &mut Ctx) -> Result<(), String> {
    let (words, signer) = unlock(c.home.as_deref())?;
    let s = session(&mut c.rpc, &words)?;
    let mut public = Vec::new();
    for a in KNOWN {
        let held = if asset::is_eth(&a) {
            eth_balance(&mut c.rpc, &signer.address)?
        } else {
            token_balance(&mut c.rpc, &a.address, &signer.address)?
        };
        public.push((a, held));
    }
    let settle = Signer::settle(&words)?;
    let gas = eth_balance(&mut c.rpc, &settle.address)?;
    let mut private = Vec::new();
    for h in s.held() {
        let known = asset::of(&h.asset);
        let unit = known.map(|a| crate::pool::unit::checked(&mut c.rpc, &a)).transpose()?.unwrap_or(1);
        let line = |units: u128| match known {
            Some(a) => format!("{} {}", shown(units.saturating_mul(unit), a.decimals, 9), a.name),
            None => format!("{units} units"),
        };
        private.push((known.map_or("token", |a| a.name), line(h.spendable), line(h.pending), h.notes));
    }
    if style::json() {
        let public: Vec<_> = public.iter().map(|(a, b)| json!({"asset": a.name, "base": b.to_string()})).collect();
        let private: Vec<_> =
            private.iter().map(|(n, s, p, k)| json!({"asset": n, "spendable": s, "pending": p, "notes": k})).collect();
        println!(
            "{}",
            json!({"public": public, "settle_wei": gas.to_string(), "private": private, "read_to": s.read_to()})
        );
        return Ok(());
    }
    let (lead, total) = private.first().map_or(("ETH", String::from("0 ETH")), |(n, s, _, _)| (*n, s.clone()));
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
    for (name, spendable, pending, notes) in &private {
        let noted = if *notes == 1 { String::from("1 note") } else { format!("{notes} notes") };
        panel::row(name, &format!("{spendable} spendable · {pending} pending · {noted}"));
    }
    panel::row("read to", &format!("block {}", s.read_to().saturating_sub(1)));
    if s.held().iter().any(|h| h.pending > 0) {
        panel::tip("Pending notes wait in the queue. Any later transfer can insert them, or run lonewolf insert.");
    } else {
        panel::tip("Leave change inside the pool, and withdraw amounts unlike any deposit: round figures blend in.");
    }
    Ok(())
}
