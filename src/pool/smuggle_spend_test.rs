// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A first node that hides the nullifier of a spend inside a log, against an
//! honest second node: the spend is still read, the note stays spent.

use shielded_pool_core::note::ETH;
use shielded_pool_core::payment::{pay, NOTES};
use shielded_pool_core::record::Record;
use shielded_pool_core::scan::{Event, Paid, Settled, View};
use shielded_pool_core::tree::Tree;

use super::forged_node::{node, pay_log, transfer_log, Pool};
use super::smuggle_test::{read, rnd, smuggle, sum, victim};
use shielded_pool_core::field::Word;

#[test]
fn a_spend_hidden_inside_a_log_still_spends() {
    let (words, keys) = victim();
    let p = pay(&keys.address().unwrap(), &ETH, 5_000_000_000).unwrap();
    let paid = Paid { index: 0, cm: p.cm, asset: ETH, payment: p.payment };
    let mut tree = Tree::default();
    let mut roots = vec![tree.root()];
    let mut record = |n: u32, q: Word, nf: [Word; 2]| {
        let cm = [rnd(), rnd(), rnd()];
        let root = tree.insert(&[q, [0; 32], [0; 32], [0; 32], cm[0], cm[1], cm[2], [0; 32]], false).unwrap();
        roots.push(root);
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
    };
    let s0 = Settled { record: record(0, p.cm, [rnd(), rnd()]).encode().unwrap(), idx: vec![0] };
    let nf = View::recover(&keys, [Event::Paid(paid.clone()), Event::Settled(s0.clone())]).unwrap();
    let nf = nf.unspent().next().unwrap().nullifier;
    let r1 = record(1, [0; 32], [nf, rnd()]);
    let mut fake = r1.clone();
    fake.nf[0] = rnd();
    let log = |r: &Record| transfer_log(&Settled { record: r.encode().unwrap(), idx: vec![] });
    let lying = smuggle(&log(&r1), "data", log(&fake)["data"].clone());
    let pool = Pool { count: 2, tail: 1, roots, queued: vec![] };
    let honest = node(pool.clone(), vec![pay_log(&paid)], vec![transfer_log(&s0), log(&r1)]);
    let s = read(&node(pool, vec![pay_log(&paid)], vec![transfer_log(&s0), lying]), &honest, &words);
    assert_eq!(sum(&s.unwrap(), |h| h.spendable), 0, "a spent note was shown spendable");
}
