// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Colour, in greys. Every piece of text names its grey, so the screen reads the
//! same on any terminal theme. 24-bit where the terminal says it has it,
//! the nearest of the 256 colours otherwise, none in a pipe, with
//! `--no-color` or `NO_COLOR`; `--json` turns every screen off.

use std::io::IsTerminal;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

static DEPTH: AtomicU8 = AtomicU8::new(0);
static JSON: AtomicBool = AtomicBool::new(false);
const NONE: u8 = 0;
const PALETTE: u8 = 1;
const TRUE: u8 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

// Black and white only: every ink is a grey, and what a colour would say
// is said by brightness, weight and reverse video instead.
pub const MOON: Rgb = Rgb(238, 238, 238);
pub const TEXT: Rgb = Rgb(200, 200, 200);
pub const ASH: Rgb = Rgb(132, 132, 132);
pub const DIM: Rgb = Rgb(80, 80, 80);
pub const ICE: Rgb = Rgb(255, 255, 255);
pub const VENOM: Rgb = Rgb(255, 255, 255);
pub const AMBER: Rgb = Rgb(255, 255, 255);
pub const BLOOD: Rgb = Rgb(255, 255, 255);
/// The ground of reverse video: black ink on white.
pub const INK: Rgb = Rgb(0, 0, 0);

pub fn init(no_colour: bool, json: bool) {
    let refused = std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
    let depth = if no_colour || refused || !std::io::stdout().is_terminal() {
        NONE
    } else if std::env::var("COLORTERM").is_ok_and(|v| v.contains("truecolor") || v.contains("24bit")) {
        TRUE
    } else {
        PALETTE
    };
    DEPTH.store(depth, Ordering::Relaxed);
    JSON.store(json, Ordering::Relaxed);
}

/// Whether the screen is JSON: the panels print nothing then.
pub fn json() -> bool {
    JSON.load(Ordering::Relaxed)
}

/// The nearest colour of the 6 x 6 x 6 cube of the 256.
fn cube(c: Rgb) -> u8 {
    let step = |v: u8| -> u8 {
        if v < 48 {
            0
        } else if v < 115 {
            1
        } else {
            (v.saturating_sub(35) / 40).min(5)
        }
    };
    16u8.saturating_add(step(c.0).saturating_mul(36))
        .saturating_add(step(c.1).saturating_mul(6))
        .saturating_add(step(c.2))
}

pub fn sgr(c: Rgb, bold: bool) -> Option<String> {
    let weight = if bold { "1;" } else { "" };
    match DEPTH.load(Ordering::Relaxed) {
        TRUE => Some(format!("\x1b[{weight}38;2;{};{};{}m", c.0, c.1, c.2)),
        PALETTE => Some(format!("\x1b[{weight}38;5;{}m", cube(c))),
        _ => None,
    }
}

/// Whether colour is on at all.
pub fn colour_on() -> bool {
    DEPTH.load(Ordering::Relaxed) != NONE
}

/// The code that sets the foreground (38) or the background (48) to `c`.
pub fn ground(c: Rgb, layer: u8) -> String {
    if DEPTH.load(Ordering::Relaxed) == TRUE {
        format!("{layer};2;{};{};{}", c.0, c.1, c.2)
    } else {
        format!("{layer};5;{}", cube(c))
    }
}

pub fn paint(c: Rgb, text: &str) -> String {
    sgr(c, false).map_or_else(|| text.to_string(), |s| format!("{s}{text}\x1b[0m"))
}

pub fn bold(c: Rgb, text: &str) -> String {
    sgr(c, true).map_or_else(|| text.to_string(), |s| format!("{s}{text}\x1b[0m"))
}

pub fn moon(t: &str) -> String {
    bold(MOON, t)
}
pub fn text(t: &str) -> String {
    paint(TEXT, t)
}
pub fn ice(t: &str) -> String {
    paint(ICE, t)
}
pub fn ash(t: &str) -> String {
    paint(ASH, t)
}
pub fn dim(t: &str) -> String {
    paint(DIM, t)
}
pub fn blood(t: &str) -> String {
    bold(BLOOD, t)
}
pub fn venom(t: &str) -> String {
    bold(VENOM, t)
}
