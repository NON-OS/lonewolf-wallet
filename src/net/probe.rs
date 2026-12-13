// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What answers at a proxy port, asked before anything is sent through it.
//! Tor is told from any other SOCKS5 proxy by an extension only Tor has:
//! RESOLVE (command 0xF0). Asked for a literal address, Tor answers it at
//! once, without the network; a plain SOCKS5 proxy, such as an SSH tunnel,
//! refuses the command, so it is never taken for Tor.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Found {
    /// Nothing listens, or it does not speak SOCKS5.
    Nothing,
    /// A SOCKS5 proxy that is not Tor.
    Socks,
    Tor,
}

fn open(at: SocketAddr) -> Option<TcpStream> {
    let s = TcpStream::connect_timeout(&at, Duration::from_secs(3)).ok()?;
    let wait = Some(Duration::from_secs(5));
    (s.set_read_timeout(wait).is_ok() && s.set_write_timeout(wait).is_ok()).then_some(s)
}

/// The SOCKS5 greeting with a username, as the isolation credentials need.
fn greet(s: &mut TcpStream) -> Option<()> {
    let mut reply = [0u8; 2];
    s.write_all(&[5, 2, 0, 2]).ok()?;
    s.read_exact(&mut reply).ok()?;
    match reply {
        [5, 0] => Some(()),
        [5, 2] => {
            s.write_all(&[1, 7, b'l', b'w', b'p', b'r', b'o', b'b', b'e', 1, b'x']).ok()?;
            s.read_exact(&mut reply).ok()?;
            (reply == [1, 0]).then_some(())
        }
        _ => None,
    }
}

/// What listens at `at`.
pub fn found(at: SocketAddr) -> Found {
    let Some(mut s) = open(at) else { return Found::Nothing };
    if greet(&mut s).is_none() {
        return Found::Nothing;
    }
    let ask = [5, 0xF0, 0, 3, 9, b'1', b'2', b'7', b'.', b'0', b'.', b'0', b'.', b'1', 0, 0];
    let mut reply = [0u8; 10];
    let tor =
        s.write_all(&ask).is_ok() && s.read_exact(&mut reply).is_ok() && reply == [5, 0, 0, 1, 127, 0, 0, 1, 0, 0];
    if tor {
        Found::Tor
    } else {
        Found::Socks
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    fn listener(answer: &'static [u8]) -> SocketAddr {
        let l = TcpListener::bind("127.0.0.1:0").ok();
        let at = l.as_ref().and_then(|l| l.local_addr().ok()).unwrap_or_else(|| SocketAddr::from(([127, 0, 0, 1], 9)));
        std::thread::spawn(move || {
            if let Some(Ok((mut s, _))) = l.map(|l| l.accept()) {
                let mut buf = [0u8; 64];
                let _ = s.read(&mut buf);
                let _ = s.write_all(answer);
                let _ = s.read(&mut buf);
            }
        });
        at
    }

    #[test]
    fn only_tor_answers_its_own_extension() {
        assert_eq!(found(listener(b"HTTP/1.1 400 Bad Request\r\n")), Found::Nothing);
        assert_eq!(found(listener(&[5, 0, 5, 7, 0, 1, 0, 0, 0, 0, 0, 0])), Found::Socks);
        assert_eq!(found(listener(&[5, 0, 5, 0, 0, 1, 127, 0, 0, 1, 0, 0])), Found::Tor);
        let shut = TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr());
        assert_eq!(shut.map(found).ok(), Some(Found::Nothing));
    }
}
