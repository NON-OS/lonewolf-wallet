// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A JSON-RPC node on this machine for tests, one request a connection.
//! `answer` gives the whole reply to each request, or none to hold the
//! request unanswered; each held request is told on the channel returned.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::mpsc::{channel, Receiver};

use serde_json::{json, Value};

use super::Rpc;

/// A reply that carries `result`, under the id of `ask`.
pub fn ok(ask: &Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": ask["id"], "result": result})
}

/// The URL of a node that answers with `answer`, and the channel that
/// tells of each request held.
pub fn serve(mut answer: impl FnMut(&Value) -> Option<Value> + Send + 'static) -> (String, Receiver<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let (tell, held) = channel();
    std::thread::spawn(move || {
        let mut kept = Vec::new();
        for stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(stream);
            let (mut line, mut length) = (String::new(), 0usize);
            while reader.read_line(&mut line).is_ok_and(|n| n > 2) {
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = v.trim().parse().unwrap();
                }
                line.clear();
            }
            let mut body = vec![0u8; length];
            reader.read_exact(&mut body).unwrap();
            let ask: Value = serde_json::from_slice(&body).unwrap();
            let mut stream = reader.into_inner();
            let Some(reply) = answer(&ask) else {
                kept.push(stream);
                let _ = tell.send(());
                continue;
            };
            let text = reply.to_string();
            let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", text.len());
            let _ = stream.write_all(format!("{head}{text}").as_bytes());
        }
    });
    (url, held)
}

impl Rpc {
    /// The nodes of a run on this machine: `first`, asked first, and `second`.
    pub fn local_pair(first: &str, second: &str) -> Rpc {
        let mut rpc = Rpc::new(&super::Route::Local, Some(first)).unwrap();
        rpc.read.push(second.to_string());
        rpc.checked.push(false);
        rpc.agents.push((second.to_string(), super::agent::agent(&super::Route::Local, 99, true).unwrap()));
        rpc
    }
}
