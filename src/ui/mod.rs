// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Everything a person sees: colour, the banner, panels, the progress
//! meter and the questions. Screens go to stdout, progress to stderr, and
//! with `--json` only one JSON document reaches stdout.

pub mod ask;
pub mod banner;
pub mod card;
pub mod frame;
pub mod hero;
pub mod mark;
pub mod meter;
pub mod motion;
pub mod panel;
pub mod review;
pub mod style;
pub mod text;
pub mod time;
pub mod timeline;
pub mod value;
mod wolf_art;
