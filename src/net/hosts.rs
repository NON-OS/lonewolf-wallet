// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The public nodes of Ethereum mainnet, asked in turn. Each answered,
//! over Tor, 4 of 4 fresh circuits for the chain id, the head and
//! `eth_getLogs` of the pool over 10,000 blocks, without a key, on
//! 2026-12-14; 17 other public nodes answered none. A transaction goes to
//! a private relay, so it waits in no public mempool before it is mined.

pub const READ: [&str; 2] = ["https://ethereum-rpc.publicnode.com", "https://rpc.mevblocker.io"];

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

/// Whether `url` seems to carry an API key: a long run of letters and
/// digits in its path or query, or a query named like a key or a token.
/// Such a key names its owner to the node with every request.
pub fn keyed(url: &str) -> bool {
    let rest = url.split_once("://").map_or("", |(_, r)| r);
    let tail = rest.find(['/', '?']).and_then(|i| rest.get(i..)).unwrap_or("");
    let lower = tail.to_ascii_lowercase();
    let named = ["key", "token", "secret", "auth"].iter().any(|k| lower.contains(k));
    let long = tail.split(['/', '?', '&', '=', '#']).any(|part| {
        part.len() >= 16
            && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            && part.bytes().any(|b| b.is_ascii_digit())
    });
    named || long
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_key_in_a_node_url_is_seen() {
        assert!(super::keyed("https://eth-mainnet.example.io/v2/a1B2c3D4e5F6g7H8i9J0"));
        assert!(super::keyed("https://node.example/rpc?apikey=x"));
        assert!(!super::keyed("https://node.example/rpc"));
        assert!(!super::keyed("http://127.0.0.1:8545"));
    }
}
