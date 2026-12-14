// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The nullifier `lonewolf notes` prints is the key the pool marks spent:
//! the pool reads nullifier 0 of a record at bytes 40 to 72, as it is
//! (`contracts/src/record.vy`, OFFSET and SIZE), and `spent(bytes32)` is
//! keyed by those 32 bytes.

use shielded_pool_core::note::ETH;
use shielded_pool_core::payment::{pay, NOTES};
use shielded_pool_core::record::Record;
use shielded_pool_core::scan::{Event, Paid, Settled, View};
use shielded_pool_core::tree::Tree;

use super::smuggle_test::{rnd, victim};
use crate::keys::seal::hex;

#[test]
fn the_nullifier_shown_is_the_key_the_pool_marks_spent() {
    let (_, keys) = victim();
    let p = pay(&keys.address().unwrap(), &ETH, 5_000_000_000).unwrap();
    let paid = Paid { index: 0, cm: p.cm, asset: ETH, payment: p.payment };
    let mut tree = Tree::default();
    let cm = [rnd(), rnd(), rnd()];
    let root = tree.insert(&[p.cm, [0; 32], [0; 32], [0; 32], cm[0], cm[1], cm[2], [0; 32]], false).unwrap();
    let record = |nf| Record {
        insert_index: 0,
        root_index: 0,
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
    };
    let s0 = Settled { record: record([rnd(), rnd()]).encode().unwrap(), idx: vec![0] };
    let view = View::recover(&keys, [Event::Paid(paid), Event::Settled(s0)]).unwrap();
    let nf = view.unspent().next().unwrap().nullifier;
    let spend = record([nf, rnd()]).encode().unwrap();
    assert_eq!(spend[40..72], nf, "the pool reads nullifier 0 at bytes 40 to 72");
    let shown = format!("0x{}", hex(&nf));
    assert_eq!(shown, format!("0x{}", hex(&spend[40..72])));
    assert_eq!(shown.len(), 66, "one bytes32, as spent(bytes32) takes it");
}
