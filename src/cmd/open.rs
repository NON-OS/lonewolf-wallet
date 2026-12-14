// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Opening the wallet: the vault under its password, the Ethereum account
//! of its words checked against the one it names, and the pool read.

use std::path::Path;

use shield_pool_wallet::{Pool, Session};
use zeroize::Zeroizing;

use crate::keys::eth::{checksummed, Signer};
use crate::keys::vault;
use crate::net::hosts::CHAIN_ID;
use crate::net::Rpc;
use crate::pool::{FROM_BLOCK, POOL};
use crate::ui::{ask, meter, panel};

/// The vault as text, or the way to make one.
pub fn vault_text(home: Option<&Path>) -> Result<String, String> {
    let path = vault::path(home)?;
    std::fs::read_to_string(&path).map_err(|_| format!("No wallet at {}. Make one: lonewolf init", path.display()))
}

/// The deposit account the vault names in its public header: no password.
pub fn vault_account(home: Option<&Path>) -> Result<[u8; 20], String> {
    let v: serde_json::Value = serde_json::from_str(&vault_text(home)?).map_err(|_| "The vault is garbled.")?;
    super::read::address(v.get("account").and_then(|a| a.as_str()).unwrap_or(""))
}

/// The words and the Ethereum signer of the vault, after its password.
pub fn unlock(home: Option<&Path>) -> Result<(Zeroizing<String>, Signer), String> {
    let text = vault_text(home)?;
    let password = ask::password("vault password")?;
    let (words, account) = vault::open(&text, &password)?;
    let signer = Signer::from_words(&words)?;
    if checksummed(&signer.address) != account {
        return Err(String::from("The vault names another account than its words open; it was changed."));
    }
    Ok((words, signer))
}

/// The settle account of the words, which sends every pool transfer,
/// refused before any proof is made when it holds no gas. Its balance is
/// asked over circuits of its own, never with the reads of the pool.
pub fn settler(rpc: &Rpc, words: &str, deposit: &Signer) -> Result<Signer, String> {
    let signer = Signer::settle(words)?;
    if super::read::eth_balance(&mut rpc.apart()?, &signer.address)? == 0 {
        return Err(format!(
            "The settle account {} holds no ETH for gas.\n\
             It sends every pool transfer, so the chain never shows the deposit account {} withdrawing.\n\
             Fund it from a source that never touched the deposit account.",
            checksummed(&signer.address),
            checksummed(&deposit.address)
        ));
    }
    Ok(signer)
}

/// The pool account of the words, nothing read yet.
pub fn account(words: &str) -> Result<Session, String> {
    Session::open(words, Pool { chain_id: CHAIN_ID, address: POOL }, FROM_BLOCK).map_err(|e| e.to_string())
}

/// The pool account, read to the head of the chain.
pub fn session(rpc: &mut Rpc, words: &str) -> Result<Session, String> {
    let mut s = account(words)?;
    let seen = |block: u64, head: u64| {
        let (done, all) = (block.saturating_sub(FROM_BLOCK), head.saturating_sub(FROM_BLOCK));
        meter::show("reading the pool", done, all, &format!("block {block} of {head}"));
    };
    let _ = rpc.disagreement();
    let read = s.sync(rpc, &seen).map_err(|e| rpc.disagreement().unwrap_or_else(|| e.to_string()));
    meter::clear();
    read?;
    crate::pool::anchor::held(rpc, &s)?;
    Ok(s)
}

/// Both addresses, from the vault alone: nothing goes over the network.
pub fn address(home: Option<&Path>, full: bool) -> Result<(), String> {
    let (words, signer) = unlock(home)?;
    let s = account(&words)?;
    let nox1 = s.address().map_err(|e| e.to_string())?;
    let eth = checksummed(&signer.address);
    let settle = checksummed(&Signer::settle(&words)?.address);
    if crate::ui::style::json() {
        println!("{}", serde_json::json!({"ethereum": eth, "settle": settle, "nox1": nox1}));
        return Ok(());
    }
    crate::ui::banner::screen(
        "ADDRESS",
        "where to be paid: in the open, and in private",
        &crate::ui::banner::offline(),
    );
    panel::heading("Addresses");
    panel::row("ethereum", &eth);
    panel::row("settle", &settle);
    let shown = if full { nox1.clone() } else { super::read::nox_shown(&nox1) };
    panel::row("private nox1", &shown);
    if full {
        panel::row("check", &super::read::nox_shown(&nox1));
    }
    panel::tip("Give the nox1 address for private payments. The ethereum account deposits; the settle account sends every pool transfer. Fund them from sources that never meet.");
    Ok(())
}
