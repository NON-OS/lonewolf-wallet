// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A second opinion on what the wallet core reads of the pool: every page
//! of its logs, as a Keccak digest of the logs in chain order, and its
//! counts of transfers and payments. A node that rewrites a nullifier or a
//! sealed note in a log, or makes up a payment, changes no root, count or
//! queue entry the pool keeps, but it cannot match the logs of another
//! node. The pages and counts asked are the same for every wallet, so the
//! second node learns no more than the first.

use std::time::Duration;

use serde_json::Value;

use super::reply::{quantity, result};
use super::Rpc;
use crate::keys::seal::hex;

const LOGS: &str = "Two nodes give different logs of the pool for the same blocks: a node changed, hid or made \
                    up an event, or a block landed while reading. Nothing was shown or signed; run it again.";
const COUNTS: &str = "Two nodes count a different number of payments or transfers in the pool: a node held back \
                      events, or one landed while reading. Nothing was shown or signed; run it again.";

const BEHIND: &str = "The second node did not reach the blocks the first one read, within half a minute. \
                      Nothing was shown or signed; run it again.";

/// How long to wait for a second node behind the first, and how often.
const WAIT: Duration = Duration::from_millis(if cfg!(test) { 50 } else { 3_000 });
const TRIES: usize = 10;
const BLOCK: &str = r#"{"jsonrpc":"2.0","id":1,"method":"eth_blockNumber","params":[]}"#;

impl Rpc {
    /// Holds `reply`, the answer of the first node to `body`, to another
    /// node where the route has one: logs of the pool and its counts only.
    pub(super) fn agreed(&mut self, body: &[u8], reply: &[u8]) -> Result<(), String> {
        let ask: Value = serde_json::from_slice(body).map_err(|_| String::from("the request is not JSON"))?;
        let method = ask.get("method").and_then(Value::as_str).unwrap_or("");
        let logs = method == "eth_getLogs";
        if !logs && !(method == "eth_call" && counts(&ask)) {
            return Ok(());
        }
        let text = std::str::from_utf8(body).map_err(|_| String::from("the request is not text"))?;
        let Some((i, other)) = self.second_raw(text)? else { return Ok(()) };
        let mine = result(reply)?;
        let same = |theirs: &Value| match logs {
            true => digest(&mine).is_some_and(|d| digest(theirs) == Some(d)),
            false => mine == *theirs,
        };
        if same(&result(&other)?) {
            return Ok(());
        }
        // A second node a block or two behind the first may not hold the
        // newest block yet. A page of logs is asked again once that node
        // holds its last block; a count, once more each wait. What still
        // differs then is refused.
        let last = ask.get("params").and_then(|p| p.get(0)).and_then(|f| f.get("toBlock")).and_then(quantity);
        for turn in 0..=TRIES {
            let holds = || self.ask_node(i, BLOCK).ok().as_ref().and_then(quantity) >= last;
            if logs && holds() {
                return if same(&self.ask_node(i, text)?) { Ok(()) } else { Err(String::from(LOGS)) };
            }
            if !logs && turn > 0 && same(&self.ask_node(i, text)?) {
                return Ok(());
            }
            if turn < TRIES {
                std::thread::sleep(WAIT);
            }
        }
        Err(String::from(if logs { BEHIND } else { COUNTS }))
    }

    /// Why a second node refused what the first gave the core, if it did.
    pub fn disagreement(&mut self) -> Option<String> {
        self.disagreed.take()
    }
}

/// Whether `ask` is a call of `count()` or `tail()` of the pool.
fn counts(ask: &Value) -> bool {
    let call = ask.get("params").and_then(|p| p.get(0));
    let field = |k: &str| call.and_then(|c| c.get(k)).and_then(Value::as_str).map(str::to_ascii_lowercase);
    let pool = format!("0x{}", hex(&crate::pool::POOL));
    let selector = |s: &str| format!("0x{}", hex(&crate::cmd::read::selector(s)));
    field("to") == Some(pool) && field("data").is_some_and(|d| d == selector("count()") || d == selector("tail()"))
}

/// The Keccak-256 of the logs of `page` in chain order: block, index,
/// address, topics, data and transaction of each, removed logs left out as
/// the core leaves them. None for a page out of chain order or garbled.
pub fn digest(page: &Value) -> Option<[u8; 32]> {
    let mut rows: Vec<((u128, u128), String)> = Vec::new();
    for log in page.as_array()? {
        if log.get("removed") == Some(&Value::Bool(true)) {
            continue;
        }
        let text = |k: &str| log.get(k).and_then(Value::as_str).map(str::to_ascii_lowercase);
        let topics: Option<Vec<String>> =
            log.get("topics")?.as_array()?.iter().map(|t| t.as_str().map(str::to_ascii_lowercase)).collect();
        let at = (quantity(log.get("blockNumber")?)?, quantity(log.get("logIndex")?)?);
        let row = format!("{}|{}|{}|{}", text("address")?, topics?.join(","), text("data")?, text("transactionHash")?);
        if rows.last().is_some_and(|(last, _)| *last >= at) {
            return None;
        }
        rows.push((at, row));
    }
    let all: String = rows.iter().map(|((block, index), row)| format!("{block}:{index}:{row};")).collect();
    Some(stark8::keccak::keccak256(all.as_bytes()))
}

#[cfg(test)]
#[path = "agree_test.rs"]
mod tests;
