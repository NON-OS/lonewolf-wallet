// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A first node that hides a field inside a log or the id of a reply, against
//! an honest second node: the core reads only what the check read.

use serde_json::{json, Value};
use shield_pool_wallet::Session;
use shielded_pool_core::field::{random_limbs, to_word, Word};
use shielded_pool_core::keys::{Keys, Phrase};
use shielded_pool_core::note::ETH;
use shielded_pool_core::payment::pay;
use shielded_pool_core::scan::Paid;
use shielded_pool_core::tree::Tree;

use super::forged_node::{node, pay_log, reply, Pool};
use super::FROM_BLOCK;
use crate::net::{fake_node::serve, Rpc};

pub(super) fn victim() -> (String, Keys) {
    let words = crate::keys::words::fresh().unwrap().to_string();
    let keys = Keys::from_seed(&Phrase::parse(&words).unwrap().seed("").unwrap(), 0).unwrap();
    (words, keys)
}

pub(super) fn read(first: &str, second: &str, words: &str) -> Result<Session, String> {
    crate::cmd::open::session(&mut Rpc::local_pair(first, second), words)
}

pub(super) fn sum(s: &Session, f: fn(&shield_pool_wallet::Held) -> u128) -> u128 {
    s.held().iter().map(f).sum()
}

pub(super) fn rnd() -> Word {
    to_word(&random_limbs().unwrap())
}

/// `honest` with the field `key` of `forged` hidden in an object whose key sorts first.
pub(super) fn smuggle(honest: &Value, key: &str, forged: Value) -> Value {
    let mut v = honest.clone();
    v.as_object_mut().unwrap().insert("a".into(), json!({ key: forged }));
    v
}

#[test]
fn a_payment_hidden_inside_a_log_is_not_shown() {
    let (words, keys) = victim();
    let other = Keys::from_seed(&Phrase::generate(24).unwrap().seed("").unwrap(), 0).unwrap();
    let real: Vec<Paid> = (0..70u64)
        .map(|index| {
            let p = pay(&other.address().unwrap(), &ETH, 1).unwrap();
            Paid { index, cm: p.cm, asset: ETH, payment: p.payment }
        })
        .collect();
    let big = pay(&keys.address().unwrap(), &ETH, 1_000_000_000_000_000).unwrap();
    let fake = pay_log(&Paid { index: 69, cm: big.cm, asset: ETH, payment: big.payment });
    let pool =
        Pool { count: 0, tail: 70, roots: vec![Tree::default().root()], queued: real.iter().map(|p| p.cm).collect() };
    let mut lying: Vec<Value> = real.iter().map(pay_log).collect();
    lying[69] = smuggle(&lying[69], "data", fake["data"].clone());
    let s = read(&node(pool.clone(), lying, vec![]), &node(pool, real.iter().map(pay_log).collect(), vec![]), &words);
    assert_eq!(sum(&s.unwrap(), |h| h.pending), 0, "a payment made up inside a log was shown");
}

#[test]
fn a_payment_hidden_by_a_removed_flag_and_an_id_is_refused() {
    let (words, keys) = victim();
    let other = Keys::from_seed(&Phrase::generate(24).unwrap().seed("").unwrap(), 0).unwrap();
    let real: Vec<Paid> = (0..4u64)
        .map(|index| {
            let (to, v) = if index == 3 { (keys.address(), 7_000_000_000) } else { (other.address(), 1) };
            let p = pay(&to.unwrap(), &ETH, v).unwrap();
            Paid { index, cm: p.cm, asset: ETH, payment: p.payment }
        })
        .collect();
    let pool =
        Pool { count: 0, tail: 4, roots: vec![Tree::default().root()], queued: real.iter().map(|p| p.cm).collect() };
    let logs: Vec<Value> = real.iter().map(pay_log).collect();
    let tail = format!("0x{}", crate::keys::seal::hex(&crate::cmd::read::selector("tail()")));
    let (p2, l2) = (pool.clone(), logs.clone());
    let forged = serve(move |ask| {
        let mut r = reply(&p2, (&l2, &[]), FROM_BLOCK.wrapping_add(10), ask);
        for l in r["result"].as_array_mut().into_iter().flatten() {
            if l["topics"][1].as_str().is_some_and(|t| t.ends_with("03")) {
                *l = smuggle(l, "removed", json!(true));
            }
        }
        if ask["method"] == "eth_call" && ask["params"][0]["data"].as_str() == Some(tail.as_str()) {
            r["id"] = json!({"result": format!("0x{:064x}", 3)});
        }
        Some(r)
    })
    .0;
    match read(&forged, &node(pool, logs, vec![]), &words) {
        Ok(s) => assert_eq!(sum(&s, |h| h.pending), 7_000_000_000, "a payment to the wallet was hidden"),
        Err(why) => assert!(why.contains("shape no node gives"), "{why}"),
    }
}
