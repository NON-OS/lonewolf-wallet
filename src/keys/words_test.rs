// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn fresh_words_are_24_tagged_and_restore() {
    let words = fresh().unwrap_or_default();
    assert_eq!(words.split(' ').count(), 24);
    assert!(tagged(&words));
    let upper = words.to_uppercase().replace(' ', "  ");
    assert_eq!(restored(&upper).map(|w| w.to_string()), Ok(words.to_string()));
}

#[test]
fn a_phrase_of_another_wallet_is_refused() {
    let foreign = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                   abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                   abandon abandon abandon art";
    assert!(!tagged(foreign));
    assert!(restored(foreign).is_err_and(|why| why.contains("fail the LØNEWOLF check")));
    assert!(restored("not words at all").is_err());
}

#[test]
fn a_quiz_asks_eight_distinct_positions_in_range() {
    let q = quiz().unwrap_or_default();
    assert_eq!(q.len(), 8);
    assert!(q.windows(2).all(|w| w.first() < w.get(1)));
    assert!(q.iter().all(|p| (1..=24).contains(p)));
}
