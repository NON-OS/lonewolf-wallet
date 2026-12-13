// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The public nodes of Ethereum mainnet, asked in turn. Each serves
//! `eth_getLogs` over 10,000 blocks without a key, read on 2026-12-13 for
//! the pool from block 26,623,074 to the head. A transaction goes to a
//! private relay, so it waits in no public mempool before it is mined.

pub const READ: [&str; 3] =
    ["https://ethereum-rpc.publicnode.com", "https://1.rpc.thirdweb.com", "https://mainnet.gateway.tenderly.co"];

pub const SEND: [&str; 2] = ["https://rpc.flashbots.net", "https://rpc.mevblocker.io"];

pub const CHAIN_ID: u64 = 1;

/// The host of a node URL: the name or the bracketed IPv6 address, no port.
fn host_of(url: &str) -> Option<&str> {
    let authority = url.split_once("://")?.1.split(['/', '?', '#']).next()?;
    if authority.contains('@') || authority.is_empty() {
        return None;
    }
    match authority.strip_prefix('[') {
        Some(v6) => v6.split_once(']').map(|(h, _)| h),
        None => authority.split(':').next(),
    }
}

/// Whether the node runs on this machine: exactly 127.0.0.1, localhost or ::1.
pub fn is_local(url: &str) -> bool {
    host_of(url).is_some_and(|h| matches!(h, "127.0.0.1" | "localhost" | "::1"))
}

/// Whether the node is a Tor onion service, reached only through Tor.
pub fn is_onion(url: &str) -> bool {
    host_of(url).is_some_and(|h| h.to_ascii_lowercase().ends_with(".onion"))
}

/// A node the person names: https, or plain http on this machine or at an
/// onion service. No credentials in the URL, nothing that is not printable.
pub fn checked_url(url: &str) -> Result<String, String> {
    let printable = url.chars().all(|c| c.is_ascii_graphic());
    let plain_ok = url.starts_with("http://") && (is_local(url) || is_onion(url));
    if printable && host_of(url).is_some() && (url.starts_with("https://") || plain_ok) {
        Ok(url.to_string())
    } else {
        Err(String::from(
            "A node is https, or plain http at 127.0.0.1, localhost, [::1] or an .onion, with no user:password@ in it.",
        ))
    }
}
