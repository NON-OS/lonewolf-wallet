// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A signed transaction out to the relays. Its hash is printed and its
//! marker written before anything is sent, so whatever happens next, an
//! error, a lost connection or Ctrl-C, the person holds the hash and the
//! wallet refuses to sign over it until its nonce is mined.

use std::path::Path;

use serde_json::Value;

use super::pending::{self, advice, Marker};
use super::sign::Tx;
use crate::keys::eth::{checksummed, Signer};
use crate::keys::seal::hex;
use crate::net::Rpc;
use crate::ui::panel;

/// Signs `tx`, marks it, sends it and follows it to its receipt.
pub fn out(id: &mut Rpc, signer: &Signer, tx: &Tx, what: &str, dir: &Path) -> Result<Value, String> {
    let signed = tx.signed(signer)?;
    let raw = format!("0x{}", hex(&signed));
    let hash = format!("0x{}", hex(&stark8::keccak::keccak256(&signed)));
    let from = checksummed(&signer.address);
    // A transaction of the same nonce it replaces stays in the marker: it may land instead.
    let mut before = pending::read(dir, &signer.address)?.filter(|m| m.nonce == tx.nonce).map_or(Vec::new(), |m| {
        let mut all = m.before;
        all.push(m.hash);
        all
    });
    before.retain(|h| *h != hash);
    let marker =
        Marker { hash: hash.clone(), nonce: tx.nonce, tip: tx.tip, max_fee: tx.max_fee, what: what.into(), before };
    pending::write(dir, &signer.address, &marker)?;
    panel::kept("signed", &hash);
    let told = id.send_raw(&raw).map_err(|why| {
        format!("Sending failed: {}\n{}", crate::ui::text::clean(&why), advice(&hash, &from, tx.nonce))
    })?;
    if !told.eq_ignore_ascii_case(&hash) {
        panel::warn(&format!("The relay answered another hash, {told}; following the true one."));
    }
    panel::kept("sent", &hash);
    panel::kept(
        "if stopped",
        &format!("Ctrl-C stops the wait, not the transaction: follow it with lonewolf explore tx {hash}"),
    );
    super::receipt::follow(id, &hash, &signer.address, tx.nonce, dir)
}
