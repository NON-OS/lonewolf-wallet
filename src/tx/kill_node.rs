// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later
#![cfg(unix)]

//! A node on this machine for the tests that stop a send part way: it
//! answers what a send asks, keeps every signed transaction it is given
//! with the marker on disk at that moment, and holds one request of the
//! step a test stops at without an answer, so the stop lands exactly there.

use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};

use super::kill_chain::{answer, Hold, State};
use crate::net::fake_node::{ok, serve};

pub struct Node {
    pub url: String,
    pub state: Arc<Mutex<State>>,
    pub held: Receiver<()>,
}

/// A node where the account `from` has sent `count` transactions, its
/// markers in `dir`.
pub fn start(hold: Hold, count: u64, dir: PathBuf, from: [u8; 20]) -> Node {
    let state =
        Arc::new(Mutex::new(State { hold, mine: false, count, sent: Vec::new(), mined: Vec::new(), dir, from }));
    let shared = Arc::clone(&state);
    let (url, held) = serve(move |ask| answer(&mut shared.lock().unwrap(), ask).map(|r| ok(ask, r)));
    Node { url, state, held }
}
