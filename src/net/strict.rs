// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A reply of a node written back in one strict shape before the wallet
//! core reads it. The core finds a field by scanning bytes for its key; the
//! checks here read parsed JSON. A reply both read the same way leaves no
//! room between them for a hidden field.
//!
//! The top holds only `jsonrpc`, the `id` of the request and then `result`
//! or `error`, `result` last, so no key follows it. A log keeps only the
//! fields of a log, each of its own type; any other key, and so any object
//! hidden inside a log, is dropped. In every other object the plain values
//! are written before the nested ones, so a scan for a plain field meets
//! the field of that object before any nested one.

use serde_json::{Map, Value};

const GARBLED: &str = "A node answered in a shape no node gives. Nothing was shown or signed; run it again.";

/// The fields of a log, each a hex string; `topics` and `removed` apart.
const LOG: [&str; 7] =
    ["address", "blockHash", "blockNumber", "data", "logIndex", "transactionHash", "transactionIndex"];

/// `reply` to `body`, written back strict, or refused.
pub fn strict(body: &[u8], reply: &[u8]) -> Result<Vec<u8>, String> {
    let ask: Value = serde_json::from_slice(body).map_err(|_| String::from("the request is not JSON"))?;
    let v: Value = serde_json::from_slice(reply).map_err(|_| String::from(GARBLED))?;
    let top = v.as_object().ok_or(GARBLED)?;
    let id = top.get("id").and_then(Value::as_u64).ok_or(GARBLED)?;
    if ask.get("id").and_then(Value::as_u64) != Some(id) {
        return Err(String::from(GARBLED));
    }
    let mut out = format!(r#"{{"jsonrpc":"2.0","id":{id},"#);
    match (top.get("result"), top.get("error")) {
        (Some(r), _) if ask.get("method").and_then(Value::as_str) == Some("eth_getLogs") => {
            out.push_str(r#""result":"#);
            write(&page(r)?, &mut out);
        }
        (Some(r), _) => {
            out.push_str(r#""result":"#);
            write(r, &mut out);
        }
        (None, Some(e)) => {
            let code = e.get("code").and_then(Value::as_i64).unwrap_or(0);
            let said = e.get("message").and_then(Value::as_str).unwrap_or("an error");
            out.push_str(&format!(r#""error":{{"code":{code},"message":{}}}"#, Value::from(said)));
        }
        (None, None) => return Err(String::from(GARBLED)),
    }
    out.push('}');
    Ok(out.into_bytes())
}

/// A page of logs with each log cut to the fields of a log.
fn page(r: &Value) -> Result<Value, String> {
    let logs = r.as_array().ok_or(GARBLED)?;
    logs.iter().map(log).collect::<Option<Vec<Value>>>().map(Value::Array).ok_or_else(|| String::from(GARBLED))
}

fn log(v: &Value) -> Option<Value> {
    let o = v.as_object()?;
    let mut kept = Map::new();
    for k in LOG {
        if let Some(x) = o.get(k) {
            kept.insert(k.into(), Value::String(x.as_str()?.into()));
        }
    }
    let topics: Option<Vec<Value>> =
        o.get("topics")?.as_array()?.iter().map(|t| t.as_str().map(|s| Value::String(s.into()))).collect();
    kept.insert("topics".into(), Value::Array(topics?));
    if let Some(x) = o.get("removed") {
        kept.insert("removed".into(), Value::Bool(x.as_bool()?));
    }
    Some(Value::Object(kept))
}

/// `v` written compact, the plain values of each object before its nested ones.
fn write(v: &Value, out: &mut String) {
    match v {
        Value::Array(a) => {
            out.push('[');
            for (n, x) in a.iter().enumerate() {
                if n > 0 {
                    out.push(',');
                }
                write(x, out);
            }
            out.push(']');
        }
        Value::Object(o) => {
            let nested = |x: &Value| x.is_array() || x.is_object();
            let plain = o.iter().filter(|(_, x)| !nested(x));
            out.push('{');
            for (n, (k, x)) in plain.chain(o.iter().filter(|(_, x)| nested(x))).enumerate() {
                if n > 0 {
                    out.push(',');
                }
                out.push_str(&Value::from(k.as_str()).to_string());
                out.push(':');
                write(x, out);
            }
            out.push('}');
        }
        plain => out.push_str(&plain.to_string()),
    }
}

#[cfg(test)]
#[path = "strict_test.rs"]
mod tests;
