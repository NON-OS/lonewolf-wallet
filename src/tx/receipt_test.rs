// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_json::{json, Value};

use crate::net::fake_node::{ok, serve};
use crate::net::Rpc;
use crate::tx::pending::{self, Marker};

const HASH: &str = "0xabababababababababababababababababababababababababababababababab";

/// A node that counts 8 transactions of the account, past nonce 7, and
/// gives `receipt` for the transaction.
fn node(receipt: Value) -> String {
    serve(move |ask| {
        Some(ok(
            ask,
            match ask["method"].as_str().unwrap() {
                "eth_chainId" => json!("0x1"),
                "eth_getTransactionCount" => json!("0x8"),
                _ => receipt.clone(),
            },
        ))
    })
    .0
}

fn followed(first: &str, second: &str, name: &str) -> (Result<Value, String>, Option<Marker>) {
    let dir = std::env::temp_dir().join(format!("lw-receipt-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let marker = Marker { hash: HASH.into(), nonce: 7, tip: 1, max_fee: 2, what: "X".into(), before: vec![] };
    pending::write(&dir, &[9; 20], &marker).unwrap();
    let r = super::follow(&mut Rpc::local_pair(first, second), HASH, &[9; 20], 7, &dir);
    let left = pending::read(&dir, &[9; 20]).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    (r, left)
}

#[test]
fn one_node_alone_cannot_call_a_landed_transaction_dropped() {
    let landed = json!({"transactionHash": HASH, "blockHash": HASH, "status": "0x1", "blockNumber": "0x10",
                        "gasUsed": "0x5208"});
    let (r, left) = followed(&node(Value::Null), &node(landed), "lie");
    assert!(r.is_err_and(|e| e.contains("Whether it landed is unknown")));
    assert_eq!(left.map(|m| m.hash), Some(String::from(HASH)), "the marker stays");
}

#[test]
fn two_nodes_that_agree_it_was_dropped_clear_the_marker() {
    let (r, left) = followed(&node(Value::Null), &node(Value::Null), "dropped");
    assert!(r.is_err_and(|e| e.starts_with("Replaced or dropped")));
    assert_eq!(left, None);
}
