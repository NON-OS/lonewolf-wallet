// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! JSON-RPC to the nodes of the route. A node is asked its chain id before
//! anything else is read from it, and one that refuses a request (an error
//! and no result, such as a log range past its plan) hands it to the next.

use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::json;

use super::agent::agent;
use super::hosts::{checked_url, is_local, is_onion, CHAIN_ID, READ, SEND};
use super::reply::{quantity, refused, result};
use super::route::Route;

/// The next stream number: every set of agents of a run gets numbers of its
/// own, so under Tor no two sets share a circuit.
static STREAMS: AtomicUsize = AtomicUsize::new(0);

pub struct Rpc {
    /// Each node with the agent that reaches it, a circuit of its own.
    pub(super) agents: Vec<(String, ureq::Agent)>,
    pub(super) read: Vec<String>,
    pub(super) send: Vec<String>,
    /// The node that answered last, asked first next time.
    pub(super) at: usize,
    /// Nodes found on the right chain.
    pub(super) checked: Vec<bool>,
    /// Whether any node has answered yet.
    pub(super) answered: bool,
    /// The route and the node named, to open the same nodes over fresh circuits.
    pub(super) route: Route,
    pub(super) own: Option<String>,
    /// Why a second node refused what the first gave the core, if it did.
    pub(super) disagreed: Option<String>,
}

impl Rpc {
    /// The nodes of `route`: `own` alone when the person names a node, else
    /// the public nodes of mainnet. A node on this machine is the only one
    /// asked without Tor or Nym; an onion only through Tor. A signed
    /// transaction goes to the private relays over the route, also with a
    /// node of your own, unless that node runs on this machine.
    pub fn new(route: &Route, own: Option<&str>) -> Result<Rpc, String> {
        if matches!(route, Route::Local) != own.is_some_and(is_local) {
            return Err(String::from("Only a node on this machine is asked without Tor or Nym."));
        }
        if own.is_some_and(is_onion) && !matches!(route, Route::Tor { .. }) {
            return Err(String::from("An .onion node is reached only through Tor; drop --nym."));
        }
        let (read, send) = match own {
            Some(url) if matches!(route, Route::Local) => (vec![checked_url(url)?], vec![checked_url(url)?]),
            Some(url) => (vec![checked_url(url)?], SEND.map(String::from).to_vec()),
            None => (READ.map(String::from).to_vec(), SEND.map(String::from).to_vec()),
        };
        let base = STREAMS.fetch_add(read.len().saturating_add(send.len()), Ordering::Relaxed);
        let mut agents: Vec<(String, ureq::Agent)> = Vec::new();
        for url in read.iter().chain(&send) {
            if agents.iter().all(|(u, _)| u != url) {
                agents.push((url.clone(), agent(route, base.saturating_add(agents.len()), own.is_some())?));
            }
        }
        let checked = vec![false; read.len()];
        let (route, own) = (route.clone(), own.map(String::from));
        Ok(Rpc { agents, read, send, at: 0, checked, answered: false, route, own, disagreed: None })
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

    /// One JSON-RPC body to the read nodes, the last one that answered
    /// first; a round every node refuses is asked again, as `patient` does.
    pub fn ask_raw(&mut self, body: &[u8]) -> Result<Vec<u8>, String> {
        let body = std::str::from_utf8(body).map_err(|_| String::from("the request is not text"))?;
        super::patient::patient(|| self.round(body))
    }

    fn round(&mut self, body: &str) -> Result<Vec<u8>, String> {
        let (mut last, mut refusal) = (String::from("no node answered"), None);
        for turn in 0..self.read.len() {
            let i = self.at.wrapping_add(turn).checked_rem(self.read.len()).unwrap_or(0);
            let url = self.read.get(i).cloned().unwrap_or_default();
            if !self.on_chain(i) {
                last = format!("{url} is not on Ethereum mainnet or did not answer");
                continue;
            }
            match self.post(&url, body) {
                Ok(reply) if refused(&reply) => refusal = refusal.or(Some(reply)),
                Ok(reply) => {
                    self.at = i;
                    self.answered = true;
                    return Ok(reply);
                }
                Err(e) => last = format!("{url}: {e}"),
            }
        }
        refusal.ok_or(last)
    }
}

#[cfg(test)]
#[path = "rpc_test.rs"]
mod tests;
