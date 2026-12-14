// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Recovery words as people type them back from paper: numbered ("1."
//! "2)" "3:"), with commas, in any case, or by their first four letters,
//! which no two BIP-39 words share. Every copy of a word is held in a
//! buffer that wipes itself.

use nonos_hd::bip39::word_index;
use nonos_hd::ENGLISH_WORDLIST;
use zeroize::Zeroizing;

/// The longest BIP-39 word, in letters.
const LONGEST: usize = 8;

/// The one word `typed` names: itself, or the only word it is the first
/// four letters or more of.
fn expand(typed: &str) -> Option<&'static str> {
    if let Some(i) = word_index(typed.as_bytes()) {
        return ENGLISH_WORDLIST.get(usize::from(i)).copied();
    }
    if typed.len() < 4 {
        return None;
    }
    let mut found = ENGLISH_WORDLIST.iter().filter(|w| w.starts_with(typed));
    match (found.next(), found.next()) {
        (Some(one), None) => Some(*one),
        _ => None,
    }
}

/// The words of `text`, whole and in lower case, one space apart; the
/// first that is not a BIP-39 word is named with its place.
pub fn normal(text: &str) -> Result<Zeroizing<String>, String> {
    let mut out = Zeroizing::new(String::with_capacity(24 * (LONGEST + 1)));
    let mut word = Zeroizing::new(String::with_capacity(text.len()));
    let mut n = 0usize;
    for raw in text.split(|c: char| c.is_whitespace() || c == ',') {
        let token = raw.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start_matches(['.', ')', ':']);
        if token.is_empty() {
            continue;
        }
        n = n.saturating_add(1);
        word.clear();
        word.push_str(token);
        word.make_ascii_lowercase();
        let Some(whole) = expand(&word) else {
            return Err(format!(
                "Word {n}, \"{}\", is not a BIP-39 recovery word. Check it against the paper; \
                 the first four letters of a word are enough.",
                crate::ui::text::clean(token)
            ));
        };
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(whole);
    }
    if n != 24 {
        return Err(format!("These are {n} words; the words of LØNEWOLF are 24."));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::normal;

    #[test]
    fn numbering_commas_and_prefixes_are_read() {
        let typed = format!("1. aban, 2) ABANDON 3:abandon {} art", "abandon ".repeat(20));
        let words = normal(&typed).map(|w| w.to_string());
        assert_eq!(words, Ok(format!("{}art", "abandon ".repeat(23))));
        let wrong = normal(&format!("{} abandonn art", "abandon ".repeat(22)));
        assert!(wrong.is_err_and(|why| why.starts_with("Word 23, \"abandonn\"")));
        assert!(normal("abandon").is_err_and(|why| why.contains("1 words")));
        assert!(normal(&format!("{}ab", "abandon ".repeat(23))).is_err());
    }
}
