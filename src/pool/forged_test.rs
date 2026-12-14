// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A first node that forges pool logs the root, count and queue checks
//! cannot see, against an honest second node: every forgery is refused.

use shield_pool_wallet::Session;
use shielded_pool_core::field::{random_limbs, to_word, Word};
use shielded_pool_core::keys::{Keys, Phrase};
use shielded_pool_core::note::ETH;
use shielded_pool_core::payment::{pay, NOTES};
use shielded_pool_core::record::Record;
use shielded_pool_core::scan::{Event, Paid, Settled, View};
use shielded_pool_core::tree::Tree;

use super::forged_node::{node, pay_log, transfer_log, Pool};
use crate::net::Rpc;

fn rnd() -> Word {
    to_word(&random_limbs().unwrap())
}

fn victim() -> (String, Keys) {
    let words = crate::keys::words::fresh().unwrap();
    let keys = Keys::from_seed(&Phrase::parse(&words).unwrap().seed("").unwrap(), 0).unwrap();
    (words.to_string(), keys)
}

fn record(n: u32, tree: &mut Tree, q: [Word; 4], nf: [Word; 2]) -> Record {
    let cm = [rnd(), rnd(), rnd()];
    let root = tree.insert(&[q[0], q[1], q[2], q[3], cm[0], cm[1], cm[2], [0; 32]], false).unwrap();
    Record {
        insert_index: n,
        root_index: n,
        new_root: root,
        nf,
        cm,
        relay: 0,
        tip: 0,
        asset: ETH,
        amount_in: 0,
        amount_out: 0,
        counterparty: [0; 20],
        notes: vec![0; NOTES],
    }
}

fn read(first: &str, second: &str, words: &str) -> Result<Session, String> {
    crate::cmd::open::session(&mut Rpc::local_pair(first, second), words)
}

fn refused_as_forged(r: Result<Session, String>) -> bool {
    r.is_err_and(|e| e.starts_with("Two nodes give different logs of the pool"))
}

#[test]
fn a_spend_hidden_by_a_rewritten_nullifier_is_refused() {
    let (words, keys) = victim();
    let p = pay(&keys.address().unwrap(), &ETH, 5_000_000_000).unwrap();
    let paid = Paid { index: 0, cm: p.cm, asset: ETH, payment: p.payment.clone() };
    let mut tree = Tree::default();
    let mut roots = vec![tree.root()];
    let r0 = record(0, &mut tree, [p.cm, [0; 32], [0; 32], [0; 32]], [rnd(), rnd()]);
    roots.push(tree.root());
    let s0 = Settled { record: r0.encode().unwrap(), idx: vec![0] };
    let v = View::recover(&keys, [Event::Paid(paid.clone()), Event::Settled(s0.clone())]).unwrap();
    let nf = v.unspent().next().unwrap().nullifier;
    let r1 = record(1, &mut tree, [[0; 32]; 4], [nf, rnd()]);
    roots.push(tree.root());
    let mut fake = r1.clone();
    fake.nf[0] = rnd();
    let pool = Pool { count: 2, tail: 1, roots, queued: vec![] };
    let settled = |r: &Record| transfer_log(&Settled { record: r.encode().unwrap(), idx: vec![] });
    let honest = || node(pool.clone(), vec![pay_log(&paid)], vec![transfer_log(&s0), settled(&r1)]);
    let s = read(&honest(), &honest(), &words).unwrap();
    assert!(s.held().iter().all(|h| h.spendable == 0), "the honest read shows the note spent");
    let forged = node(pool.clone(), vec![pay_log(&paid)], vec![transfer_log(&s0), settled(&fake)]);
    assert!(refused_as_forged(read(&forged, &honest(), &words)));
}

fn payments(to: &Keys, n: u64) -> Vec<Paid> {
    let mut out = Vec::new();
    for index in 0..n {
        let p = pay(&to.address().unwrap(), &ETH, 1).unwrap();
        out.push(Paid { index, cm: p.cm, asset: ETH, payment: p.payment });
    }
    out
}

#[test]
fn a_made_up_payment_past_the_oldest_64_is_refused() {
    let (words, keys) = victim();
    let other = Keys::from_seed(&Phrase::generate(24).unwrap().seed("").unwrap(), 0).unwrap();
    let real = payments(&other, 70);
    let big = pay(&keys.address().unwrap(), &ETH, 1_000_000_000_000_000).unwrap();
    let mut fake = real.clone();
    fake[69] = Paid { index: 69, cm: big.cm, asset: ETH, payment: big.payment };
    let pool =
        Pool { count: 0, tail: 70, roots: vec![Tree::default().root()], queued: real.iter().map(|p| p.cm).collect() };
    let honest = node(pool.clone(), real.iter().map(pay_log).collect(), vec![]);
    let s = read(&honest, &node(pool.clone(), real.iter().map(pay_log).collect(), vec![]), &words).unwrap();
    assert!(s.held().iter().all(|h| h.pending == 0), "the honest read shows nothing for this wallet");
    let forged = node(pool, fake.iter().map(pay_log).collect(), vec![]);
    assert!(refused_as_forged(read(&forged, &honest, &words)));
}

#[test]
fn a_tail_the_second_node_does_not_count_is_refused() {
    let (words, _) = victim();
    let other = Keys::from_seed(&Phrase::generate(24).unwrap().seed("").unwrap(), 0).unwrap();
    let real = payments(&other, 3);
    let queued: Vec<Word> = real.iter().map(|p| p.cm).collect();
    let pool = Pool { count: 0, tail: 3, roots: vec![Tree::default().root()], queued };
    let logs = || real.iter().map(pay_log).collect::<Vec<_>>();
    let first = node(pool.clone(), logs(), vec![]);
    let second = node(Pool { tail: 4, ..pool }, logs(), vec![]);
    let r = read(&first, &second, &words);
    assert!(r.is_err_and(|e| e.starts_with("Two nodes count a different number of payments")));
}
