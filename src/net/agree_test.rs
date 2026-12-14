// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_json::{json, Value};

use super::{counts, digest};

fn log(block: u64, index: u64, data: &str) -> Value {
    json!({"address": "0xaFd32F7b0E40844257853473602F8Cb6570E21E2", "topics": ["0xAB", "0x01"], "data": data,
           "blockNumber": format!("0x{block:x}"), "logIndex": format!("0x{index:x}"),
           "transactionHash": "0x07", "blockHash": "0x99", "removed": false})
}

#[test]
fn the_digest_holds_every_byte_of_the_logs_in_chain_order() {
    let page = json!([log(10, 0, "0xaa"), log(10, 1, "0xbb"), log(11, 0, "0xcc")]);
    let d = digest(&page);
    assert!(d.is_some());
    // Letter case and fields the core does not read change nothing.
    let mut other = page.clone();
    other[0]["address"] = json!("0xafd32f7b0e40844257853473602f8cb6570e21e2");
    other[1]["blockHash"] = json!("0x98");
    assert_eq!(digest(&other), d);
    // A byte of data, a topic, a log more or less, all change it.
    let mut changed = page.clone();
    changed[1]["data"] = json!("0xbc");
    assert_ne!(digest(&changed), d);
    changed = page.clone();
    changed[2]["topics"][1] = json!("0x02");
    assert_ne!(digest(&changed), d);
    assert_ne!(digest(&json!([log(10, 0, "0xaa"), log(10, 1, "0xbb")])), d);
    // A removed log is left out, as the core leaves it out.
    let mut removed = page.as_array().unwrap().clone();
    removed.push(json!({"removed": true}));
    assert_eq!(digest(&Value::from(removed)), d);
    // Out of chain order, repeated or garbled: no digest.
    assert_eq!(digest(&json!([log(10, 1, "0xbb"), log(10, 0, "0xaa")])), None);
    assert_eq!(digest(&json!([log(10, 0, "0xaa"), log(10, 0, "0xaa")])), None);
    assert_eq!(digest(&json!([{"data": "0xaa"}])), None);
    assert_eq!(digest(&json!({})), None);
}

#[test]
fn only_the_counts_of_the_pool_are_asked_twice() {
    let call = |to: &str, data: &str| json!({"method": "eth_call", "params": [{"to": to, "data": data}, "latest"]});
    let pool = "0xafd32f7b0e40844257853473602f8cb6570e21e2";
    assert!(counts(&call(pool, "0x06661abd")));
    assert!(counts(&call(pool, "0x13d8c840")));
    assert!(!counts(&call(pool, "0x9f0c31010000")));
    assert!(!counts(&call("0x0000000000000000000000000000000000000001", "0x06661abd")));
}
