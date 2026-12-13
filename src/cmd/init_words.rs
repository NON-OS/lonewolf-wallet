// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The recovery words on screen, the backup check, and the password. The
//! words are shown once, then wiped from the screen and its scrollback.

use std::io::{IsTerminal, Write};

use zeroize::Zeroizing;

use crate::keys::vault::MIN_PASSWORD;
use crate::keys::words;
use crate::ui::style::{ash, dim, moon, paint, ICE};
use crate::ui::text::pad;
use crate::ui::{ask, panel};

/// The 24 words in a double frame, three columns of eight, numbered down
/// each column as they are written on paper.
pub fn show(text: &str) {
    crate::ui::card::flush();
    const CELL: usize = 20;
    let list: Vec<&str> = text.split(' ').collect();
    let rows = list.len().div_ceil(3);
    let inner = CELL.saturating_mul(3).saturating_add(4);
    let edge = |s: &str| paint(ICE, s);
    let line = |body: &str| Zeroizing::new(format!("   {}{}{}\n", edge("║"), pad(body, inner), edge("║")));
    let title = " RECOVERY WORDS · 24 ";
    let side = inner.saturating_sub(title.chars().count()) / 2;
    let rest = inner.saturating_sub(side).saturating_sub(title.chars().count());
    let mut out = Zeroizing::new(format!(
        "\n   {}{}{}\n",
        edge(&format!("╔{}", "═".repeat(side))),
        moon(title),
        edge(&format!("{}╗", "═".repeat(rest)))
    ));
    out.push_str(&line(""));
    for r in 0..rows {
        let mut body = Zeroizing::new(String::from("  "));
        for c in 0..3usize {
            let at = c.saturating_mul(rows).saturating_add(r);
            if let Some(w) = list.get(at) {
                let cell = Zeroizing::new(format!("{}  {}", dim(&format!("{:>2}", at.saturating_add(1))), moon(w)));
                body.push_str(&Zeroizing::new(pad(&cell, CELL)));
            }
        }
        out.push_str(&line(&body));
    }
    out.push_str(&line(""));
    out.push_str(&line(&format!("  {}", ash("paper only · never a photo, a cloud note or a website"))));
    out.push_str(&format!("   {}\n", edge(&format!("╚{}╝", "═".repeat(inner)))));
    // With --json the one document on stdout stays clean; the words go to the terminal.
    if crate::ui::style::json() {
        eprint!("{}", out.as_str());
    } else {
        print!("{}", out.as_str());
    }
}

/// Wipes the screen and the scrollback, where a terminal keeps them.
pub fn wipe() {
    if std::io::stdout().is_terminal() {
        print!("\x1b[3J\x1b[2J\x1b[H");
        let _ = std::io::stdout().flush();
    }
}

/// Asks four words back. Three wrong answers end the run with nothing written.
pub fn check(text: &str) -> Result<(), String> {
    let list: Vec<&str> = text.split(' ').collect();
    panel::heading("Backup check: type the words at these places");
    let mut misses = 0u8;
    for at in words::quiz()? {
        loop {
            let typed = ask::line(&format!("word {at}"))?;
            let want = list.get(at.saturating_sub(1)).copied().unwrap_or("");
            if typed.trim().eq_ignore_ascii_case(want) {
                break;
            }
            misses = misses.saturating_add(1);
            if misses >= 3 {
                return Err(String::from("The backup check failed three times. Nothing was written; run init again."));
            }
            panel::warn("That is not the word at that place. Look at your written copy.");
        }
    }
    Ok(())
}

/// A new password, typed twice, at least 12 characters, and not made of the words.
pub fn password(text: &str) -> Result<Zeroizing<String>, String> {
    panel::heading(&format!("A password for this machine, {MIN_PASSWORD} characters or more"));
    let first = ask::password("password")?;
    if first.chars().count() < MIN_PASSWORD {
        return Err(format!("The password is shorter than {MIN_PASSWORD} characters. Nothing was written."));
    }
    let lower = Zeroizing::new(first.to_lowercase());
    if text.split(' ').any(|w| lower.contains(w) && w.len() >= 4) {
        return Err(String::from("The password holds one of the recovery words. Nothing was written."));
    }
    if std::env::var_os("LONEWOLF_PASSWORD").is_none() && ask::password("password again")?.as_str() != first.as_str() {
        return Err(String::from("The two passwords differ. Nothing was written."));
    }
    Ok(first)
}
