// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A second opinion, the same question to another node than the one that
//! answered last, so one lying node cannot set what is signed alone; and
//! the send nodes, which take a signed transaction.

use serde_json::{json, Value};

use super::patient::{patient, pauses};
use super::reply::{refused, result};
use super::Rpc;

const ALONE: &str = "Only one node answered, so its answer could not be checked against another. \
                     Nothing was shown or signed; try again in a minute.";

impl Rpc {
    /// Whether the route reads one node only, the one the person named, so
    /// that no answer can be held against a second node.
    pub fn alone(&self) -> bool {
        self.read.len() < 2
    }

    /// The result of `method`, or the error the node gave.
    pub fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let body = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).to_string();
        result(&self.ask_raw(body.as_bytes())?)
    }

    /// The answer of another node on mainnet; none only where the route has
    /// one node, the one the person named. Where it has more and no other
    /// node answers, the read stops: a check that one node alone could
    /// skip, by making the others fail, is no check.
    pub fn second(&mut self, method: &str, params: Value) -> Result<Option<Value>, String> {
        let body = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).to_string();
        self.second_raw(&body)?.map(|(_, reply)| result(&reply)).transpose()
    }

    /// The reply of another node on mainnet to `body`, as `second` asks it,
    /// with the place of that node in the route.
    pub(super) fn second_raw(&mut self, body: &str) -> Result<Option<(usize, Vec<u8>)>, String> {
        let n = self.read.len();
        if n < 2 {
            return Ok(None);
        }
        // A refusal may be a server behind the head: that round is asked
        // again after a pause, as `patient` does.
        for pause in pauses() {
            std::thread::sleep(pause);
            let mut refusals = false;
            for turn in 1..n {
                let i = self.at.wrapping_add(turn).checked_rem(n).unwrap_or(0);
                if !self.on_chain(i) {
                    continue;
                }
                let url = self.read.get(i).cloned().unwrap_or_default();
                match self.post(&url, body) {
                    Ok(reply) if !refused(&reply) && result(&reply).is_ok() => return Ok(Some((i, reply))),
                    Ok(_) => refusals = true,
                    Err(_) => {}
                }
            }
            if !refusals {
                break;
            }
        }
        Err(String::from(ALONE))
    }

    /// The result node `i` of the route gives to `body`, a refusal asked
    /// again as `patient` does.
    pub(super) fn ask_node(&self, i: usize, body: &str) -> Result<Value, String> {
        let url = self.read.get(i).cloned().unwrap_or_default();
        result(&patient(|| self.post(&url, body))?)
    }

    /// The same nodes over fresh circuits, asking first another node than
    /// this one: what is read there is not tied to what is read here.
    pub fn apart(&self) -> Result<Rpc, String> {
        self.apart_by(1)
    }

    /// As `apart`, asking first the node `step` places on from this one:
    /// two reads that must not meet at one node take two steps.
    pub fn apart_by(&self, step: usize) -> Result<Rpc, String> {
        let mut other = Rpc::new(&self.route, self.own.as_deref())?;
        other.at = self.at.wrapping_add(step).checked_rem(other.read.len()).unwrap_or(0);
        Ok(other)
    }

    /// One body to the node that answered last, and to no other; a refusal
    /// is asked again there, as `patient` does.
    pub(super) fn ask_pinned(&mut self, body: &[u8]) -> Result<Vec<u8>, String> {
        let url = self.read.get(self.at).cloned().unwrap_or_default();
        let body = std::str::from_utf8(body).map_err(|_| String::from("the request is not text"))?;
        patient(|| self.post(&url, body)).map_err(|e| format!("{url}: {e}"))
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
