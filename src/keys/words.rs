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

/// Words typed back for a restore: whole BIP-39 words of this program.
pub fn restored(text: &str) -> Result<Zeroizing<String>, String> {
    let phrase = Phrase::parse(text).map_err(|_| String::from("These are not 24 valid recovery words."))?;
    let normal = phrase.text();
    if normal.split(' ').count() != WORDS || !tagged(&normal) {
        return Err(String::from(
            "These words were not made by LØNEWOLF. Imports are refused: make a new wallet with init.",
        ));
    }
    Ok(normal)
}

/// The positions, counted from 1, that a backup check asks for.
pub fn quiz() -> Result<[usize; 4], String> {
    let mut picked = [0usize; 4];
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
