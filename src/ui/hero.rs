// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The figure a screen is about: the private balance, the amount under
//! review. Trailing zeros go; every digit that counts stays.

use super::style::{ash, bold, json, moon, ICE};

/// "0.010000000 ETH" as "0.01 ETH": the number without its trailing zeros.
pub fn trimmed(amount: &str) -> String {
    let mut words = amount.split(' ');
    let number = words.next().unwrap_or("");
    let number = if number.contains('.') { number.trim_end_matches('0').trim_end_matches('.') } else { number };
    let rest: Vec<&str> = words.collect();
    format!("{number} {}", rest.join(" ")).trim_end().to_string()
}

/// The figure of a title, such as "0.01 ETH" of "Deposit 0.010000 ETH".
pub fn figure(title: &str) -> Option<String> {
    let mut words = title.split(' ').skip_while(|w| !w.starts_with(|c: char| c.is_ascii_digit()));
    let number = words.next()?;
    Some(trimmed(&format!("{number} {}", words.next().unwrap_or(""))))
}

/// A figure on a line of its own across the grid: the label at the start,
/// the figure at the end, with a line of context under it.
pub fn hero(label: &str, amount: &str, under: &str) {
    super::card::flush();
    if json() {
        return;
    }
    println!("\n   {}   {}", bold(ICE, label), moon(&trimmed(amount)));
    println!("   {}", ash(under));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn figures_lose_trailing_zeros_only() {
        assert_eq!(figure("Deposit 0.010000000 ETH").as_deref(), Some("0.01 ETH"));
        assert_eq!(figure("Insert pending notes"), None);
        assert_eq!(trimmed("100 NOX"), "100 NOX");
        assert_eq!(trimmed("10.000000 ETH"), "10 ETH");
    }
}
