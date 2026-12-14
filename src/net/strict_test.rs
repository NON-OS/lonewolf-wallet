// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_json::{json, Value};

use super::strict;

const LOGS: &str = r#"{"jsonrpc":"2.0","id":7,"method":"eth_getLogs","params":[{}]}"#;
const CALL: &str = r#"{"jsonrpc":"2.0","id":3,"method":"eth_call","params":[{},"latest"]}"#;

fn text(body: &str, reply: Value) -> Result<String, String> {
    strict(body.as_bytes(), reply.to_string().as_bytes()).map(|b| String::from_utf8(b).unwrap())
}

#[test]
fn a_field_hidden_in_a_log_is_dropped() {
    let log = json!({"a": {"data": "0xbad", "removed": true}, "address": "0x01", "blockNumber": "0x2",
                     "data": "0x00", "logIndex": "0x0", "topics": ["0x03"], "transactionHash": "0x04"});
    let out = text(LOGS, json!({"jsonrpc": "2.0", "id": 7, "result": [log]})).unwrap();
    assert!(!out.contains("bad") && !out.contains("removed"), "{out}");
    assert!(out.contains(r#""data":"0x00""#));
}

#[test]
fn a_log_field_of_the_wrong_type_is_refused() {
    let log = json!({"address": "0x01", "data": {"x": "0x00"}, "topics": []});
    assert!(text(LOGS, json!({"id": 7, "result": [log]})).is_err());
    let log = json!({"address": "0x01", "data": "0x00", "topics": [], "removed": "true"});
    assert!(text(LOGS, json!({"id": 7, "result": [log]})).is_err());
}

#[test]
fn an_id_that_is_no_number_of_the_request_is_refused() {
    assert!(text(CALL, json!({"id": {"result": "0x05"}, "result": "0x09"})).is_err());
    assert!(text(CALL, json!({"id": 4, "result": "0x09"})).is_err());
    assert_eq!(text(CALL, json!({"id": 3, "result": "0x09"})).unwrap(), r#"{"jsonrpc":"2.0","id":3,"result":"0x09"}"#);
}

#[test]
fn nothing_follows_the_result_and_other_keys_are_dropped() {
    let out = text(CALL, json!({"id": 3, "result": "0x09", "zzz": {"result": "0x01"}})).unwrap();
    assert_eq!(out, r#"{"jsonrpc":"2.0","id":3,"result":"0x09"}"#);
}

#[test]
fn plain_values_come_before_nested_ones() {
    let out = text(CALL, json!({"id": 3, "result": {"a": {"status": "0x0"}, "status": "0x1"}})).unwrap();
    assert!(out.find(r#""status":"0x1""#).unwrap() < out.find(r#""status":"0x0""#).unwrap(), "{out}");
}

#[test]
fn an_error_is_kept_as_an_error() {
    let out =
        text(CALL, json!({"id": 3, "error": {"code": -32000, "message": "range", "x": {"result": "0x1"}}})).unwrap();
    assert_eq!(out, r#"{"jsonrpc":"2.0","id":3,"error":{"code":-32000,"message":"range"}}"#);
    assert!(text(CALL, json!({"id": 3})).is_err());
}
