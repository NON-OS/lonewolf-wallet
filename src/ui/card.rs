// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Frames: a section is gathered while a command fills it and drawn whole
//! when the next thing is printed, so its frame can close at the width of
//! what it holds. Labels sit in one column; figures align on their decimal
//! point, the way a ledger sets them.

use std::cell::RefCell;

use super::frame::{rule, wide};
use super::style::{ash, bold, json, paint, Rgb, ICE};
use super::text::{capitals, pad, width, wrap};
use super::value::styled;

const EDGE: Rgb = Rgb(84, 84, 84);
const LABEL: usize = 16;

enum Row {
    Fact(String, String),
    Line(String),
}

thread_local! {
    static OPEN: RefCell<Option<(String, Vec<Row>)>> = const { RefCell::new(None) };
}

fn edge(s: &str) -> String {
    paint(EDGE, s)
}

/// The integer digits of a figure, for aligning decimal points.
fn digits(value: &str) -> Option<usize> {
    let number = value.split(' ').next()?;
    let whole = number.split('.').next()?;
    (!whole.is_empty() && whole.chars().all(|c| c.is_ascii_digit()) && number.contains('.')).then_some(whole.len())
}

/// Starts a section, drawing the one before it.
pub fn open(title: &str) {
    flush();
    OPEN.with(|o| *o.borrow_mut() = Some((capitals(title), Vec::new())));
}

/// A fact of the open section, or a line of its own where none is open.
pub fn fact(name: &str, value: &str) {
    let loose = OPEN.with(|o| match o.borrow_mut().as_mut() {
        Some((_, rows)) => {
            rows.push(Row::Fact(name.to_string(), value.to_string()));
            false
        }
        None => true,
    });
    if loose && !json() {
        println!("    {}{}", pad(&ash(&name.to_uppercase()), LABEL), styled(value));
    }
}

/// A line already formatted, inside the open section or on its own.
pub fn line(text: &str) {
    let loose = OPEN.with(|o| match o.borrow_mut().as_mut() {
        Some((_, rows)) => {
            rows.push(Row::Line(text.to_string()));
            false
        }
        None => true,
    });
    if loose && !json() {
        println!("    {text}");
    }
}

/// Draws the open section, if any, as wide as the grid: a line wider than
/// that widens its own frame rather than break it.
pub fn flush() {
    let Some((title, rows)) = OPEN.with(|o| o.borrow_mut().take()) else { return };
    if json() {
        return;
    }
    if rows.is_empty() {
        println!("\n  {}", rule(&bold(ICE, &title)));
        return;
    }
    let room = wide().saturating_sub(4);
    let lead = rows.iter().filter_map(|r| if let Row::Fact(_, v) = r { digits(v) } else { None }).max().unwrap_or(0);
    let mut lines = Vec::new();
    for row in &rows {
        match row {
            Row::Line(text) => lines.push(text.clone()),
            Row::Fact(name, value) => {
                let shift = digits(value).map_or(0, |d| lead.saturating_sub(d));
                let value = format!("{}{value}", " ".repeat(shift));
                let parts = if value.contains('\x1b') { vec![value] } else { wrap(&value, room.saturating_sub(LABEL)) };
                for (i, part) in parts.iter().enumerate() {
                    let label = if i == 0 { ash(&name.to_uppercase()) } else { String::new() };
                    lines.push(format!("{}{}", pad(&label, LABEL), styled(part)));
                }
            }
        }
    }
    let inner = lines.iter().map(|l| width(l)).chain([room]).max().unwrap_or(room);
    let top = "─".repeat(inner.saturating_sub(width(&title)).saturating_sub(1));
    println!("\n  {}{}{}", edge("┌─ "), bold(ICE, &title), edge(&format!(" {top}┐")));
    for l in &lines {
        println!("  {} {} {}", edge("│"), pad(l, inner), edge("│"));
    }
    println!("  {}", edge(&format!("└{}┘", "─".repeat(inner.saturating_add(2)))));
}

#[cfg(test)]
mod tests {
    use super::digits;

    #[test]
    fn figures_are_told_by_their_point() {
        assert_eq!(digits("9.969966 ETH"), Some(1));
        assert_eq!(digits("1234.5 NOX"), Some(4));
        assert_eq!(digits("block 26621327"), None);
        assert_eq!(digits("26621327"), None);
    }
}
