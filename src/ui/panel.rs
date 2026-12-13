// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What a command prints: sections of facts (drawn by card.rs), the heavy
//! frame around what is about to be signed, and callouts: a status word on
//! a coloured edge, the text wrapped under itself. Widths are counted as
//! the terminal shows them, so every frame closes whatever colour its text
//! carries.

use super::card;
use super::frame::{reverse, spread, wide};
use super::hero::figure;
use super::style::{ash, bold, json, moon, paint, Rgb, AMBER, BLOOD, ICE, VENOM};
use super::text::{clean, pad, width, wrap};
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

/// The frame around a transaction under review: what `sign` signs, under
/// the figure it moves.
pub fn review(title: &str, rows: &[(&str, String)]) {
    card::flush();
    if json() {
        return;
    }
    let label_of = |n: &str| pad(&ash(&n.to_uppercase()), 16);
    let lines: Vec<String> = rows.iter().map(|(n, v)| format!("{}{}", label_of(n), styled(v))).collect();
    let inner = lines.iter().map(|l| width(l)).chain([wide().saturating_sub(4)]).max().unwrap_or(60);
    let edge = |s: &str| paint(ICE, s);
    let verb = title.split(' ').next().unwrap_or("").to_uppercase();
    let label = format!(" REVIEW · {verb} ");
    let bar = "━".repeat(inner.saturating_add(1).saturating_sub(width(&label)));
    println!("\n  {}{}{}", edge("┏━"), bold(ICE, &label), edge(&format!("{bar}┓")));
    let framed = |line: &str| println!("  {} {} {}", edge("┃"), pad(line, inner), edge("┃"));
    framed("");
    let amount = figure(title).map_or_else(|| moon(title), |f| moon(&f));
    framed(&spread(&amount, &bold(AMBER, "NOTHING IS SIGNED YET"), inner));
    framed(&ash(title));
    framed("");
    for line in &lines {
        framed(line);
    }
    framed("");
    println!("  {}", edge(&format!("┗{}┛", "━".repeat(inner.saturating_add(2)))));
}

/// A callout: the status word on an edge of its colour, the first line
/// bright, the rest quieter, all wrapped to the grid.
fn callout(word: &str, ink: Rgb, said: &str) -> String {
    let loud = matches!(word, "FAIL" | "WARN");
    let room = wide().saturating_sub(12).max(24);
    let edge = paint(ink, "▌");
    let mut out = String::new();
    for (i, line) in said.lines().flat_map(|l| wrap(&clean(l.trim_start()), room)).enumerate() {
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

pub fn warn(said: &str) {
    card::flush();
    if !json() {
        eprintln!("{}", callout("WARN", AMBER, said));
    }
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
