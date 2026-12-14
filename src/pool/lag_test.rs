// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A second node five blocks behind the first, with a payment in the head
//! block: the read waits for it and passes once it holds the block, and is
//! refused while it never does. A node whose server refuses a block it does
//! not hold yet is asked again.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use serde_json::{json, Value};
use shielded_pool_core::keys::{Keys, Phrase};
use shielded_pool_core::note::ETH;
use shielded_pool_core::payment::pay;
use shielded_pool_core::scan::Paid;
use shielded_pool_core::tree::Tree;

use super::forged_node::{node, pay_log_in, reply, Pool};
use super::FROM_BLOCK;
use crate::net::fake_node::serve;
use crate::net::reply::quantity;
use crate::net::Rpc;

/// Three payments, the last in the head block.
fn chain() -> (String, Pool, Vec<Value>, u64) {
    let words = crate::keys::words::fresh().unwrap().to_string();
    let other = Keys::from_seed(&Phrase::generate(24).unwrap().seed("").unwrap(), 0).unwrap();
    let head = FROM_BLOCK.wrapping_add(10);
    let mut logs = Vec::new();
    let mut queued = Vec::new();
    for index in 0..3u64 {
        let p = pay(&other.address().unwrap(), &ETH, 1).unwrap();
        let block = if index == 2 { head } else { FROM_BLOCK.wrapping_add(1) };
        logs.push(pay_log_in(block, &Paid { index, cm: p.cm, asset: ETH, payment: p.payment }));
        queued.push(p.cm);
    }
    (words, Pool { count: 0, tail: 3, roots: vec![Tree::default().root()], queued }, logs, head)
}

/// A node five blocks behind `head` until it has been asked its head block
/// `catch_up` times.
fn behind(pool: Pool, logs: Vec<Value>, head: u64, catch_up: usize) -> String {
    let asked = Arc::new(AtomicUsize::new(0));
    serve(move |ask| {
        if ask["method"] == "eth_blockNumber" {
            asked.fetch_add(1, Ordering::Relaxed);
        }
        let at = if asked.load(Ordering::Relaxed) >= catch_up { head } else { head.wrapping_sub(5) };
        let held: Vec<Value> =
            logs.iter().filter(|l| quantity(&l["blockNumber"]).is_some_and(|b| b <= u128::from(at))).cloned().collect();
        let seen = Pool { tail: if at == head { pool.tail } else { 2 }, ..pool.clone() };
        Some(reply(&seen, (&held, &[]), at, ask))
    })
    .0
}

#[test]
fn a_second_node_one_block_behind_is_waited_for() {
    let (words, pool, logs, head) = chain();
    let first = node(pool.clone(), logs.clone(), vec![]);
    let second = behind(pool, logs, head, 2);
    let read = crate::cmd::open::session(&mut Rpc::local_pair(&first, &second), &words);
    assert!(read.is_ok(), "{:?}", read.err());
}

#[test]
fn a_second_node_that_stays_behind_is_refused() {
    let (words, pool, logs, head) = chain();
    let first = node(pool.clone(), logs.clone(), vec![]);
    let second = behind(pool, logs, head, usize::MAX);
    let read = crate::cmd::open::session(&mut Rpc::local_pair(&first, &second), &words);
    assert!(read.is_err_and(|e| e.starts_with("The second node did not reach the blocks")));
}

/// A node whose first read of the logs says "header not found".
fn refuses_once(pool: Pool, logs: Vec<Value>, head: u64) -> String {
    let mut refused = false;
    serve(move |ask| {
        if ask["method"] == "eth_getLogs" && !refused {
            refused = true;
            return Some(
                json!({"jsonrpc": "2.0", "id": ask["id"], "error": {"code": -32000, "message": "header not found"}}),
            );
        }
        Some(reply(&pool, (&logs, &[]), head, ask))
    })
    .0
}

#[test]
fn a_node_that_refuses_a_block_once_is_asked_again() {
    for refusing_first in [true, false] {
        let (words, pool, logs, head) = chain();
        let (once, plain) = (refuses_once(pool.clone(), logs.clone(), head), node(pool, logs, vec![]));
        let (first, second) = if refusing_first { (once, plain) } else { (plain, once) };
        let read = crate::cmd::open::session(&mut Rpc::local_pair(&first, &second), &words);
        assert!(read.is_ok(), "{:?}", read.err());
    }
}
