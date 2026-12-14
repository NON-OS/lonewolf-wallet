// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! One signing run at a time per wallet: a command that may sign holds an
//! exclusive lock on `lock` in the wallet folder until it ends. Two runs on
//! one vault would read the same nonce and the same notes, and the second
//! transaction would replace the first or spend a note twice. The system
//! drops the lock when the process ends, however it ends.

use std::fs::{File, OpenOptions};
use std::path::Path;

/// The lock of the wallet in `dir`; none where the folder does not exist
/// yet, as before `init` (the command then stops at the missing vault).
pub fn hold(dir: &Path) -> Result<Option<File>, String> {
    if !dir.is_dir() {
        return Ok(None);
    }
    let path = dir.join("lock");
    let mut options = OpenOptions::new();
    options.create(true).truncate(false).write(true);
    crate::keys::seal::owner_only(&mut options);
    let file = options.open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(_) => Err(String::from(
            "Another LØNEWOLF run holds this wallet. Wait for it to end: two runs at once would sign \
             with the same nonce or spend the same note.",
        )),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_second_run_on_one_wallet_is_refused() {
        let dir = std::env::temp_dir().join(format!("lw-lock-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let first = super::hold(&dir);
        assert!(matches!(first, Ok(Some(_))));
        assert!(super::hold(&dir).is_err());
        drop(first);
        assert!(matches!(super::hold(&dir), Ok(Some(_))));
        assert!(matches!(super::hold(&dir.join("none")), Ok(None)));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
