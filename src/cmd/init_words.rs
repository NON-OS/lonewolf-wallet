// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The backup check and the password. The words are shown once
//! (init_show.rs), then wiped from the screen and its scrollback.

use std::io::{IsTerminal, Write};

use zeroize::Zeroizing;

use crate::keys::vault::MIN_PASSWORD;
use crate::keys::words;
use crate::ui::{ask, panel};

/// Wipes the screen and the scrollback, where a terminal keeps them.
pub fn wipe() {
    if std::io::stdout().is_terminal() {
        print!("\x1b[3J\x1b[2J\x1b[H");
        let _ = std::io::stdout().flush();
    }
}

/// Asks eight words back, at places drawn at random. Three wrong answers
/// end the run with nothing written.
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
