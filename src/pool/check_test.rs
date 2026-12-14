// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const POOL: [u8; 20] = [0x26; 20];
const NOX: [u8; 20] = [0x0a; 20];
const OWN: [u8; 20] = [0x5e; 20];
const TO: [u8; 20] = [0xde; 20];

fn pad(b: &[u8]) -> Vec<u8> {
    let mut w = vec![0u8; 32usize.saturating_sub(b.len())];
    w.extend_from_slice(b);
    w
}

fn settle(asset: [u8; 20], amount_in: u64, out: u64, who: [u8; 20], payee: [u8; 20]) -> Vec<u8> {
    let mut record = vec![7u8; RECORD];
    record[200..216].fill(0);
    record[216..236].copy_from_slice(&asset);
    record[236..244].copy_from_slice(&amount_in.to_be_bytes());
    record[244..252].copy_from_slice(&out.to_be_bytes());
    record[252..272].copy_from_slice(&who);
    let mut data = selector("settle(bytes,bytes,address,uint256[])").to_vec();
    for w in [pad(&[0x80]), pad(&[0x07]), pad(&payee), pad(&[0x09]), pad(&(RECORD as u16).to_be_bytes())] {
        data.extend(w);
    }
    data.extend(record);
    data
}

#[test]
fn an_approval_of_exactly_the_amount_to_the_pool() {
    let mut data = selector("approve(address,uint256)").to_vec();
    data.extend(pad(&POOL));
    data.extend(pad(&5_000u128.to_be_bytes()));
    assert!(approve_ok(&data, &POOL, 5_000));
    assert!(!approve_ok(&data, &POOL, 5_001));
    assert!(!approve_ok(&data, &TO, 5_000));
}

#[test]
fn a_withdrawal_pays_the_amount_to_the_receiver_only() {
    let asked = Asked { asset: NOX, out: 400, receiver: TO, own: OWN };
    assert!(settle_ok(&settle(NOX, 0, 400, TO, OWN), &asked));
    assert!(!settle_ok(&settle(NOX, 0, 401, TO, OWN), &asked));
    assert!(!settle_ok(&settle(NOX, 0, 400, OWN, OWN), &asked));
    assert!(!settle_ok(&settle(NOX, 0, 400, TO, TO), &asked));
    assert!(!settle_ok(&settle(NOX, 1, 400, TO, OWN), &asked));
    assert!(!settle_ok(&settle([0; 20], 0, 400, TO, OWN), &asked));
}

#[test]
fn a_private_payment_pays_nothing_out() {
    let asked = Asked { asset: NOX, out: 0, receiver: [0; 20], own: OWN };
    assert!(settle_ok(&settle(NOX, 0, 0, [0; 20], OWN), &asked));
    assert!(!settle_ok(&settle(NOX, 0, 5, TO, OWN), &asked));
    assert!(!settle_ok(&[0u8; 10], &asked));
}

#[test]
fn a_settle_that_pays_a_relayer_or_a_tip_is_refused() {
    let asked = Asked { asset: NOX, out: 0, receiver: [0; 20], own: OWN };
    for at in [200, 207, 208, 215] {
        let mut data = settle(NOX, 0, 0, [0; 20], OWN);
        data[AT + at] = 1;
        assert!(!settle_ok(&data, &asked));
    }
}

#[test]
fn a_claim_names_exactly_its_receiver_and_asset() {
    let mut data = selector("claim(address,address)").to_vec();
    data.extend([0u8; 12]);
    data.extend([7u8; 20]);
    data.extend([0u8; 32]);
    assert!(claim_ok(&data, &[7; 20], &[0; 20]));
    assert!(!claim_ok(&data, &[8; 20], &[0; 20]));
    assert!(!claim_ok(&data, &[7; 20], &[1; 20]));
    data.push(0);
    assert!(!claim_ok(&data, &[7; 20], &[0; 20]));
}
