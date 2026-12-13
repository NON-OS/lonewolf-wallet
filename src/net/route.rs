// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! How requests leave: through Tor, or through the Nym mixnet. There is no
//! way out in the clear: without the proxy nothing is sent, and no flag
//! changes that. The one exception never leaves the machine: a node the
//! person runs here, on 127.0.0.1, is asked directly.
//!
//! Tor is reached as SOCKS5 with host names unresolved, so every lookup
//! happens at the exit. Its port is checked to be Tor itself (probe.rs),
//! given as a literal loopback address so the local resolver is never asked,
//! and every node is reached over a circuit of its own: Tor keeps streams
//! with different SOCKS credentials apart, and each node of each run gets
//! fresh random ones. Nym adds mixing and cover traffic against an observer
//! of the whole network, through the SOCKS5 port of a local Nym client.

use std::net::SocketAddr;

use super::probe::{found, Found};

pub const TOR: &str = "127.0.0.1:9050";
const TOR_BROWSER: &str = "127.0.0.1:9150";
pub const NYM: &str = "127.0.0.1:1080";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    /// Tor at this address; `isolation` keys the circuits of this run.
    Tor { at: SocketAddr, isolation: String },
    /// SOCKS5 of a local Nym client at this address.
    Nym { at: SocketAddr },
    /// A node on this machine, asked directly: nothing leaves the machine.
    Local,
}

impl Route {
    /// The route: `Local` for a node on this machine, else Nym when asked,
    /// else Tor at `tor` (default 9050). A proxy that is missing, or a Tor
    /// port where something else answers, sends nothing.
    pub fn chosen(tor: Option<&str>, nym: Option<&str>, local: bool) -> Result<Route, String> {
        if local {
            return Ok(Route::Local);
        }
        if let Some(nym) = nym {
            let at = parse(nym)?;
            if found(at) == Found::Nothing {
                return Err(format!(
                    "No Nym client is listening at {nym}, so nothing was sent.\n\
                     Start nym-socks5-client, or the SOCKS5 mode of NymVPN, and pass --nym=HOST:PORT."
                ));
            }
            return Ok(Route::Nym { at });
        }
        let named = tor.unwrap_or(TOR);
        let at = parse(named)?;
        match found(at) {
            Found::Tor => {}
            Found::Socks => {
                return Err(format!(
                    "The proxy at {named} is not Tor, so nothing was sent.\nPoint --tor at the SOCKS port of Tor."
                ))
            }
            Found::Nothing => return Err(refusal(named)),
        }
        let mut id = [0u8; 16];
        getrandom::getrandom(&mut id).map_err(|e| format!("No randomness for the circuits: {e}"))?;
        Ok(Route::Tor { at, isolation: id.iter().map(|b| format!("{b:02x}")).collect() })
    }

    /// The proxy URL of stream `n`: under Tor, credentials of its own, so
    /// two streams never share a circuit or an exit.
    pub fn proxy(&self, n: usize) -> Option<String> {
        match self {
            Route::Tor { at, isolation } => Some(format!("socks5://lw{isolation}n{n}:x@{at}")),
            Route::Nym { at } => Some(format!("socks5://{at}")),
            Route::Local => None,
        }
    }

    /// The route in a few words, for the bar over a screen.
    pub fn said(&self) -> String {
        match self {
            Route::Tor { at, .. } => format!("tor {at}, a circuit per node"),
            Route::Nym { at } => format!("nym mixnet {at}"),
            Route::Local => String::from("local node, nothing leaves this machine"),
        }
    }
}

/// A proxy address: a literal loopback IPv4 address and port, so no name is
/// looked up and no proxy elsewhere sees the requests.
fn parse(at: &str) -> Result<SocketAddr, String> {
    match at.parse::<SocketAddr>() {
        Ok(a) if a.is_ipv4() && a.ip().is_loopback() => Ok(a),
        Ok(a) if a.is_ipv6() => Err(format!("Give the proxy as 127.0.0.1:PORT; {at} is IPv6, which is not taken.")),
        Ok(_) => Err(format!("The proxy at {at} is not on this machine; a proxy elsewhere sees every request.")),
        Err(_) => Err(format!("Give the proxy as 127.0.0.1:PORT; {at} is not that.")),
    }
}

fn refusal(at: &str) -> String {
    format!(
        "Tor is not running at {at}, so nothing was sent.\n\
         Start the tor service, or Tor Browser and pass --tor {TOR_BROWSER}.\n\
         LØNEWOLF never goes out without Tor or Nym."
    )
}

#[cfg(test)]
#[path = "route_test.rs"]
mod tests;
