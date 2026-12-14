// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What a command prints: sections of facts (drawn by card.rs), the heavy
//! frame around what is about to be signed, and callouts: a status word on
//! a coloured edge, the text wrapped under itself. Widths are counted as
//! the terminal shows them, so every frame closes whatever colour its text
//! carries.

use super::card;
use super::frame::{reverse, wide};
pub use super::review::{kept, review};
use super::style::{ash, bold, json, moon, paint, Rgb, AMBER, BLOOD, ICE, VENOM};
use super::text::{pad, whole, wrap};
use super::value::styled;

const NAME: usize = 14;

pub fn heading(title: &str) {
    card::open(title);
}

pub fn row(name: &str, value: &str) {
    card::fact(name, value);
}

/// One check of a list: its status word, its name, and what it found,
/// wrapped under itself line by line.
pub fn check(name: &str, ok: bool, said: &str) {
    let code = if ok { bold(VENOM, "PASS  ") } else { format!("{} ", reverse("FAIL ")) };
    let lead = 6usize.saturating_add(NAME);
    let room = wide().saturating_sub(4).saturating_sub(lead).max(20);
    let mut first = true;
    for part in said.lines().flat_map(|l| wrap(l.trim_start(), room)) {
        if first {
            card::line(&format!("{code}{}{}", pad(&ash(&name.to_uppercase()), NAME), styled(&part)));
            first = false;
        } else {
            card::line(&format!("{}{}", " ".repeat(lead), ash(&part)));
        }
    }
    super::motion::beat(70);
}

/// A callout: the status word on an edge of its colour, the first line
/// bright, the rest quieter, all wrapped to the grid.
fn callout(word: &str, ink: Rgb, said: &str) -> String {
    let loud = matches!(word, "FAIL" | "WARN");
    let room = wide().saturating_sub(12).max(24);
    let edge = paint(ink, "▌");
    let mut out = String::new();
    for (i, line) in said.lines().flat_map(|l| wrap(&whole(l.trim_start()), room)).enumerate() {
        let word = if loud { reverse(&format!(" {word} ")) } else { bold(ink, word) };
        let (head, text) = if i == 0 { (pad(&word, 8), moon(&line)) } else { (pad("", 8), ash(&line)) };
        out.push_str(&format!("\n  {edge} {head}  {text}"));
    }
    out
}

pub fn done(said: &str) {
    card::flush();
    if !json() {
        println!("{}", callout("DONE", VENOM, said));
    }
}

/// A warning, on stderr, also with `--json`: it is said before anything is signed.
pub fn warn(said: &str) {
    card::flush();
    eprintln!("{}", callout("WARN", AMBER, said));
}

/// A privacy tip under a finished command, from the guide.
pub fn tip(said: &str) {
    card::flush();
    if !json() {
        println!("{}", callout("OPSEC", ICE, said));
    }
}

/// Why a command stopped. Always printed, also with `--json`, on stderr.
pub fn failure(said: &str) {
    card::flush();
    eprintln!("{}", callout("FAIL", BLOOD, said));
}
