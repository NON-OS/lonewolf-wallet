// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A second opinion, the same question to another node than the one that
//! answered last, so one lying node cannot set what is signed alone; and
//! the send nodes, which take a signed transaction.

use serde_json::{json, Value};

use super::reply::{refused, result};
use super::Rpc;

impl Rpc {
    /// The answer of another node on mainnet, or none where the route has
    /// only one node, or no other node answered.
    pub fn second(&mut self, method: &str, params: Value) -> Option<Result<Value, String>> {
        let n = self.read.len();
        let body = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).to_string();
        for turn in 1..n {
            let i = self.at.wrapping_add(turn).checked_rem(n).unwrap_or(0);
            if !self.on_chain(i) {
                continue;
            }
            let url = self.read.get(i).cloned().unwrap_or_default();
            if let Ok(reply) = self.post(&url, &body) {
                if !refused(&reply) {
                    return Some(result(&reply));
                }
            }
        }
        None
    }

    /// One body to the node that answered last, and to no other.
    pub(super) fn ask_pinned(&mut self, body: &[u8]) -> Result<Vec<u8>, String> {
        let url = self.read.get(self.at).cloned().unwrap_or_default();
        let body = std::str::from_utf8(body).map_err(|_| String::from("the request is not text"))?;
        self.post(&url, body).map_err(|e| format!("{url}: {e}"))
    }

    /// A signed transaction to the send nodes; the hash the first one gave.
    pub fn send_raw(&mut self, raw: &str) -> Result<String, String> {
        let body = json!({"jsonrpc": "2.0", "id": 1, "method": "eth_sendRawTransaction", "params": [raw]});
        let mut last = String::from("no node took the transaction");
        for url in self.send.clone() {
            match self.post(&url, &body.to_string()).and_then(|r| result(&r)) {
                Ok(Value::String(hash)) if crate::ui::text::is_hash(&hash) => return Ok(hash),
                Ok(other) => last = format!("{url} answered {}", crate::ui::text::clean(&other.to_string())),
                Err(e) => last = format!("{url}: {e}"),
            }
        }
        Err(last)
    }
}
