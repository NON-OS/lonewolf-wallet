// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The splash, and the status bar over every screen: the name and the
//! screen at its start, where the screen reaches the world at its end.

use std::io::IsTerminal;

use super::frame::{bar, wide};
use super::mark;
use super::style::{ash, bold, dim, json, moon, paint, AMBER, ICE, MOON, VENOM};
use super::text::width;

fn centred(line: &str, wide: usize) {
    println!("  {}{line}", " ".repeat(wide.saturating_sub(width(line)) / 2));
}

/// The splash: the wolf, the name spaced out under it, and what the name
/// stands for. Where the wolf does not fit, the name stands alone.
pub fn full() {
    super::card::flush();
    if json() {
        return;
    }
    let room = wide();
    println!();
    if std::io::stdout().is_terminal() && room >= mark::width() {
        let left = " ".repeat(room.saturating_sub(mark::width()) / 2);
        for row in mark::rows() {
            println!("  {left}{row}");
            super::motion::beat(16);
        }
    }
    println!();
    let name: Vec<String> = "LØNEWOLF".chars().map(String::from).collect();
    centred(&bold(ICE, &name.join("   ")), room);
    println!();
    centred(
        &format!("{}{}{}", moon("THE NØNOS SHIELDED POOL"), dim("   ·   "), ash("alone, with only Ethereum")),
        room,
    );
    let version = ash(concat!("v", env!("CARGO_PKG_VERSION")));
    centred(&format!("{}{version}", dim("no owner  ·  no relayer  ·  no trusted setup  ·  ")), room);
}

/// The end of the bar on a screen that reaches the chain: the network, and
/// the route coloured by what it hides.
pub fn route(network: &str, route: &str) -> String {
    let (ink, label) = if route.starts_with("tor") {
        (VENOM, "● TOR")
    } else if route.starts_with("nym") {
        (AMBER, "● NYM")
    } else {
        (VENOM, "● LOCAL")
    };
    let detail = route.split_once(' ').map_or(route, |(_, rest)| rest).trim_start_matches("NET: ");
    let detail: String = detail.chars().take(34).collect();
    format!("{}  {}  {}", bold(MOON, network), bold(ink, label), ash(&detail))
}

/// The end of the bar on a screen that sends nothing.
pub fn offline() -> String {
    format!("{}  {}", bold(VENOM, "○ OFFLINE"), ash("nothing leaves this machine"))
}

/// The end of the bar on a screen with no route of its own.
pub fn local() -> String {
    ash(concat!("LØNEWOLF v", env!("CARGO_PKG_VERSION")))
}

fn left(path: &[&str]) -> String {
    let mut out = bold(ICE, "LØNEWOLF");
    for part in path {
        out.push_str(&format!(" {} {}", dim("╱"), bold(MOON, part)));
    }
    out
}

/// The head of a screen: the bar, then what the screen does.
pub fn screen(word: &str, what: &str, end: &str) {
    super::card::flush();
    if json() {
        return;
    }
    bar(&left(&[word]), end);
    println!("   {}", ash(what));
}

/// The head of one step of a guided flow: where it is, and what is left.
pub fn step(flow: &str, at: usize, of: usize, word: &str, what: &str) {
    super::card::flush();
    if json() {
        return;
    }
    let track: Vec<String> = (1..=of).map(|i| if i <= at { paint(ICE, "━━━━") } else { dim("────") }).collect();
    let end = format!("{}  {}", track.join(" "), ash(&format!("STEP {at} OF {of}")));
    bar(&left(&[flow, word]), &end);
    println!("   {}", ash(what));
}
