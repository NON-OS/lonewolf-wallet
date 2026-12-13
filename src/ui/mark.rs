// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The mark on screen: the wolf drawn in ASCII, in greys only: the wolf in
//! light grey, the joint and its ember in white, the smoke in dark grey.
//! Without colour the characters stand alone and the picture still reads.

use super::style::{paint, Rgb};
use super::wolf_art::{KIND, WOLF};

const FUR: Rgb = Rgb(196, 196, 196);
const PAPER: Rgb = Rgb(255, 255, 255);
const EMBER: Rgb = Rgb(255, 255, 255);
const SMOKE: Rgb = Rgb(96, 96, 96);

fn ink(kind: char) -> Rgb {
    match kind {
        '2' => PAPER,
        '3' => EMBER,
        '4' => SMOKE,
        _ => FUR,
    }
}

/// One line of the wolf, runs of one ink painted together.
fn line(text: &str, kinds: &str) -> String {
    let mut out = String::new();
    let mut run = String::new();
    let mut held = '1';
    for (c, k) in text.chars().zip(kinds.chars().chain(std::iter::repeat('0'))) {
        let k = if c == ' ' { held } else { k };
        if k != held && !run.is_empty() {
            out.push_str(&paint(ink(held), &run));
            run.clear();
        }
        held = k;
        run.push(c);
    }
    out.push_str(&paint(ink(held), &run));
    out
}

pub fn width() -> usize {
    WOLF.iter().map(|l| l.chars().count()).max().unwrap_or(0)
}

pub fn rows() -> Vec<String> {
    WOLF.iter().zip(KIND).map(|(t, k)| line(t.trim_end(), k)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_character_of_the_wolf_has_its_kind() {
        assert_eq!(WOLF.len(), KIND.len());
        for (t, k) in WOLF.iter().zip(KIND) {
            assert_eq!(t.chars().count(), k.chars().count());
            assert!(k.chars().all(|c| ('0'..='4').contains(&c)));
        }
    }
}
