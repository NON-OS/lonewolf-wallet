// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The colours of the help screens: white and greys, nothing else.

use clap::builder::styling::{Color, RgbColor, Style, Styles};

const fn ink(r: u8, g: u8, b: u8) -> Style {
    Style::new().fg_color(Some(Color::Rgb(RgbColor(r, g, b))))
}

pub const STYLES: Styles = Styles::styled()
    .header(ink(255, 255, 255).bold())
    .usage(ink(255, 255, 255).bold())
    .literal(ink(238, 238, 238).bold())
    .placeholder(ink(132, 132, 132))
    .valid(ink(238, 238, 238))
    .invalid(ink(255, 255, 255).bold())
    .error(ink(255, 255, 255).bold());
