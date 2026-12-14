// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A transaction signed and maybe sent, not yet seen in a block. Before it
//! is broadcast a marker is written in the wallet folder: its hash, nonce,
//! account and what it does. Until that nonce is mined no other transaction
//! of the account is signed, unless `--replace` asks for one in its place;
//! the receipt, or the nonce moving past it, removes the marker.

use std::fs::OpenOptions;
use std::io::Write;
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
}

fn file(dir: &Path, from: &[u8; 20]) -> PathBuf {
    dir.join(format!("pending-{}.json", hex(from)))
}

/// Writes the marker of `from` before its transaction is broadcast.
pub fn write(dir: &Path, from: &[u8; 20], m: &Marker) -> Result<(), String> {
    let v = json!({"hash": m.hash, "nonce": m.nonce, "from": checksummed(from), "what": m.what,
                   "tip": m.tip.to_string(), "max_fee": m.max_fee.to_string()});
    let path = file(dir, from);
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    crate::keys::seal::owner_only(&mut options);
    let mut f = options.open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    f.write_all(v.to_string().as_bytes()).and_then(|()| f.sync_all()).map_err(|e| format!("{}: {e}", path.display()))
}

/// The marker of `from`, if one is there.
pub fn read(dir: &Path, from: &[u8; 20]) -> Option<Marker> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(file(dir, from)).ok()?).ok()?;
    let text = |k: &str| v.get(k).and_then(Value::as_str).map(String::from);
    let wei = |k: &str| text(k).and_then(|t| t.parse::<u128>().ok());
    Some(Marker {
        hash: text("hash")?,
        nonce: v.get("nonce").and_then(Value::as_u64)?,
        tip: wei("tip")?,
        max_fee: wei("max_fee")?,
        what: text("what").unwrap_or_default(),
    })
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
    let Some(m) = read(dir, from) else { return Ok(None) };
    let latest = rpc.number("eth_getTransactionCount", json!([checksummed(from), "latest"]))?;
    if latest > u128::from(m.nonce) {
        clear(dir, from);
        return Ok(None);
    }
    if replace {
        return Ok(Some(m));
    }
    Err(format!(
        "A transaction of this account is not mined yet ({}, nonce {}). Nothing new was signed.\n{}\n\
         To send one in its place, with the same nonce and a higher fee, pass --replace.",
        crate::ui::text::clean(&m.what),
        m.nonce,
        advice(&m.hash, &checksummed(from), m.nonce)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_marker_is_written_read_and_cleared() {
        let dir = std::env::temp_dir().join(format!("lw-pending-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let m = Marker { hash: format!("0x{}", "ab".repeat(32)), nonce: 7, tip: 5, max_fee: 9, what: "X".into() };
        assert!(write(&dir, &[1; 20], &m).is_ok());
        assert_eq!(read(&dir, &[1; 20]), Some(m));
        assert_eq!(read(&dir, &[2; 20]), None);
        clear(&dir, &[1; 20]);
        assert_eq!(read(&dir, &[1; 20]), None);
        assert!(advice("0xab", "0xA", 7).contains("moved past 7"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
