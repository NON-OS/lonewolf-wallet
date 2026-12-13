// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A new wallet. Its words are drawn here, from this machine, and nowhere
//! else: there is no import. They are shown once, checked back, and sealed
//! in a vault under a password.

use std::path::Path;

use super::init_words::{check, password, show, wipe};
use super::open::account;
use crate::keys::eth::{checksummed, Signer};
use crate::keys::seal::STRONG;
use crate::keys::{vault, words};
use crate::ui::{ask, banner, meter, motion, panel, style};

pub fn run(home: Option<&Path>, restore: bool) -> Result<(), String> {
    let path = vault::path(home)?;
    if path.exists() {
        return Err(format!("A wallet is already at {}. LØNEWOLF never replaces a vault.", path.display()));
    }
    let flow = if restore { "RESTORE" } else { "NEW WALLET" };
    wipe();
    banner::full();
    let words = if restore {
        panel::heading("Restore the wallet LØNEWOLF made for you");
        panel::row("the words", "the 24 words this program showed you, typed back, hidden");
        panel::row("no import", "words made by any other wallet are refused");
        words::restored(&ask::hidden("recovery words")?)?
    } else {
        panel::heading("A new wallet, from the randomness of this machine");
        panel::row("the words", "are the wallet: whoever holds them holds the funds");
        panel::row("write them", "on paper, offline. Never a photo, a cloud note or a website");
        panel::row("no import", "a wallet from elsewhere may have been seen; this one was not");
        panel::row("three steps", "write the 24 words, prove you wrote them, seal them");
        println!();
        ask::line("ready, with paper and pen? press Enter")?;
        let fresh = words::fresh()?;
        wipe();
        banner::step("NEW WALLET", 1, 3, "WORDS", "write these 24 words on paper, in order");
        show(&fresh);
        println!();
        ask::line("written down? press Enter")?;
        wipe();
        banner::step("NEW WALLET", 2, 3, "CHECK", "prove the paper copy is right");
        check(&fresh)?;
        fresh
    };
    wipe();
    banner::step(flow, 3, 3, "SEAL", "a password locks the words on this machine");
    let signer = Signer::from_words(&words)?;
    let nox1 = account(&words)?.address().map_err(|e| e.to_string())?;
    let eth = checksummed(&signer.address);
    let pass = password(&words)?;
    meter::spin("sealing", 0, "Argon2id, 256 MiB, 3 passes");
    let sealed = motion::during("sealing", "Argon2id, 256 MiB, 3 passes", || vault::seal(&words, &eth, &pass, &STRONG));
    meter::clear();
    let sealed = sealed?;
    // Open what was sealed before writing it, so a vault that would not open is never kept.
    let (back, named) = vault::open(&sealed, &pass)?;
    if back.as_str() != words.as_str() || named != eth {
        return Err(String::from("The sealed vault did not open to the same words. Nothing was written."));
    }
    vault::write(&path, &sealed)?;
    if style::json() {
        println!("{}", serde_json::json!({"vault": path.display().to_string(), "ethereum": eth, "nox1": nox1}));
        return Ok(());
    }
    wipe();
    banner::step(flow, 3, 3, "READY", "the wallet is sealed and ready");
    panel::heading("Wallet");
    panel::row("vault", &path.display().to_string());
    panel::row("ethereum", &eth);
    panel::row("settle", &checksummed(&Signer::settle(&words)?.address));
    panel::row("private nox1", &short(&nox1));
    panel::row("in full", "lonewolf address --full, to copy and share");
    panel::done("The wallet is made.");
    panel::tip("Next: lonewolf guide, then lonewolf doctor. Fund the Ethereum account only with what gas needs.");
    Ok(())
}

/// A long address cut to its two ends, enough to recognise it.
fn short(text: &str) -> String {
    let tail = text.len().saturating_sub(12);
    match (text.get(..24), text.get(tail..)) {
        (Some(head), Some(end)) if tail > 24 => format!("{head}…{end}"),
        _ => text.to_string(),
    }
}
