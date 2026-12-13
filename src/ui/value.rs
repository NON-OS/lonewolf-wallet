// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The colour of a value by what it is: figures bright, the units after
//! them quiet, addresses and hashes in ice, words in the text colour.

use super::style::{ash, ice, moon, text};

fn figure(word: &str) -> bool {
    let core = word.trim_end_matches([',', ';']);
    !core.is_empty() && core.chars().all(|c| c.is_ascii_digit() || c == '.') && core.chars().any(|c| c.is_ascii_digit())
}

fn unit(word: &str) -> bool {
    matches!(word.trim_end_matches([',', ';']), "ETH" | "NOX" | "USDC" | "gwei" | "gas" | "bytes" | "notes" | "MiB")
}

/// `value` coloured word by word, unless it carries colour already.
pub fn styled(value: &str) -> String {
    if value.contains('\x1b') {
        return value.to_string();
    }
    let words: Vec<String> = value
        .split(' ')
        .map(|w| {
            if w.starts_with("0x") || w.starts_with("nox1") {
                ice(w)
            } else if figure(w) {
                moon(w)
            } else if unit(w) {
                ash(w)
            } else {
                text(w)
            }
        })
        .collect();
    words.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn figures_and_units_are_told_apart() {
        assert!(figure("10.000000") && figure("26621256,") && !figure(".") && !figure("v0.1"));
        assert!(unit("ETH") && unit("gas,") && !unit("pool"));
    }
}
