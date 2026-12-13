// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The HTTP agents: one for each node, each on a circuit of its own, so no
//! two nodes can tie their requests together by the exit they came from.
//! No agent looks up a name on this machine: its resolver takes literal
//! addresses and localhost only, and through a proxy the name goes to the
//! proxy unresolved. No redirect is followed, and the agent names no program.

use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

use serde_json::Value;

use super::route::Route;

/// The resolver of every agent: a literal address, or localhost; any other
/// name is refused rather than asked of the local resolver.
pub fn literal_only(netloc: &str) -> io::Result<Vec<SocketAddr>> {
    if let Ok(addr) = netloc.parse::<SocketAddr>() {
        return Ok(vec![addr]);
    }
    match netloc.strip_prefix("localhost:").map(str::parse::<u16>) {
        Some(Ok(port)) => Ok(vec![SocketAddr::from((Ipv4Addr::LOCALHOST, port))]),
        _ => Err(io::Error::other("no name is looked up on this machine")),
    }
}

/// The agent of stream `n` on `route`; https only unless `plain` allows a
/// local or onion node.
pub fn agent(route: &Route, n: usize, plain: bool) -> Result<ureq::Agent, String> {
    let mut builder = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(90))
        .redirects(0)
        .https_only(!plain)
        .user_agent("Mozilla/5.0")
        .resolver(literal_only);
    if let Some(proxy) = route.proxy(n) {
        builder = builder.proxy(ureq::Proxy::new(proxy).map_err(|e| format!("The proxy: {e}"))?);
    }
    Ok(builder.build())
}

/// Asks the Tor Project, through Tor, whether requests leave by a Tor exit:
/// the exit address when they do.
pub fn tor_exit(route: &Route) -> Result<String, String> {
    let reply = agent(route, usize::MAX, false)?
        .get("https://check.torproject.org/api/ip")
        .call()
        .map_err(|e| format!("check.torproject.org did not answer: {}", e.kind()))?;
    let text = reply.into_string().map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&text).map_err(|_| String::from("check.torproject.org answered no JSON"))?;
    let exit = crate::ui::text::clean(v.get("IP").and_then(Value::as_str).unwrap_or("?"));
    match v.get("IsTor").and_then(Value::as_bool) {
        Some(true) => Ok(format!("a Tor exit, {exit}, by check.torproject.org")),
        _ => Err(format!("NOT a Tor exit: check.torproject.org sees {exit}")),
    }
}

#[cfg(test)]
#[path = "agent_test.rs"]
mod tests;
