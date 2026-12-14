// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn the_queue_asked_is_the_oldest_of_everyone() {
    let all: Vec<u64> = (10..200).collect();
    assert_eq!(super::asked(&all), &all[..64]);
    assert_eq!(super::asked(&all[..3]), &[10, 11, 12]);
}

/// What `aggregate` returns for `words`, one word an answer, at block 1.
fn reply(words: &[Vec<u8>]) -> Value {
    let n = words.len() as u64;
    let mut out = [count_word(1), count_word(64), count_word(n)].concat();
    for i in 0..n {
        out.extend(count_word(n.wrapping_mul(32).wrapping_add(i.wrapping_mul(64))));
    }
    for w in words {
        out.extend(count_word(32));
        out.extend(w);
    }
    Value::from(format!("0x{}", hex(&out)))
}

#[test]
fn every_word_is_held_and_the_first_that_differs_names_why() {
    let (root, leaf) = (vec![9u8; 32], vec![4u8; 32]);
    let want = [(root.clone(), HIDDEN), (count_word(6), MOVED), (leaf.clone(), HIDDEN)];
    assert_eq!(check(&reply(&[root.clone(), count_word(6), leaf.clone()]), &want), Ok(()));
    assert_eq!(check(&reply(&[vec![8; 32], count_word(6), leaf.clone()]), &want), Err(HIDDEN.into()));
    assert_eq!(check(&reply(&[root.clone(), count_word(7), leaf.clone()]), &want), Err(MOVED.into()));
    assert_eq!(check(&reply(&[root.clone(), count_word(6), vec![0; 32]]), &want), Err(HIDDEN.into()));
    // Fewer answers than asked, or no answer at all, is no match.
    assert_eq!(check(&reply(&[root, count_word(6)]), &want), Err(HIDDEN.into()));
    assert_eq!(check(&Value::from("0x"), &want), Err(HIDDEN.into()));
    assert_eq!(check(&Value::Null, &want), Err(HIDDEN.into()));
}
