// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Every call is read back before it is signed and refused unless it is
//! exactly what the person asked for. The wallet core writes the calls; the
//! checks here do not trust it: they read the bytes that would be signed.

use stark8::keccak::keccak256;

pub const NOT_ASKED: &str = "The call is not the one asked for, so nothing was signed.";

/// Header fields of a transfer record, by offset: relay fee and tip (both
/// zero: no relayer is paid), asset, amounts, counterparty.
const RELAY: usize = 200;
const ASSET: usize = 216;
const AMOUNT_IN: usize = 236;
const AMOUNT_OUT: usize = 244;
const WHO: usize = 252;
/// The record of a transfer: 272 bytes of header and 1,234 of notes.
pub const RECORD: usize = 1_506;
/// Where the record starts in a settle call: selector, four head words, length.
const AT: usize = 4 + 4 * 32 + 32;

fn selector(signature: &str) -> [u8; 4] {
    let [a, b, c, d, ..] = keccak256(signature.as_bytes());
    [a, b, c, d]
}

fn word(data: &[u8], i: usize) -> Option<&[u8]> {
    data.get(i.checked_mul(32)?.checked_add(4)?..i.checked_mul(32)?.checked_add(36)?)
}

fn is(word: Option<&[u8]>, tail: &[u8]) -> bool {
    word.is_some_and(|w| w.ends_with(tail) && w.iter().take(32usize.saturating_sub(tail.len())).all(|b| *b == 0))
}

/// `approve(pool, amount)` on the token, exactly.
pub fn approve_ok(data: &[u8], pool: &[u8; 20], amount: u128) -> bool {
    data.len() == 68
        && data.starts_with(&selector("approve(address,uint256)"))
        && is(word(data, 0), pool)
        && is(word(data, 1), &amount.to_be_bytes())
}

/// `pay(asset, units, ...)` of exactly the asset and units asked.
pub fn pay_ok(data: &[u8], asset: &[u8; 20], units: u64) -> bool {
    data.starts_with(&selector("pay(address,uint256,uint256[4],bytes)"))
        && is(word(data, 0), asset)
        && is(word(data, 1), &units.to_be_bytes())
}

/// `claim(to, asset)` on the pool, exactly.
pub fn claim_ok(data: &[u8], to: &[u8; 20], asset: &[u8; 20]) -> bool {
    data.len() == 68
        && data.starts_with(&selector("claim(address,address)"))
        && is(word(data, 0), to)
        && is(word(data, 1), asset)
}

/// What a settle may do: pay `out` units of `asset` to `receiver` (nothing
/// for a private payment or an insert), with `own` as the payee.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Asked {
    pub asset: [u8; 20],
    pub out: u64,
    pub receiver: [u8; 20],
    pub own: [u8; 20],
}

/// Whether `data` is a settle of exactly what was asked.
pub fn settle_ok(data: &[u8], asked: &Asked) -> bool {
    let Some(record) = data.get(AT..AT.saturating_add(RECORD)) else {
        return false;
    };
    let u64_at =
        |at: usize| record.get(at..at.saturating_add(8)).and_then(|b| b.try_into().ok()).map(u64::from_be_bytes);
    data.starts_with(&selector("settle(bytes,bytes,address,uint256[])"))
        && is(word(data, 0), &[0x80])
        && is(word(data, 2), &asked.own)
        && is(word(data, 4), &(RECORD as u16).to_be_bytes())
        && record.get(RELAY..ASSET).is_some_and(|fees| fees.iter().all(|b| *b == 0))
        && record.get(ASSET..ASSET.saturating_add(20)) == Some(&asked.asset[..])
        && u64_at(AMOUNT_IN) == Some(0)
        && u64_at(AMOUNT_OUT) == Some(asked.out)
        && (asked.out == 0 || record.get(WHO..WHO.saturating_add(20)) == Some(&asked.receiver[..]))
}

#[cfg(test)]
#[path = "check_test.rs"]
mod tests;
