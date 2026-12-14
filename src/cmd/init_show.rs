// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The recovery words on screen, once, in a frame: drawn in buffers that
//! wipe themselves, so no copy of a word outlives the screen.

use zeroize::Zeroizing;

use crate::ui::style::{ash, paint, sgr, Rgb, DIM, ICE, MOON};
use crate::ui::text::width;

/// `text` in `c`, in a buffer of its own size that wipes itself.
fn inked(c: Rgb, heavy: bool, text: &str) -> Zeroizing<String> {
    let code = sgr(c, heavy).unwrap_or_default();
    let reset = if code.is_empty() { "" } else { "\x1b[0m" };
    let mut out = Zeroizing::new(String::with_capacity(code.len().saturating_add(text.len()).saturating_add(4)));
    out.push_str(&code);
    out.push_str(text);
    out.push_str(reset);
    out
}

fn moon(text: &str) -> Zeroizing<String> {
    inked(MOON, true, text)
}

fn dim(text: &str) -> Zeroizing<String> {
    inked(DIM, false, text)
}

/// `s` padded with spaces to `cols` columns, in a buffer that wipes itself.
fn pad(s: &str, cols: usize) -> Zeroizing<String> {
    let mut out = Zeroizing::new(String::with_capacity(s.len().saturating_add(cols)));
    out.push_str(s);
    out.push_str(&" ".repeat(cols.saturating_sub(width(s))));
    out
}

/// The 24 words in a double frame, three columns of eight, numbered down
/// each column as they are written on paper. Every string that holds a
/// word is made at its full size first, so it never moves and leaves a
/// copy behind, and wipes itself when dropped.
pub fn show(text: &str) {
    crate::ui::card::flush();
    const CELL: usize = 20;
    let list: Vec<&str> = text.split(' ').collect();
    let rows = list.len().div_ceil(3);
    let inner = CELL.saturating_mul(3).saturating_add(4);
    let edge = |s: &str| paint(ICE, s);
    let mut out = Zeroizing::new(String::with_capacity(16_384));
    let line = |out: &mut String, body: &str| {
        out.push_str("   ");
        out.push_str(&edge("║"));
        out.push_str(&pad(body, inner));
        out.push_str(&edge("║"));
        out.push('\n');
    };
    let title = " RECOVERY WORDS · 24 ";
    let side = inner.saturating_sub(title.chars().count()) / 2;
    let rest = inner.saturating_sub(side).saturating_sub(title.chars().count());
    out.push_str(&format!("\n   {}", edge(&format!("╔{}", "═".repeat(side)))));
    out.push_str(&moon(title));
    out.push_str(&format!("{}\n", edge(&format!("{}╗", "═".repeat(rest)))));
    line(&mut out, "");
    for r in 0..rows {
        let mut body = Zeroizing::new(String::with_capacity(1_024));
        body.push_str("  ");
        for c in 0..3usize {
            let at = c.saturating_mul(rows).saturating_add(r);
            if let Some(w) = list.get(at) {
                let mut cell = Zeroizing::new(String::with_capacity(256));
                cell.push_str(&dim(&format!("{:>2}", at.saturating_add(1))));
                cell.push_str("  ");
                cell.push_str(&moon(w));
                body.push_str(&pad(&cell, CELL));
            }
        }
        line(&mut out, &body);
    }
    line(&mut out, "");
    line(&mut out, &format!("  {}", ash("paper only · never a photo, a cloud note or a website")));
    out.push_str(&format!("   {}\n", edge(&format!("╚{}╝", "═".repeat(inner)))));
    // With --json the one document on stdout stays clean; the words go to the terminal.
    if crate::ui::style::json() {
        eprint!("{}", out.as_str());
    } else {
        print!("{}", out.as_str());
    }
}
