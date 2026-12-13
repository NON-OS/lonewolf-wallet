// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! JSON-RPC to the nodes of the route. A node is asked its chain id before
//! anything else is read from it, and one that refuses a request (an error
//! and no result, such as a log range past its plan) hands it to the next.

use serde_json::{json, Value};
use shield_pool_wallet::Chain;

use super::agent::agent;
use super::hosts::{checked_url, is_local, is_onion, CHAIN_ID, READ, SEND};
use super::reply::{quantity, refused, result};
use super::route::Route;

pub struct Rpc {
    /// Each node with the agent that reaches it, a circuit of its own.
    agents: Vec<(String, ureq::Agent)>,
    pub(super) read: Vec<String>,
    pub(super) send: Vec<String>,
    /// The node that answered last, asked first next time.
    pub(super) at: usize,
    /// Nodes found on the right chain.
    checked: Vec<bool>,
    /// Whether any node has answered yet.
    pub(super) answered: bool,
}

impl Rpc {
    /// The nodes of `route`: `own` alone when the person names a node, else
    /// the public nodes of mainnet. A node on this machine is the only one
    /// asked without Tor or Nym; an onion only through Tor.
    pub fn new(route: &Route, own: Option<&str>) -> Result<Rpc, String> {
        if matches!(route, Route::Local) != own.is_some_and(is_local) {
            return Err(String::from("Only a node on this machine is asked without Tor or Nym."));
        }
        if own.is_some_and(is_onion) && !matches!(route, Route::Tor { .. }) {
            return Err(String::from("An .onion node is reached only through Tor; drop --nym."));
        }
        let (read, send) = match own {
            Some(url) => (vec![checked_url(url)?], vec![checked_url(url)?]),
            None => (READ.map(String::from).to_vec(), SEND.map(String::from).to_vec()),
        };
        let mut agents: Vec<(String, ureq::Agent)> = Vec::new();
        for url in read.iter().chain(&send) {
            if agents.iter().all(|(u, _)| u != url) {
                agents.push((url.clone(), agent(route, agents.len(), own.is_some())?));
            }
        }
        let checked = vec![false; read.len()];
        Ok(Rpc { agents, read, send, at: 0, checked, answered: false })
    }

    pub(super) fn post(&self, url: &str, body: &str) -> Result<Vec<u8>, String> {
        let agent = self.agents.iter().find(|(u, _)| u == url).map(|(_, a)| a).ok_or("no agent for that node")?;
        let reply = agent.post(url).set("content-type", "application/json").send_string(body);
        match reply {
            Ok(r) => r.into_string().map(String::into_bytes).map_err(|e| e.to_string()),
            Err(ureq::Error::Status(code, _)) => Err(format!("HTTP {code}")),
            Err(e) => Err(e.kind().to_string()),
        }
    }

    pub(super) fn on_chain(&mut self, i: usize) -> bool {
        if self.checked.get(i).copied().unwrap_or(false) {
            return true;
        }
        let url = self.read.get(i).cloned().unwrap_or_default();
        let ask = json!({"jsonrpc": "2.0", "id": 1, "method": "eth_chainId", "params": []}).to_string();
        let id = self.post(&url, &ask).ok().and_then(|r| result(&r).ok()).and_then(|v| quantity(&v));
        let ok = id == Some(u128::from(CHAIN_ID));
        if let Some(slot) = self.checked.get_mut(i) {
            *slot = ok;
        }
        ok
    }

    /// One JSON-RPC body to the read nodes, the last one that answered first.
    pub fn ask_raw(&mut self, body: &[u8]) -> Result<Vec<u8>, String> {
        let body = std::str::from_utf8(body).map_err(|_| String::from("the request is not text"))?;
        let (mut last, mut refusal) = (String::from("no node answered"), None);
        for turn in 0..self.read.len() {
            let i = self.at.wrapping_add(turn).checked_rem(self.read.len()).unwrap_or(0);
            if !self.on_chain(i) {
                last = format!("{} is not on Ethereum mainnet or did not answer", host(&self.read, i));
                continue;
            }
            match self.post(&self.read.get(i).cloned().unwrap_or_default(), body) {
                Ok(reply) if refused(&reply) => refusal = refusal.or(Some(reply)),
                Ok(reply) => {
                    self.at = i;
                    self.answered = true;
                    return Ok(reply);
                }
                Err(e) => last = format!("{}: {e}", host(&self.read, i)),
            }
        }
        refusal.ok_or(last)
    }

    /// The result of `method`, or the error the node gave.
    pub fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let body = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).to_string();
        result(&self.ask_raw(body.as_bytes())?)
    }
}

impl Chain for Rpc {
    fn ask(&mut self, body: &[u8]) -> Result<Vec<u8>, String> {
        self.ask_chain(body)
    }
}

fn host(list: &[String], i: usize) -> String {
    list.get(i).cloned().unwrap_or_default()
}

#[cfg(test)]
#[path = "rpc_test.rs"]
mod tests;
