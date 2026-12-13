// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The explorer timeline: one line an event, newest first, each marked by
//! what it does to privacy. Money going in and out of the pool is public;
//! a private transfer shows nothing but that it happened.

use super::style::{dim, json, paint, Rgb, AMBER, ASH, ICE, VENOM};
use super::text::pad;
use super::value::styled;

/// The tag and colour of an event, by the words that tell it.
fn kind(said: &str) -> (&'static str, Rgb) {
    if said.contains("deposit") {
        ("▼ IN ", VENOM)
    } else if said.contains("withdrawal") {
        ("▲ OUT", AMBER)
    } else if said.contains("private transfer") {
        ("◆ PRV", ICE)
    } else {
        ("· LOG", ASH)
    }
}

/// An address cut to its two ends: the explorer shows it in full by name.
fn short(word: &str) -> String {
    match (word.get(..6), word.get(word.len().saturating_sub(4)..)) {
        (Some(head), Some(end)) if word.starts_with("0x") && word.len() == 42 => format!("{head}…{end}"),
        _ => word.to_string(),
    }
}

/// One event of the timeline at `block`.
pub fn event(block: u128, said: &str) {
    if json() {
        return;
    }
    let (tag, shade) = kind(said);
    let said = said.trim_start_matches("pool: ");
    let words: Vec<String> = said.split(' ').map(short).collect();
    let block = pad(&dim(&block.to_string()), 9);
    super::card::line(&format!("{} {block} {}  {}", paint(shade, "▌"), paint(shade, tag), styled(&words.join(" "))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_are_told_by_their_words() {
        assert_eq!(kind("pool: a deposit queued, payment 1").0, "▼ IN ");
        assert_eq!(kind("pool: withdrawal 5, 0.006 ETH to 0x").0, "▲ OUT");
        assert_eq!(kind("pool: private transfer 3; who and how much stay hidden").0, "◆ PRV");
        assert_eq!(short("0x2d7d2f2aa84fCAA6A75D5775659A8905F7Ccfe95"), "0x2d7d…fe95");
    }
}
