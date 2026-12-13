// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A one-line meter on stderr for work that takes a while: reading the pool,
//! proving, waiting for a block. Silent when stderr is not a terminal.

use std::io::{IsTerminal, Write};

use super::style::{ash, ice};

const BAR: usize = 24;

fn shown() -> bool {
    std::io::stderr().is_terminal() && !super::style::json()
}

/// `done` of `all`, with a label and a note after the bar.
pub fn show(label: &str, done: u64, all: u64, note: &str) {
    if !shown() {
        return;
    }
    let lit = if all == 0 {
        BAR
    } else {
        usize::try_from(u128::from(done.min(all)).saturating_mul(BAR as u128).checked_div(u128::from(all)).unwrap_or(0))
            .unwrap_or(BAR)
    };
    let bar = format!("{}{}", "█".repeat(lit), "░".repeat(BAR.saturating_sub(lit)));
    eprint!("\r\x1b[2K   {} {label:<18} {} {}", ice("⟢"), ice(&bar), ash(note));
    let _ = std::io::stderr().flush();
}

/// A step with no measure: the label and a turning mark.
pub fn spin(label: &str, tick: usize, note: &str) {
    if !shown() {
        return;
    }
    const MARKS: [&str; 8] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧"];
    let mark = MARKS.get(tick.checked_rem(MARKS.len()).unwrap_or(0)).copied().unwrap_or("·");
    eprint!("\r\x1b[2K   {} {label:<18} {}", ice(mark), ash(note));
    let _ = std::io::stderr().flush();
}

/// Clears the meter line.
pub fn clear() {
    if shown() {
        eprint!("\r\x1b[2K");
        let _ = std::io::stderr().flush();
    }
}
