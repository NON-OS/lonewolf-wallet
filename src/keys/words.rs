// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Recovery words that only LØNEWOLF makes. They are ordinary BIP-39 words,
//! so the NØNOS wallet opens the same accounts, but they carry a tag: the
//! first 12 bits of HMAC-SHA512 under a fixed key are fixed. A restore takes
//! only tagged words, so a phrase from another wallet is refused; one in
//! 4,096 foreign phrases would pass the tag by chance.

use nonos_hd::hmac_sha512;
use shielded_pool_core::keys::Phrase;
use zeroize::Zeroizing;

const KEY: &[u8] = b"LONEWOLF recovery words v1";
const WORDS: usize = 24;
/// Expected tries are 4,096; this many without a tag means no randomness.
const TRIES: u32 = 1_000_000;

/// Whether `text` carries the tag of words this program made.
pub fn tagged(text: &str) -> bool {
    let normal: Vec<&str> = text.split_whitespace().collect();
    let joined = Zeroizing::new(normal.join(" "));
    let lower = Zeroizing::new(joined.to_ascii_lowercase());
    let mac = Zeroizing::new(hmac_sha512(KEY, lower.as_bytes()));
    mac.first() == Some(&0x4c) && mac.get(1).is_some_and(|b| b >> 4 == 0)
}

/// New words from fresh entropy, drawn until they carry the tag.
pub fn fresh() -> Result<Zeroizing<String>, String> {
    for _ in 0..TRIES {
        let phrase = Phrase::generate(WORDS).map_err(|_| String::from("No randomness for the words."))?;
        let text = phrase.text();
        if tagged(&text) {
            return Ok(text);
        }
    }
    Err(String::from("No tagged words were drawn; the randomness of this machine is broken."))
}

/// Words typed back for a restore: whole BIP-39 words of this program,
/// or their first four letters, numbering and commas aside.
pub fn restored(text: &str) -> Result<Zeroizing<String>, String> {
    let typed = super::words_read::normal(text)?;
    let phrase = Phrase::parse(&typed).map_err(|_| String::from(FAILED))?;
    let normal = phrase.text();
    if normal.split(' ').count() != WORDS || !tagged(&normal) {
        return Err(String::from(FAILED));
    }
    Ok(normal)
}

const FAILED: &str = "These words fail the LØNEWOLF check. If they came from LØNEWOLF, a word is wrong or two \
                      are swapped; check them against the paper. Words from other wallets are refused.";

/// The number of places a backup check asks for.
pub const ASKED: usize = 8;

/// The positions, counted from 1, that a backup check asks for: eight
/// distinct places, drawn evenly.
pub fn quiz() -> Result<[usize; ASKED], String> {
    let mut picked = [0usize; ASKED];
    let mut have = 0usize;
    while have < picked.len() {
        let mut b = [0u8; 1];
        getrandom::getrandom(&mut b).map_err(|e| e.to_string())?;
        // 256 is not a multiple of 24, so bytes from 240 up are drawn again: no place is likelier.
        let [byte] = b;
        if byte >= 240 {
            continue;
        }
        let at = usize::from(byte).checked_rem(WORDS).unwrap_or(0).saturating_add(1);
        if !picked.contains(&at) {
            if let Some(slot) = picked.get_mut(have) {
                *slot = at;
            }
            have = have.saturating_add(1);
        }
    }
    picked.sort_unstable();
    Ok(picked)
}

#[cfg(test)]
#[path = "words_test.rs"]
mod tests;
