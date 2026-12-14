// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The home screen, for `lonewolf` alone: the banner, then every command in
//! the order a wallet lives, with the next one to run marked.

use std::path::Path;

use crate::keys::vault;
use crate::ui::frame::{spread, wide};
use crate::ui::style::{ash, bold, dim, json, ASH, ICE, VENOM};
use crate::ui::text::{pad, width};
use crate::ui::{banner, card, panel};

const GROUPS: [(&str, &[(&str, &str)]); 4] = [
    ("BEGIN", &[("init", "a new wallet: 24 words, checked on paper, sealed here")]),
    (
        "MONEY",
        &[
            ("balance", "what the wallet holds, in the open and in the pool"),
            ("deposit", "from the Ethereum account into the pool:  deposit 0.1 eth"),
            ("send", "pay a nox1 address privately:  send 0.05 eth nox1..."),
            ("withdraw", "out of the pool to a fresh account:  withdraw 0.05 eth 0x..."),
            ("insert", "pending notes into the tree, so they can be spent"),
            ("claim", "a payout the pool holds for a receiver that refused it"),
        ],
    ),
    (
        "CHAIN",
        &[("status", "the pool on chain, its code checked"), ("explore", "me, tx HASH, address 0x..., block N, pool")],
    ),
    (
        "CARE",
        &[
            ("guide", "privacy, chapter by chapter, offline"),
            ("doctor", "this installation checked, vault to pool"),
            ("address", "the addresses to be paid at, offline"),
        ],
    ),
];

pub fn run(home: Option<&Path>) -> Result<(), String> {
    if json() {
        return Err(String::from("Name a command; lonewolf --help lists them."));
    }
    let fresh = !vault::path(home).is_ok_and(|p| p.exists());
    banner::full();
    card::open("Commands");
    for (group, commands) in GROUPS {
        for (i, (name, what)) in commands.iter().enumerate() {
            let label = if i == 0 { bold(ASH, group) } else { String::new() };
            let next = (fresh && *name == "init") || (!fresh && *name == "balance");
            let name = if next { bold(VENOM, name) } else { bold(ICE, name) };
            let line = format!("{}{}{}", pad(&label, 8), pad(&name, 10), ash(what));
            let room = wide().saturating_sub(4);
            let mark = match next {
                false => String::new(),
                true if width(&line).saturating_add(16) <= room => bold(VENOM, "◂ START HERE"),
                true => bold(VENOM, "◂"),
            };
            card::line(&spread(&line, &mark, room));
        }
        if group != "CARE" {
            card::line("");
        }
    }
    card::line("");
    card::line(&format!("{}{}", pad("", 18), dim("every command takes --help:  lonewolf deposit --help")));
    panel::tip("Everything goes through Tor unless told otherwise. LONEWOLF_STILL=1 stops the motion.");
    Ok(())
}
