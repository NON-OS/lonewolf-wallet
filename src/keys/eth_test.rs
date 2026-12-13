// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

/* The BIP-39 test phrase and the account every wallet derives from it. */
const WORDS: &str = "test test test test test test test test test test test junk";

#[test]
fn the_test_phrase_opens_the_account_every_wallet_derives() {
    let signer = Signer::from_words(WORDS).map(|s| checksummed(&s.address));
    assert_eq!(signer.as_deref(), Ok("0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266"));
    let settle = Signer::settle(WORDS).map(|s| checksummed(&s.address));
    assert_eq!(settle.as_deref(), Ok("0x70997970C51812dc3A010C7d01b50e0d17dc79C8"));
}

#[test]
fn eip55_matches_its_published_vector() {
    let mut a = [0u8; 20];
    for (i, b) in a.iter_mut().enumerate() {
        *b = u8::from_str_radix(&"5aaeb6053f3e94c9b9a09f33669435e7ef1beaed"[2 * i..2 * i + 2], 16).unwrap_or(0);
    }
    assert_eq!(checksummed(&a), "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed");
}
