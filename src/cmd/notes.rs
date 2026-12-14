// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the notes of the wallet allow and what they give away. One
//! transfer spends one note of a token, or at most the two largest of ETH.
//! A note paid in the open, by `pay`, has a value and a time anyone can
//! read: a withdrawal of the same value, or soon after, points back to it.

use serde_json::{json, Value};
use shield_pool_wallet::Session;

use super::explore_log::{logs, topic};
use super::Ctx;
use crate::keys::eth::checksummed;
use crate::keys::seal::unhex;
use crate::pool::POOL;
use crate::ui::panel;

/// A day of blocks, at one block each 12 seconds.
const DAY: u64 = 7_200;

/// The most one transfer can move in `asset`, in units, and how many notes
/// make it: the largest note of a token, the two largest of ETH.
pub fn most(s: &Session, asset: &[u8; 20]) -> (u128, usize) {
    let mut values: Vec<u64> = s.parts().1.unspent().filter(|o| o.note.asset == *asset).map(|o| o.note.value).collect();
    values.sort_unstable_by(|a, b| b.cmp(a));
    let take = if *asset == [0; 20] { 2 } else { 1 };
    let used = values.len().min(take);
    (values.iter().take(take).fold(0u128, |sum, v| sum.saturating_add(u128::from(*v))), used)
}

/// The notes of `asset` paid into this wallet in the open, inserted or still
/// waiting: an inserted one sits in one of the four queue leaves of its
/// transfer (8n to 8n + 3), an output in the leaves after them.
fn paid_in(s: &Session, asset: &[u8; 20]) -> Vec<u64> {
    let view = s.parts().1;
    let queued = view.queued().iter().filter(|(_, n)| n.asset == *asset).map(|(_, n)| n.value);
    let inserted =
        view.unspent().filter(|o| o.note.asset == *asset && o.position.checked_rem(8).is_some_and(|j| j < 4));
    inserted.map(|o| o.note.value).chain(queued).collect()
}

/// Whether this wallet was paid in the open in the last day: a `Pay` of
/// the last 7,200 blocks carries the commitment of one of its notes. The
/// logs asked for are the same for every wallet.
fn paid_lately(c: &mut Ctx, s: &Session) -> Result<bool, String> {
    let (keys, view) = s.parts();
    let notes = view.unspent().map(|o| &o.note).chain(view.queued().iter().map(|(_, n)| n));
    let mine: Vec<[u8; 32]> = notes.map(|n| n.commitment(keys.pk())).collect();
    let from = c.rpc.head()?.saturating_sub(DAY);
    let filter = json!({"address": checksummed(&POOL), "topics": [topic("Pay(uint256,bytes32,address,bytes)")]});
    let cm = |log: &Value| {
        let data = log.get("data").and_then(Value::as_str).and_then(|d| d.strip_prefix("0x")).unwrap_or("");
        unhex(data.get(..64).unwrap_or("")).ok().and_then(|w| <[u8; 32]>::try_from(w).ok())
    };
    Ok(logs(c, filter, from)?.iter().filter_map(cm).any(|w| mine.contains(&w)))
}

/// Warnings before a withdrawal of `units` of `asset`, nothing refused.
pub fn withdrawal(c: &mut Ctx, s: &Session, asset: &[u8; 20], units: u64) -> Result<(), String> {
    if paid_in(s, asset).contains(&units) {
        panel::warn(
            "This amount is the value of a note paid into this wallet in the open. Anyone can match a \
             withdrawal to a deposit of the same value; withdraw another amount.",
        );
    }
    if paid_lately(c, s)? {
        panel::warn(
            "This wallet was paid in the open less than 24 hours ago. A withdrawal soon after a deposit \
             narrows who it can be; wait hours or days.",
        );
    }
    Ok(())
}

/// The digits of `base` that count: 1,230,000 has three.
pub fn significant(base: u128) -> usize {
    let digits = base.to_string();
    digits.trim_end_matches('0').len()
}

/// A warning before a deposit of an amount with more than two digits that
/// count: an amount like 0.1234 is one of a kind in the pool.
pub fn deposit(base: u128, label: &str) {
    if significant(base) > 2 {
        panel::warn(&format!(
            "{label} is an amount few deposit. A withdrawal can be matched to it; round amounts such as \
             0.1 or 0.25 blend in."
        ));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn digits_that_count() {
        assert_eq!(super::significant(1_230_000), 3);
        assert_eq!(super::significant(100_000_000_000_000_000), 1);
        assert_eq!(super::significant(250_000_000_000_000_000), 2);
        assert_eq!(super::significant(123_400_000_000_000_000), 4);
    }
}
