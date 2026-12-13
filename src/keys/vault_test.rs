// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;
use crate::keys::seal::Cost;

/* The weakest cost a vault may name, so the tests run in seconds. */
const TEST: Cost = Cost { m_kib: 65_536, t: 3, p: 1 };
const WORDS: &str = "test test test test test test test test test test test junk";

#[test]
fn a_vault_opens_with_its_password_only() {
    let text = seal(WORDS, "0xabc", "correct horse battery", &TEST).unwrap();
    let (words, account) = open(&text, "correct horse battery").unwrap();
    assert_eq!((words.as_str(), account.as_str()), (WORDS, "0xabc"));
    assert!(open(&text, "correct horse batterz").is_err());
}

#[test]
fn a_changed_header_or_cheaper_cost_does_not_open() {
    let text = seal(WORDS, "0xabc", "correct horse battery", &TEST).unwrap();
    let moved = text.replace("0xabc", "0xabd");
    assert!(open(&moved, "correct horse battery").is_err());
    let cheap = text.replace("\"t\": 3", "\"t\": 1");
    assert!(open(&cheap, "correct horse battery").is_err_and(|w| w.contains("too weak")));
}

#[test]
fn a_vault_is_written_once_and_only_its_owner_reads_it() {
    let dir = std::env::temp_dir().join(format!("lonewolf-test-{}", std::process::id()));
    let at = dir.join(FILE);
    let _ = std::fs::remove_dir_all(&dir);
    write(&at, "{}").unwrap();
    assert!(write(&at, "{}").is_err());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&at).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_cost_too_dear_to_open_is_refused() {
    use crate::keys::seal::Cost;
    assert!(Cost::checked(Some(262_144), Some(3), Some(1)).is_ok());
    assert!(Cost::checked(Some(8_388_608), Some(3), Some(1)).is_err());
    assert!(Cost::checked(Some(262_144), Some(65), Some(1)).is_err());
}
