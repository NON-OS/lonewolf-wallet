// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;

use super::*;

#[test]
fn no_name_is_looked_up_here() {
    assert!(literal_only("127.0.0.1:9050").is_ok());
    assert!(literal_only("[::1]:8545").is_ok());
    assert_eq!(literal_only("localhost:8545").ok().map(|a| a[0].port()), Some(8545));
    assert!(literal_only("ethereum-rpc.publicnode.com:443").is_err());
    assert!(literal_only("localhost.evil.example:443").is_err());
}

/// A SOCKS5 proxy that records what one connection asks: the user, the
/// address type and the address. Nothing is relayed.
fn recorder(tx: mpsc::Sender<(String, u8, String)>) -> SocketAddr {
    let l = TcpListener::bind("127.0.0.1:0").ok();
    let at = l.as_ref().and_then(|l| l.local_addr().ok()).unwrap_or_else(|| SocketAddr::from(([127, 0, 0, 1], 9)));
    std::thread::spawn(move || {
        let Some(l) = l else { return };
        for c in l.incoming().take(2) {
            let Ok(mut c) = c else { continue };
            let mut b = [0u8; 300];
            let _ = c.read(&mut b);
            let _ = c.write_all(&[5, 2]);
            let n = c.read(&mut b).unwrap_or(0);
            let ulen = usize::from(b[1]);
            let user = String::from_utf8_lossy(b.get(2..2 + ulen).unwrap_or_default()).to_string();
            assert!(n > ulen);
            let _ = c.write_all(&[1, 0]);
            let n = c.read(&mut b).unwrap_or(0);
            let name = String::from_utf8_lossy(b.get(5..n.saturating_sub(2)).unwrap_or_default()).to_string();
            let _ = tx.send((user, b[3], name));
        }
    });
    at
}

#[test]
fn through_tor_the_name_goes_unresolved_and_each_node_has_its_circuit() {
    let (tx, rx) = mpsc::channel();
    let route = Route::Tor { at: recorder(tx), isolation: String::from("feed") };
    for n in 0..2 {
        if let Ok(a) = agent(&route, n, false) {
            let _ = a.post("https://ethereum-rpc.publicnode.com/").send_string("{}").is_ok();
        }
    }
    let first = rx.recv_timeout(std::time::Duration::from_secs(5)).ok();
    let second = rx.recv_timeout(std::time::Duration::from_secs(5)).ok();
    for got in [&first, &second] {
        let (_, kind, name) = got.clone().unwrap_or_default();
        assert_eq!((kind, name.as_str()), (3, "ethereum-rpc.publicnode.com"));
    }
    assert_ne!(first.map(|g| g.0), second.map(|g| g.0));
}
