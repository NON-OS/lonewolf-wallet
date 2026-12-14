// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Numbers read from the chain. A node that leaves one out, or garbles it,
//! stops the command: nothing goes on from a guessed zero. A head block no
//! clock allows is refused: mainnet makes at most one block a 12 second
//! slot, so from a block of known time the head can be bounded here, with
//! twice that rate and a day of room, without asking anyone.

use shield_pool_wallet::Chain;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use super::reply::{quantity, result};
use super::Rpc;

/// A mainnet block and its time: 26,619,672 at 2026-12-13 06:54:59 UTC.
const KNOWN: (u64, u64) = (26_619_672, 1_797_144_899);

/// Whether a head of `block` is possible at Unix time `now`.
pub fn possible(block: u64, now: u64) -> bool {
    let most = KNOWN.0.saturating_add(now.saturating_sub(KNOWN.1) / 6).saturating_add(7_200);
    block <= most
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

impl Rpc {
    /// A quantity the node must give: a missing or garbled one is an error.
    pub fn number(&mut self, method: &str, params: Value) -> Result<u128, String> {
        quantity(&self.call(method, params)?).ok_or_else(|| format!("The node gave no number for {method}."))
    }

    /// The head block, refused past what the clock allows.
    pub fn head(&mut self) -> Result<u64, String> {
        let head = u64::try_from(self.number("eth_blockNumber", json!([]))?)
            .map_err(|_| String::from("The head block is garbled."))?;
        sane(head)
    }

    /// A request of the wallet core: kept on the node that answered last once
    /// one has, so one read of the pool never mixes nodes; a head block
    /// past the clock is refused, and logs and counts of the pool are held
    /// to a second node.
    pub(super) fn ask_chain(&mut self, body: &[u8]) -> Result<Vec<u8>, String> {
        let reply = if self.answered { self.ask_pinned(body)? } else { self.ask_raw(body)? };
        let reply = canonical(&reply)?;
        let asks_head = body.windows(15).any(|w| w == b"eth_blockNumber");
        if asks_head {
            let head = result(&reply).ok().as_ref().and_then(quantity).unwrap_or(u128::MAX);
            sane(u64::try_from(head).unwrap_or(u64::MAX))?;
        }
        if let Err(why) = self.agreed(body, &reply) {
            self.disagreed = Some(why.clone());
            return Err(why);
        }
        Ok(reply)
    }
}

impl Chain for Rpc {
    fn ask(&mut self, body: &[u8]) -> Result<Vec<u8>, String> {
        self.ask_chain(body)
    }
}

/// The reply parsed once and written back compact: the core and the checks
/// here then read one and the same value, whatever spacing or repeated key
/// the node sent.
fn canonical(reply: &[u8]) -> Result<Vec<u8>, String> {
    let v: Value = serde_json::from_slice(reply).map_err(|_| String::from("A node answered something not JSON."))?;
    serde_json::to_vec(&v).map_err(|e| e.to_string())
}

fn sane(head: u64) -> Result<u64, String> {
    if possible(head, now()) {
        Ok(head)
    } else {
        Err(format!(
            "A node claims block {head}, past what the clock allows. Nothing was done; check the system clock."
        ))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_head_past_the_clock_is_impossible() {
        let day = 86_400;
        assert!(super::possible(26_619_672 + 7_000, 1_797_144_899 + day));
        assert!(!super::possible(u64::MAX, 1_797_144_899 + day));
        assert!(!super::possible(26_619_672 + 30_000, 1_797_144_899 + day));
    }
}
