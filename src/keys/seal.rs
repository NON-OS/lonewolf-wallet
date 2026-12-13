// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The small parts of the vault: its cost, hex, and file permissions that
//! leave the words to their owner on every platform that has them.

use std::fs::OpenOptions;
use std::path::Path;

/// The cost of Argon2id: memory in KiB, passes, lanes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cost {
    pub m_kib: u32,
    pub t: u32,
    pub p: u32,
}

/// 256 MiB and 3 passes: above the OWASP floor for Argon2id many times over.
pub const STRONG: Cost = Cost { m_kib: 262_144, t: 3, p: 1 };

impl Cost {
    /// The cost a vault names, refused below 64 MiB and 3 passes, so a
    /// vault cannot be rewritten to a cost that is cheap to guess, and above
    /// 4 GiB and 64 passes, so a vault cannot hang the machine that opens it.
    pub fn checked(m_kib: Option<u32>, t: Option<u32>, p: Option<u32>) -> Result<Cost, String> {
        match (m_kib, t, p) {
            (Some(m), Some(t), Some(p))
                if (65_536..=4_194_304).contains(&m) && (3..=64).contains(&t) && (1..=16).contains(&p) =>
            {
                Ok(Cost { m_kib: m, t, p })
            }
            _ => Err(String::from("The vault names a cost that is too weak; it was not opened.")),
        }
    }
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn unhex(s: &str) -> Result<Vec<u8>, String> {
    let bad = || String::from("The vault holds a value that is not hex.");
    if !s.len().is_multiple_of(2) {
        return Err(bad());
    }
    (0..s.len())
        .step_by(2)
        .map(|i| s.get(i..i.saturating_add(2)).and_then(|p| u8::from_str_radix(p, 16).ok()).ok_or_else(bad))
        .collect()
}

#[cfg(unix)]
pub fn owner_only(options: &mut OpenOptions) {
    use std::os::unix::fs::OpenOptionsExt;
    options.mode(0o600);
}

#[cfg(not(unix))]
pub fn owner_only(_: &mut OpenOptions) {}

#[cfg(unix)]
pub fn private_dir(dir: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    // Only a folder made for the vault: one the person named is theirs to set.
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())
}

#[cfg(not(unix))]
pub fn private_dir(_: &Path) -> Result<(), String> {
    Ok(())
}
