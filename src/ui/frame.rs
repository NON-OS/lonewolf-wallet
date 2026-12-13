// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The grid every screen keeps: two columns of margin, then one width for
//! the status bar, every panel and every callout, so all of a screen lines
//! up on the same edges whatever the terminal is.

use super::style::{colour_on, dim, ground, Rgb, ICE, INK};
use super::text::{columns, width};

/// The ground of the status bar.
const PANEL: Rgb = Rgb(30, 30, 30);

/// The columns between the margins: the terminal less four, 56 to 100.
pub fn wide() -> usize {
    columns().saturating_sub(4).clamp(56, 100)
}

/// One line across the grid: `left` at its start, `right` at its end.
pub fn spread(left: &str, right: &str, room: usize) -> String {
    let gap = room.saturating_sub(width(left)).saturating_sub(width(right)).max(2);
    format!("{left}{}{right}", " ".repeat(gap))
}

/// The status bar: one full line on its own ground. Every reset inside it
/// sets the ground again, so the colour of its words never cuts it.
pub fn bar(left: &str, right: &str) {
    let room = wide();
    let body = format!(" {} ", spread(left, right, room.saturating_sub(2)));
    if !colour_on() {
        println!("\n  {body}\n  {}", "=".repeat(room));
        return;
    }
    let ground = format!("\x1b[{}m", ground(PANEL, 48));
    println!("\n  {ground}{}\x1b[0m", body.replace("\x1b[0m", &format!("\x1b[0m{ground}")));
}

/// A thin rule across the grid, with `label` set into its start.
pub fn rule(label: &str) -> String {
    let lead = if label.is_empty() { String::new() } else { format!("{label} ") };
    format!("{lead}{}", dim(&"─".repeat(wide().saturating_sub(width(&lead)))))
}

/// `t` in reverse video, black on white, for what must not be missed:
/// a failure, a warning. Without colour it is set in brackets.
pub fn reverse(t: &str) -> String {
    if !colour_on() {
        return format!("[{t}]");
    }
    format!("\x1b[1;{};{}m{t}\x1b[0m", ground(INK, 38), ground(ICE, 48))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spread_line_fills_its_room() {
        assert_eq!(width(&spread("LØNEWOLF", "MAINNET", 40)), 40);
        assert_eq!(width(&spread(&"x".repeat(50), "y", 40)), 53);
        assert!((56..=100).contains(&wide()));
    }
}
