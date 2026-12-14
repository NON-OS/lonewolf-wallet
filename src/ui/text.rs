// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Widths as the terminal sees them: colour codes take no columns.

/// The columns `s` takes: characters outside escape sequences.
pub fn width(s: &str) -> usize {
    let mut cols = 0usize;
    let mut escape = false;
    for c in s.chars() {
        match (escape, c) {
            (false, '\x1b') => escape = true,
            (true, 'm') => escape = false,
            (true, _) => {}
            (false, _) => cols = cols.saturating_add(1),
        }
    }
    cols
}

/// The columns of the terminal, 80 where it does not say.
pub fn columns() -> usize {
    terminal_size::terminal_size().map_or(80, |(w, _)| usize::from(w.0))
}

/// `s` padded with spaces to `cols` columns.
pub fn pad(s: &str, cols: usize) -> String {
    format!("{s}{}", " ".repeat(cols.saturating_sub(width(s))))
}

/// `s`, plain text, broken at spaces into lines of at most `cols` columns.
pub fn wrap(s: &str, cols: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in s.split(' ') {
        let open = lines.last().map_or(0, |l| width(l));
        if open > 0 && open.saturating_add(1).saturating_add(width(word)) > cols {
            lines.push(String::new());
        }
        if let Some(last) = lines.last_mut() {
            if !last.is_empty() {
                last.push(' ');
            }
            last.push_str(word);
        }
    }
    lines
}

/// Text from outside, a node or a relay, made safe to print: control
/// characters (escape codes among them), bidirectional overrides and
/// invisible characters are dropped, and the rest is cut at 240 characters,
/// so no reply can move the cursor, write the clipboard or hide its words.
pub fn clean(s: &str) -> String {
    whole(s).chars().take(240).collect()
}

/// As `clean`, without the cut: for the text of this program itself.
pub fn whole(s: &str) -> String {
    let unsafe_char = |c: char| {
        c.is_control()
            || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}')
            || matches!(c, '\u{061c}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}')
    };
    s.chars().map(|c| if c == '\n' || c == '\t' { ' ' } else { c }).filter(|c| !unsafe_char(*c)).collect()
}

/// Whether `s` is a 32-byte hash as JSON-RPC writes one: 0x and 64 hex digits.
pub fn is_hash(s: &str) -> bool {
    s.len() == 66 && s.starts_with("0x") && s.get(2..).is_some_and(|h| h.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// A title in capitals, but an address keeps its letter case: the case of
/// a 0x address is its checksum.
pub fn capitals(title: &str) -> String {
    let word = |w: &str| if w.starts_with("0x") || w.starts_with("nox1") { w.to_string() } else { w.to_uppercase() };
    title.split(' ').map(word).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::{pad, width};

    #[test]
    fn colour_takes_no_columns() {
        assert_eq!(width("\x1b[1;38;2;1;2;3mwolf\x1b[0m"), 4);
        assert_eq!(width("LØNEWOLF ⣿⣿"), 11);
        assert_eq!(width(&pad("\x1b[38;5;81mab\x1b[0m", 5)), 5);
        assert_eq!(super::clean("ok\x1b]52;c;QQ==\x07\u{202e}cba\u{200b}"), "ok]52;c;QQ==cba");
        assert_eq!(super::clean("a\nb\u{9b}2J"), "a b2J");
        assert_eq!(super::clean(&"x".repeat(300)).len(), 240);
        assert_eq!(super::whole(&"x".repeat(300)).len(), 300);
        assert_eq!(super::capitals("Withdraw 1 ETH to 0xaBc"), "WITHDRAW 1 ETH TO 0xaBc");
        assert!(super::is_hash(&format!("0x{}", "ab".repeat(32))));
        assert!(!super::is_hash(&format!("0x{}\x1b", "ab".repeat(31))));
        assert_eq!(super::wrap("the pool hides who paid whom", 12), ["the pool", "hides who", "paid whom"]);
    }
}
