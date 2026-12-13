// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;
use crate::keys::eth::checksummed;

/* A published test key, and the transactions Foundry (`cast mktx`, 1.10.1)
 * signs with it: the bytes here must be the same to the last one. */
const KEY: &str = "4c0883a69102937d6231471b5dbb6204fe5129617082792ae468d01a3f362318";
const POOL_CALL: &str = "02f87601078405f5e1008477359400832625a094266f9e0225530f2069c2bef4f217def6f54d154c87038d7ea4c6800084deadbeefc080a0475364f86b19359f072fa15be3d2d98e7e0ac7a7a80b277f37d85a13230707cba065cd617e5096bb38e8247e63caf34230d60a030087c6650d713b0f1425957425";
const PLAIN: &str = "02f862018001018252089400000000000000000000000000000000000000018080c080a0ce5a477784b2089b5d35936399dd0c60ec98eaaba44e6c47f6e2d61f293e2943a04356ddf5f7e2c9d423ea9f800b574d3d1e78475a77b35af75a0ef719c2b47fb5";

fn bytes_of(hex: &str) -> Vec<u8> {
    crate::keys::seal::unhex(hex).unwrap()
}

fn signer() -> Signer {
    Signer::from_secret(&bytes_of(KEY).try_into().unwrap()).unwrap()
}

#[test]
fn the_key_is_the_published_account() {
    assert_eq!(checksummed(&signer().address), "0x2c7536E3605D9C16a7a3D7b1898e529396a65c23");
}

#[test]
fn a_pool_call_signs_to_the_bytes_foundry_signs() {
    let to: [u8; 20] = bytes_of("266f9e0225530f2069c2bef4f217def6f54d154c").try_into().unwrap();
    let tx = Tx {
        chain_id: 1,
        nonce: 7,
        tip: 100_000_000,
        max_fee: 2_000_000_000,
        gas: 2_500_000,
        to,
        value: 1_000_000_000_000_000,
        data: vec![0xde, 0xad, 0xbe, 0xef],
    };
    assert_eq!(tx.signed(&signer()).unwrap(), bytes_of(POOL_CALL));
    assert_eq!(tx.most(), Some(5_000_000_000_000_000 + 1_000_000_000_000_000));
}

#[test]
fn a_plain_transfer_signs_to_the_bytes_foundry_signs() {
    let mut to = [0u8; 20];
    to[19] = 1;
    let tx = Tx { chain_id: 1, nonce: 0, tip: 1, max_fee: 1, gas: 21_000, to, value: 0, data: vec![] };
    assert_eq!(tx.signed(&signer()).unwrap(), bytes_of(PLAIN));
}
