// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The heavy frame around what is about to be signed, and the lines that
//! must stay in the scrollback whatever happens after them.

use super::card;
use super::frame::{spread, wide};
use super::hero::figure;
use super::style::{ash, bold, json, moon, paint, AMBER, ICE};
use super::text::{pad, width};
use super::value::styled;

/// The frame around a transaction under review: what `sign` signs, under
/// the figure it moves. With `--json` it goes to stderr, so it is read
/// before the question while stdout keeps its one document.
pub fn review(title: &str, rows: &[(&str, String)]) {
    card::flush();
    let label_of = |n: &str| pad(&ash(&n.to_uppercase()), 16);
    let lines: Vec<String> = rows.iter().map(|(n, v)| format!("{}{}", label_of(n), styled(v))).collect();
    let inner = lines.iter().map(|l| width(l)).chain([wide().saturating_sub(4)]).max().unwrap_or(60);
    let edge = |s: &str| paint(ICE, s);
    let verb = title.split(' ').next().unwrap_or("").to_uppercase();
    let label = format!(" REVIEW · {verb} ");
    let bar = "━".repeat(inner.saturating_add(1).saturating_sub(width(&label)));
    let mut out = format!("\n  {}{}{}\n", edge("┏━"), bold(ICE, &label), edge(&format!("{bar}┓")));
    let framed =
        |out: &mut String, line: &str| out.push_str(&format!("  {} {} {}\n", edge("┃"), pad(line, inner), edge("┃")));
    framed(&mut out, "");
    let amount = figure(title).map_or_else(|| moon(title), |f| moon(&f));
    framed(&mut out, &spread(&amount, &bold(AMBER, "NOTHING IS SIGNED YET"), inner));
    framed(&mut out, &ash(title));
    framed(&mut out, "");
    for line in &lines {
        framed(&mut out, line);
    }
    framed(&mut out, "");
    out.push_str(&format!("  {}", edge(&format!("┗{}┛", "━".repeat(inner.saturating_add(2))))));
    if json() {
        eprintln!("{out}");
    } else {
        println!("{out}");
    }
}

/// A line that must stay on the screen whatever follows, such as the hash
/// of a signed transaction: printed at once, on stderr under `--json`.
pub fn kept(name: &str, value: &str) {
    card::flush();
    let line = format!("    {}{}", pad(&ash(&name.to_uppercase()), 16), styled(value));
    if json() {
        eprintln!("{line}");
    } else {
        println!("{line}");
    }
}
