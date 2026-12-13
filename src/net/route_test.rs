// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn a_local_node_has_no_proxy_and_says_so() {
    assert_eq!(Route::Local.proxy(0), None);
    assert!(Route::Local.said().contains("nothing leaves"));
    assert_eq!(Route::chosen(None, None, true), Ok(Route::Local));
}

#[test]
fn every_tor_stream_has_credentials_of_its_own() {
    let at = SocketAddr::from(([127, 0, 0, 1], 9050));
    let tor = Route::Tor { at, isolation: String::from("ab12") };
    assert_eq!(tor.proxy(0).as_deref(), Some("socks5://lwab12n0:x@127.0.0.1:9050"));
    assert_ne!(tor.proxy(0), tor.proxy(1));
}

#[test]
fn a_proxy_is_a_literal_loopback_address() {
    assert!(parse("10.0.0.1:9050").is_err());
    assert!(parse("localhost:9050").is_err());
    assert!(parse("tor").is_err());
    assert!(parse("[::1]:9050").is_err_and(|why| why.contains("IPv6")));
    assert!(parse("127.0.0.1:9050").is_ok());
}

#[test]
fn no_proxy_listening_sends_nothing() {
    let shut = std::net::TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr());
    let at = shut.map(|a| a.to_string()).unwrap_or_default();
    assert!(Route::chosen(Some(&at), None, false).is_err_and(|why| why.contains("nothing was sent")));
    assert!(Route::chosen(None, Some(&at), false).is_err_and(|why| why.contains("nothing was sent")));
    assert!(Route::chosen(None, Some("10.0.0.1:1080"), false).is_err());
}

#[test]
fn nym_is_a_plain_local_socks5() {
    let nym = Route::Nym { at: SocketAddr::from(([127, 0, 0, 1], 1080)) };
    assert_eq!(nym.proxy(3).as_deref(), Some("socks5://127.0.0.1:1080"));
    assert!(nym.said().contains("nym"));
}
