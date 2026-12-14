// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::net::hosts::checked_url;
use crate::net::reply::{quantity, refused, result};
use serde_json::Value;

#[test]
fn an_error_alone_hands_over_and_any_result_is_kept() {
    assert!(refused(br#"{"id":1,"error":{"code":-32600,"message":"up to a 10 block range"}}"#));
    assert!(!refused(br#"{"id":1,"result":[]}"#));
    assert!(!refused(b""));
}

#[test]
fn a_result_is_read_and_an_error_says_why() {
    assert_eq!(result(br#"{"result":"0x1"}"#), Ok(Value::from("0x1")));
    assert_eq!(result(br#"{"error":{"message":"nonce too low"}}"#), Err(String::from("the node said: nonce too low")));
    assert!(result(b"<html>").is_err());
}

#[test]
fn quantities_are_hex_with_a_prefix() {
    assert_eq!(quantity(&Value::from("0x1a")), Some(26));
    assert_eq!(quantity(&Value::from("1a")), None);
    assert_eq!(quantity(&Value::from(26)), None);
}

#[test]
fn a_node_is_https_or_on_this_machine() {
    assert!(checked_url("https://node.example").is_ok());
    assert!(checked_url("http://127.0.0.1:8545").is_ok());
    assert!(checked_url("http://node.example").is_err());
    assert!(checked_url("http://127.0.0.1.evil.example").is_err());
    assert!(checked_url("http://localhost@evil.example").is_err());
    assert!(checked_url("http://user:pw@127.0.0.1:8545").is_err());
    assert!(checked_url("http://[::1]:8545").is_ok());
    assert!(checked_url("http://abcdef.onion/").is_ok());
    assert!(checked_url("https://node.example/\x1b[2J").is_err());
}

#[test]
fn an_own_node_reads_and_the_relays_send() {
    use crate::net::hosts::SEND;
    use crate::net::{Route, Rpc};
    let tor = Route::Tor { at: ([127, 0, 0, 1], 9050).into(), isolation: String::from("ab") };
    let own = Rpc::new(&tor, Some("https://node.example")).map_err(|e| e.to_string());
    assert_eq!(own.as_ref().map(|r| r.send.clone()), Ok(SEND.map(String::from).to_vec()));
    assert_eq!(own.as_ref().map(|r| r.read.clone()), Ok(vec![String::from("https://node.example")]));
    let local = Rpc::new(&Route::Local, Some("http://127.0.0.1:8545")).map(|r| r.send);
    assert_eq!(local, Ok(vec![String::from("http://127.0.0.1:8545")]));
}

#[test]
fn the_account_and_the_settle_account_go_first_to_two_nodes() {
    let at: std::net::SocketAddr = "127.0.0.1:9050".parse().unwrap();
    let rpc = crate::net::Rpc::new(&crate::net::Route::Tor { at, isolation: String::from("t") }, None).unwrap();
    let (one, two) = (rpc.apart_by(1).unwrap(), rpc.apart_by(2).unwrap());
    assert_ne!(one.read[one.at], two.read[two.at]);
}

#[test]
fn a_named_node_alone_is_known_as_alone_and_the_default_route_is_not() {
    use crate::net::{Route, Rpc};
    let at = "127.0.0.1:9050".parse().unwrap();
    let tor = Route::Tor { at, isolation: String::from("t") };
    assert!(Rpc::new(&tor, Some("https://node.example")).unwrap().alone());
    assert!(!Rpc::new(&tor, None).unwrap().alone());
    assert!(!Rpc::local_pair("http://127.0.0.1:1", "http://127.0.0.1:2").alone());
}
