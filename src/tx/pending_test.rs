// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lw-pending-{name}-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn marker() -> Marker {
    let hash = format!("0x{}", "ab".repeat(32));
    Marker { hash, nonce: 7, tip: 5, max_fee: 9, what: "X".into(), before: vec![format!("0x{}", "cd".repeat(32))] }
}

#[test]
fn a_marker_is_written_read_and_cleared() {
    let dir = folder("rw");
    assert!(write(&dir, &[1; 20], &marker()).is_ok());
    assert_eq!(read(&dir, &[1; 20]), Ok(Some(marker())));
    assert_eq!(read(&dir, &[2; 20]), Ok(None));
    clear(&dir, &[1; 20]);
    assert_eq!(read(&dir, &[1; 20]), Ok(None));
    assert!(advice("0xab", "0xA", 7).contains("moved past 7"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_damaged_marker_never_passes_for_none() {
    let dir = folder("cut");
    assert!(write(&dir, &[1; 20], &marker()).is_ok());
    let path = file(&dir, &[1; 20]);
    let whole = std::fs::read(&path).unwrap();
    // Every cut of the file, as a write stopped part way would leave it.
    for n in 0..whole.len() {
        std::fs::write(&path, &whole[..n]).unwrap();
        assert!(read(&dir, &[1; 20]).is_err(), "a marker cut at {n} bytes read as none");
    }
    // A marker from before `before` was kept still reads.
    std::fs::write(&path, r#"{"hash":"0xabababababababababababababababababababababababababababababababab","nonce":7,"tip":"5","max_fee":"9","what":"X"}"#).unwrap();
    assert_eq!(read(&dir, &[1; 20]).map(|m| m.map(|m| m.before.len())), Ok(Some(0)));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_new_marker_replaces_the_old_one_whole() {
    let dir = folder("new");
    assert!(write(&dir, &[1; 20], &marker()).is_ok());
    // A temporary file left by a run stopped mid write changes nothing.
    std::fs::write(file(&dir, &[1; 20]).with_extension("json.new"), b"{\"ha").unwrap();
    assert_eq!(read(&dir, &[1; 20]), Ok(Some(marker())));
    let next = Marker { nonce: 8, ..marker() };
    assert!(write(&dir, &[1; 20], &next).is_ok());
    assert_eq!(read(&dir, &[1; 20]), Ok(Some(next)));
    let _ = std::fs::remove_dir_all(&dir);
}
