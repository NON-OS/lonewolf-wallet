// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later
#![cfg(unix)]

//! A send stopped at each step, by SIGINT (Ctrl-C) and by SIGKILL, in a
//! process of its own against a node on this machine; then the next runs.
//! Whatever the step, the transaction the node took is the one the marker
//! names, the next run signs nothing new while it waits, and a replacement
//! takes the same nonce, so at most one of them can land.

use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use rustix::process::{kill_process, Pid, Signal};
use serde_json::Value;

use super::fees::{Speed, GWEI};
use super::gas::Gas;
use super::kill_chain::Hold;
use super::kill_node::start;
use super::pending;
use super::send::{send, Call, How};
use crate::keys::eth::Signer;
use crate::net::{Route, Rpc};

/// The nonce of the next transaction of the account, at the node.
const NONCE: u64 = 5;

fn signer() -> Signer {
    Signer::from_secret(&[7; 32]).unwrap()
}

fn run(url: &str, dir: &Path, replace: bool) -> Result<Value, String> {
    let rpc = Rpc::new(&Route::Local, Some(url))?;
    let call = Call {
        to: [0x22; 20],
        value: 1_000,
        data: Vec::new(),
        what: "A TEST SEND".into(),
        rows: Vec::new(),
        tail: None,
    };
    let gas = Gas { speed: Speed::Normal, cap: GWEI.saturating_mul(100), wait_for: None };
    send(&rpc, &signer(), call, &How { gas, yes: true, replace, dir: dir.to_path_buf() })
}

#[test]
#[ignore = "the send the tests below stop, in a process of its own"]
fn stopped_send() {
    let (Ok(url), Ok(dir)) = (std::env::var("LW_STOP_URL"), std::env::var("LW_STOP_DIR")) else { return };
    let _ = run(&url, Path::new(&dir), false);
}

fn stop_at(hold: Hold, signal: Signal) {
    let dir: PathBuf =
        std::env::temp_dir().join(format!("lw-stop-{hold:?}-{}-{}", signal.as_raw(), std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let from = signer().address;
    let node = start(hold, NONCE, dir.clone(), from);
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["tx::kill_test::stopped_send", "--exact", "--ignored", "--nocapture"])
        .env("LW_STOP_URL", &node.url)
        .env("LW_STOP_DIR", &dir)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    node.held.recv_timeout(Duration::from_secs(120)).expect("the send reached the step");
    kill_process(Pid::from_child(&child), signal).unwrap();
    assert_eq!(child.wait().unwrap().signal(), Some(signal.as_raw()), "{hold:?}");

    // What the stopped run left: the marker names every transaction taken.
    let marker = pending::read(&dir, &from).unwrap();
    let taken: Vec<(u64, String)> = node.state.lock().unwrap().sent.iter().map(|t| (t.nonce, t.hash.clone())).collect();
    match hold {
        Hold::Balance => assert!(marker.is_none() && taken.is_empty(), "{hold:?}"),
        Hold::SendLost => assert!(marker.as_ref().is_some_and(|m| m.nonce == NONCE) && taken.is_empty()),
        _ => assert_eq!(marker.as_ref().map(|m| (m.nonce, m.hash.clone())), taken.first().cloned(), "{hold:?}"),
    }
    node.state.lock().unwrap().mine = true;

    // The next run, with nothing asked to be replaced.
    let next = run(&node.url, &dir, false);
    let s = node.state.lock().unwrap();
    if hold == Hold::Balance {
        assert!(next.is_ok() && s.sent.len() == 1 && s.sent[0].nonce == NONCE, "{hold:?}: {next:?}");
    } else {
        assert!(next.is_err_and(|e| e.contains("not mined yet")) && s.sent.len() == taken.len(), "{hold:?}");
    }
    drop(s);
    if hold != Hold::Balance {
        // A replacement: the same nonce, and the marker kept what it replaces.
        assert!(run(&node.url, &dir, true).is_ok(), "{hold:?}");
        let s = node.state.lock().unwrap();
        let last = s.sent.last().unwrap();
        assert!(s.sent.iter().all(|t| t.nonce == NONCE), "{hold:?}: a second nonce was signed");
        let kept = last.marker.as_ref().unwrap();
        assert_eq!(kept.hash, last.hash);
        assert_eq!(kept.before, marker.iter().map(|m| m.hash.clone()).collect::<Vec<_>>(), "{hold:?}");
    }
    // Every transaction the node took was marked on disk before it came.
    let s = node.state.lock().unwrap();
    assert!(s.sent.iter().all(|t| t.marker.as_ref().is_some_and(|m| m.hash == t.hash)), "{hold:?}");
    assert_eq!(pending::read(&dir, &from), Ok(None), "{hold:?}: the receipt clears the marker");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_send_stopped_by_ctrl_c_at_each_step_is_never_lost_or_sent_twice() {
    for hold in [Hold::Balance, Hold::SendLost, Hold::SendTaken, Hold::Receipt] {
        stop_at(hold, Signal::INT);
    }
}

#[test]
fn a_send_killed_at_each_step_is_never_lost_or_sent_twice() {
    for hold in [Hold::Balance, Hold::SendLost, Hold::SendTaken, Hold::Receipt] {
        stop_at(hold, Signal::KILL);
    }
}
