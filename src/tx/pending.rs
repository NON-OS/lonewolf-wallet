// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A transaction signed and maybe sent, not yet seen in a block. Before it
//! is broadcast a marker is written in the wallet folder, whole or not at
//! all: its hash, nonce, account, what it does and the hashes it replaces.
//! Until that nonce is mined no other transaction of the account is signed,
//! unless `--replace` asks for one in its place; the receipt, or the nonce
//! moving past it, removes the marker.

use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::keys::eth::checksummed;
use crate::keys::seal::hex;
use crate::net::Rpc;

/// What a marker holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marker {
    pub hash: String,
    pub nonce: u64,
    pub tip: u128,
    pub max_fee: u128,
    pub what: String,
    /// Earlier transactions of the same nonce, any of which may land instead.
    pub before: Vec<String>,
}

const DAMAGED: &str = "It marks a transaction of this account that may still land, so nothing was signed. \
                       Move the file away only once a block explorer shows no transaction of the account waits.";

fn file(dir: &Path, from: &[u8; 20]) -> PathBuf {
    dir.join(format!("pending-{}.json", hex(from)))
}

/// Writes the marker of `from` before its transaction is broadcast.
pub fn write(dir: &Path, from: &[u8; 20], m: &Marker) -> Result<(), String> {
    let v = json!({"hash": m.hash, "nonce": m.nonce, "from": checksummed(from), "what": m.what,
                   "tip": m.tip.to_string(), "max_fee": m.max_fee.to_string(), "before": m.before});
    let path = file(dir, from);
    let new = path.with_extension("json.new");
    let failed = |e: std::io::Error| format!("{}: {e}", path.display());
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    crate::keys::seal::owner_only(&mut options);
    let mut f = options.open(&new).map_err(failed)?;
    f.write_all(v.to_string().as_bytes()).and_then(|()| f.sync_all()).map_err(failed)?;
    std::fs::rename(&new, &path).map_err(failed)?;
    #[cfg(unix)]
    std::fs::File::open(dir).and_then(|d| d.sync_all()).map_err(failed)?;
    Ok(())
}

fn parsed(text: &str) -> Option<Marker> {
    let v: Value = serde_json::from_str(text).ok()?;
    let text = |k: &str| v.get(k).and_then(Value::as_str).map(String::from);
    let wei = |k: &str| text(k).and_then(|t| t.parse::<u128>().ok());
    let before = v.get("before").and_then(Value::as_array).map_or(Some(Vec::new()), |a| {
        a.iter().map(|h| h.as_str().filter(|h| crate::ui::text::is_hash(h)).map(String::from)).collect()
    });
    Some(Marker {
        hash: text("hash").filter(|h| crate::ui::text::is_hash(h))?,
        nonce: v.get("nonce").and_then(Value::as_u64)?,
        tip: wei("tip")?,
        max_fee: wei("max_fee")?,
        what: text("what").unwrap_or_default(),
        before: before?,
    })
}

/// The marker of `from`: none where no file is, and an error where one is
/// that cannot be read, so a damaged marker never passes for no marker.
pub fn read(dir: &Path, from: &[u8; 20]) -> Result<Option<Marker>, String> {
    let path = file(dir, from);
    match std::fs::read_to_string(&path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
        Ok(text) => parsed(&text).map(Some).ok_or_else(|| format!("{} cannot be read. {DAMAGED}", path.display())),
    }
}

pub fn clear(dir: &Path, from: &[u8; 20]) {
    let _ = std::fs::remove_file(file(dir, from));
}

/// What to do while a transaction may still be on its way.
pub fn advice(hash: &str, from: &str, nonce: u64) -> String {
    format!(
        "It may have reached a relay and may still land: {hash}\n\
         Do not send it again until lonewolf explore tx {hash} shows it failed, \
         or the nonce of {from} has moved past {nonce}."
    )
}

/// Before a new transaction of `from`: none when nothing waits (a marker
/// whose nonce was mined is removed), the marker to replace with
/// `replace`, and a refusal otherwise.
pub fn guard(dir: &Path, from: &[u8; 20], rpc: &mut Rpc, replace: bool) -> Result<Option<Marker>, String> {
    let Some(m) = read(dir, from)? else { return Ok(None) };
    let latest = rpc.number("eth_getTransactionCount", json!([checksummed(from), "latest"]))?;
    if latest > u128::from(m.nonce) {
        clear(dir, from);
        return Ok(None);
    }
    if replace {
        return Ok(Some(m));
    }
    let earlier = m.before.iter().map(|h| format!("\nIt replaces {h}, which may land instead.")).collect::<String>();
    Err(format!(
        "A transaction of this account is not mined yet ({}, nonce {}). Nothing new was signed.\n{}{earlier}\n\
         To send one in its place, with the same nonce and a higher fee, pass --replace.",
        crate::ui::text::clean(&m.what),
        m.nonce,
        advice(&m.hash, &checksummed(from), m.nonce)
    ))
}

#[cfg(test)]
#[path = "pending_test.rs"]
mod tests;
