// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The privacy guide, offline: every chapter, or one by its topic.

use super::guide_text::{Chapter, CHAPTERS};
use crate::ui::card;
use crate::ui::style::{paint, text, ICE};
use crate::ui::text::{columns, wrap};
use crate::ui::{banner, style};

fn print(n: usize, c: &Chapter) {
    card::open(&format!("{n:02}  {}", c.title));
    let cols = columns().min(108).saturating_sub(14);
    for line in c.lines {
        for (i, part) in wrap(line, cols).iter().enumerate() {
            let mark = if i == 0 { paint(ICE, "▸") } else { String::from(" ") };
            card::line(&format!("{mark} {}", text(part)));
        }
    }
}

pub fn run(topic: Option<&str>) -> Result<(), String> {
    let picked: Vec<&Chapter> = match topic {
        None => CHAPTERS.iter().collect(),
        Some(t) => CHAPTERS.iter().filter(|c| c.topic.eq_ignore_ascii_case(t)).collect(),
    };
    if picked.is_empty() {
        let topics: Vec<&str> = CHAPTERS.iter().map(|c| c.topic).collect();
        return Err(format!("No chapter {}. The topics: {}.", topic.unwrap_or(""), topics.join(", ")));
    }
    if style::json() {
        let doc: Vec<_> =
            picked.iter().map(|c| serde_json::json!({"topic": c.topic, "title": c.title, "lines": c.lines})).collect();
        println!("{}", serde_json::Value::Array(doc));
        return Ok(());
    }
    banner::screen("GUIDE", "privacy is a habit: what the pool hides, and what is left to you", &banner::offline());
    for (i, c) in picked.into_iter().enumerate() {
        print(CHAPTERS.iter().position(|k| k.topic == c.topic).map_or(i, |p| p.saturating_add(1)), c);
    }
    Ok(())
}
