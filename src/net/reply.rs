// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What a node answers, read strictly: a result, or the error it gave.

use serde_json::Value;

/// A reply that is only a JSON-RPC error.
pub fn refused(reply: &[u8]) -> bool {
    let has = |key: &[u8]| reply.windows(key.len()).any(|w| w == key);
    has(b"\"error\"") && !has(b"\"result\"")
}

/// The `result` of a reply, or its error message.
pub fn result(reply: &[u8]) -> Result<Value, String> {
    let v: Value = serde_json::from_slice(reply).map_err(|_| String::from("the node answered no JSON"))?;
    if let Some(e) = v.get("error") {
        let said = e.get("message").and_then(Value::as_str).unwrap_or("an error");
        return Err(format!("the node said: {}", crate::ui::text::clean(said)));
    }
    v.get("result").cloned().ok_or_else(|| String::from("the node answered no result"))
}

/// A JSON-RPC quantity, `0x` and hex digits.
pub fn quantity(v: &Value) -> Option<u128> {
    u128::from_str_radix(v.as_str()?.strip_prefix("0x")?, 16).ok()
}
