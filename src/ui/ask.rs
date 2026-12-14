// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The questions: a password that never echoes, and the typed confirmation
//! before anything is signed. Scripts answer with `--yes` and
//! `LONEWOLF_PASSWORD`; nothing else skips a question.

use std::io::{BufRead, IsTerminal, Write};

use zeroize::Zeroizing;

use super::style::{ice, moon};

/// A question as it is shown: a mark, the question, and room to answer.
fn asked(prompt: &str) -> String {
    format!("     {} {} ", ice("›"), moon(&format!("{prompt}:")))
}

/// A password, from `LONEWOLF_PASSWORD` or typed without echo.
pub fn password(prompt: &str) -> Result<Zeroizing<String>, String> {
    super::card::flush();
    if let Ok(given) = std::env::var("LONEWOLF_PASSWORD") {
        return Ok(Zeroizing::new(given));
    }
    if !std::io::stdin().is_terminal() {
        return Err(String::from("No terminal to ask the password on; set LONEWOLF_PASSWORD."));
    }
    rpassword::prompt_password(asked(prompt))
        .map(Zeroizing::new)
        .map_err(|e| format!("The password could not be read: {e}"))
}

/// One line typed by the person, trimmed. The question goes to stderr
/// under `--json`, so stdout keeps its one document.
pub fn line(prompt: &str) -> Result<Zeroizing<String>, String> {
    super::card::flush();
    if super::style::json() {
        eprint!("{}", asked(prompt));
    } else {
        print!("{}", asked(prompt));
    }
    std::io::stdout().flush().and_then(|()| std::io::stderr().flush()).map_err(|e| e.to_string())?;
    let mut got = Zeroizing::new(String::new());
    std::io::stdin().lock().read_line(&mut got).map_err(|e| e.to_string())?;
    Ok(Zeroizing::new(got.trim().to_string()))
}

/// The typed confirmation: the person types `word`, then `tail` where an
/// address has no checksum to catch a mistyped character, or nothing is signed.
pub fn confirm(word: &str, yes: bool, tail: Option<&str>) -> Result<(), String> {
    super::card::flush();
    if yes {
        return Ok(());
    }
    if !std::io::stdin().is_terminal() {
        return Err(String::from("Nothing was signed: confirm in a terminal, or pass --yes."));
    }
    let typed = line(&format!("type {word} to sign, anything else stops"))?;
    if typed.as_str() != word {
        return Err(String::from("Stopped. Nothing was signed."));
    }
    let Some(tail) = tail else { return Ok(()) };
    let typed = line("type the last 6 characters of the receiver, from where you copied it")?;
    if !typed.eq_ignore_ascii_case(tail) {
        return Err(format!("Those are not the last 6 characters of the receiver ({tail}). Nothing was signed."));
    }
    Ok(())
}

/// A secret line, such as recovery words: hidden in a terminal, one line
/// of stdin otherwise.
pub fn hidden(prompt: &str) -> Result<Zeroizing<String>, String> {
    super::card::flush();
    if !std::io::stdin().is_terminal() {
        let mut got = Zeroizing::new(String::new());
        std::io::stdin().lock().read_line(&mut got).map_err(|e| e.to_string())?;
        return Ok(Zeroizing::new(got.trim().to_string()));
    }
    rpassword::prompt_password(asked(prompt))
        .map(|t| {
            let t = Zeroizing::new(t);
            Zeroizing::new(t.trim().to_string())
        })
        .map_err(|e| format!("The words could not be read: {e}"))
}
