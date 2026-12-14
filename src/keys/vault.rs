// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The vault: the words sealed with XChaCha20-Poly1305 under a key Argon2id
//! draws from the password (256 MiB, 3 passes). The header is the associated
//! data, so a changed cost, salt or account fails to open. It is written to
//! a new file that only this user may read, then moved into place.

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use serde_json::{json, Value};
use zeroize::Zeroizing;

use super::seal::{hex, unhex, Cost};

pub const FILE: &str = "vault.json";
pub const MIN_PASSWORD: usize = 12;

/// The header that binds the sealed words to their cost and account.
fn header(cost: &Cost, salt: &str, account: &str) -> String {
    format!("lonewolf vault 1|argon2id|{}|{}|{}|{salt}|{account}", cost.m_kib, cost.t, cost.p)
}

fn key(password: &str, salt: &[u8], cost: &Cost) -> Result<Zeroizing<[u8; 32]>, String> {
    let params = Params::new(cost.m_kib, cost.t, cost.p, Some(32)).map_err(|e| e.to_string())?;
    let mut out = Zeroizing::new([0u8; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(password.as_bytes(), salt, out.as_mut())
        .map_err(|e| format!("The key could not be drawn: {e}"))?;
    Ok(out)
}

/// The vault of `words` for `account` under `password`, as JSON text.
pub fn seal(words: &str, account: &str, password: &str, cost: &Cost) -> Result<String, String> {
    let (mut salt, mut nonce) = ([0u8; 16], [0u8; 24]);
    getrandom::getrandom(&mut salt).and_then(|()| getrandom::getrandom(&mut nonce)).map_err(|e| e.to_string())?;
    let (salt_hex, k) = (hex(&salt), key(password, &salt, cost)?);
    let aad = header(cost, &salt_hex, account);
    let cipher = XChaCha20Poly1305::new(k.as_ref().into());
    let sealed = cipher
        .encrypt(XNonce::from_slice(&nonce), Payload { msg: words.as_bytes(), aad: aad.as_bytes() })
        .map_err(|_| String::from("The words could not be sealed."))?;
    let v = json!({"lonewolf": 1, "kdf": "argon2id", "m_kib": cost.m_kib, "t": cost.t, "p": cost.p,
                   "salt": salt_hex, "nonce": hex(&nonce), "sealed": hex(&sealed), "account": account});
    serde_json::to_string_pretty(&v).map_err(|e| e.to_string())
}

/// The words of a vault, and the account it names, under `password`.
pub fn open(text: &str, password: &str) -> Result<(Zeroizing<String>, String), String> {
    let v: Value = serde_json::from_str(text).map_err(|_| String::from("The vault is not a LØNEWOLF vault."))?;
    let field = |name: &str| v.get(name).and_then(Value::as_str).map(String::from);
    let number = |name: &str| v.get(name).and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok());
    let (Some(salt), Some(nonce), Some(sealed), Some(account)) =
        (field("salt"), field("nonce"), field("sealed"), field("account"))
    else {
        return Err(String::from("The vault is missing a field."));
    };
    let cost = Cost::checked(number("m_kib"), number("t"), number("p"))?;
    let k = key(password, &unhex(&salt)?, &cost)?;
    let aad = header(&cost, &salt, &account);
    let nonce = unhex(&nonce)?;
    if nonce.len() != 24 {
        return Err(String::from("The vault nonce is not 24 bytes."));
    }
    let words = XChaCha20Poly1305::new(k.as_ref().into())
        .decrypt(XNonce::from_slice(&nonce), Payload { msg: &unhex(&sealed)?, aad: aad.as_bytes() })
        .map_err(|_| {
            String::from(
                "Wrong password, or the vault was changed.\n\
                 With the recovery words, restore into another folder: lonewolf --home NEWDIR init --restore",
            )
        })?;
    let words = Zeroizing::new(String::from_utf8(words).map_err(|_| String::from("The vault is garbled."))?);
    Ok((words, account))
}

/// Where the vault lives: `home`, or ~/.lonewolf.
pub fn path(home: Option<&Path>) -> Result<PathBuf, String> {
    let base = match home {
        Some(h) => h.to_path_buf(),
        None => dirs_home().ok_or("No home folder; pass --home.")?.join(".lonewolf"),
    };
    Ok(base.join(FILE))
}

fn dirs_home() -> Option<PathBuf> {
    std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from)
}

/// Writes a new vault; refuses to replace one.
pub fn write(path: &Path, text: &str) -> Result<(), String> {
    if path.exists() {
        return Err(format!("A vault is already at {}; nothing was replaced.", path.display()));
    }
    let dir = path.parent().ok_or("The vault has no folder.")?;
    if !dir.exists() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        super::seal::private_dir(dir)?;
    }
    let mut tag = [0u8; 8];
    getrandom::getrandom(&mut tag).map_err(|e| format!("No randomness: {e}"))?;
    let part = dir.join(format!(".vault.{}.part", super::seal::hex(&tag)));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    super::seal::owner_only(&mut options);
    let mut f: File = options.open(&part).map_err(|e| format!("{}: {e}", part.display()))?;
    let wrote = f.write_all(text.as_bytes()).and_then(|()| f.sync_all());
    // A hard link never replaces a file: a vault that appeared meanwhile stays.
    let placed = wrote.and_then(|()| fs::hard_link(&part, path));
    let _ = fs::remove_file(&part);
    placed.map_err(|e| format!("{}: {e}; nothing was replaced.", path.display()))?;
    #[cfg(unix)]
    File::open(dir).and_then(|d| d.sync_all()).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
#[path = "vault_test.rs"]
mod tests;
