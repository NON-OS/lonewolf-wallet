// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What gas costs now, read from the last 20 blocks, and the cap it must
//! stay under. A transaction pays at most the base fee doubled and the tip:
//! room for six full blocks in a row before it waits.

use serde_json::{json, Value};

use crate::net::reply::quantity;
use crate::net::Rpc;

pub const GWEI: u128 = 1_000_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speed {
    Slow,
    Normal,
    Fast,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fees {
    /// The base fee of the next block.
    pub base: u128,
    pub tip: u128,
    pub max_fee: u128,
}

/// The fees of `speed`: the 25th, 50th or 90th percentile of the tips paid,
/// read from two nodes where the route has two. The tip, paid in full, is
/// the lower of the two; the base fee the higher, which only raises what the
/// transaction may pay at most, never what it pays. One node cannot raise
/// the price alone.
pub fn now(rpc: &mut Rpc, speed: Speed) -> Result<Fees, String> {
    let ask = json!(["0x14", "latest", [25, 50, 90]]);
    let (mut base, mut tip) = read(&rpc.call("eth_feeHistory", ask.clone())?, speed)?;
    if let Some(other) = rpc.second("eth_feeHistory", ask)? {
        let (b, t) = read(&other, speed)?;
        (base, tip) = (base.max(b), tip.min(t));
    }
    let max_fee = base.saturating_mul(2).saturating_add(tip);
    Ok(Fees { base, tip, max_fee })
}

/// The base fee of the next block and the median tip of `speed` in `history`.
fn read(history: &Value, speed: Speed) -> Result<(u128, u128), String> {
    let base = history.get("baseFeePerGas").and_then(Value::as_array).and_then(|b| b.last()).and_then(quantity);
    let column = match speed {
        Speed::Slow => 0,
        Speed::Normal => 1,
        Speed::Fast => 2,
    };
    let mut tips: Vec<u128> = history
        .get("reward")
        .and_then(Value::as_array)
        .map(|rows| rows.iter().filter_map(|r| r.get(column).and_then(quantity)).collect())
        .unwrap_or_default();
    tips.sort_unstable();
    let base = base.ok_or("A node gave no base fee.")?;
    Ok((base, tips.get(tips.len() / 2).copied().unwrap_or(GWEI / 100).max(GWEI / 1000)))
}

/// A decimal number of gwei as wei: "2", "0.25". At most 9 decimals.
pub fn gwei(text: &str) -> Result<u128, String> {
    crate::pool::amount::base_of(text, 9).map_err(|_| format!("{text} is not an amount of gwei."))
}

/// Wei as gwei with three decimals, for a screen.
/// A fee per gas in gwei: three decimals at least, more where they count.
pub fn shown(wei: u128) -> String {
    let part = format!("{:09}", wei % GWEI);
    let keep = part.trim_end_matches('0').len().max(3);
    format!("{}.{} gwei", wei / GWEI, part.get(..keep).unwrap_or("000"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_small_fee_keeps_its_digits() {
        assert_eq!(super::shown(1_500_000_000), "1.500 gwei");
        assert_eq!(super::shown(44_123), "0.000044123 gwei");
        assert_eq!(super::shown(0), "0.000 gwei");
    }
}
