// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use serde_json::json;

use crate::net::fake_node::{ok, serve};
use crate::pool::FROM_BLOCK;

/// A node that answers every page of logs with one log of 4.9 MB of data,
/// as big as one answer may be: a run reading it stops at 16 MiB held.
#[test]
fn the_logs_held_stop_at_16_mib() {
    let asked = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&asked);
    let big = format!("0x{}", "ab".repeat(4_900_000));
    let (url, _) = serve(move |ask| {
        Some(ok(
            ask,
            match ask["method"].as_str().unwrap() {
                "eth_chainId" => json!("0x1"),
                "eth_blockNumber" => json!(format!("0x{:x}", FROM_BLOCK.wrapping_add(15_000))),
                _ => {
                    count.fetch_add(1, Ordering::Relaxed);
                    json!([{"address": "0x00", "data": big}])
                }
            },
        ))
    });
    let rpc = crate::net::Rpc::new(&crate::net::Route::Local, Some(&url)).unwrap();
    let gas = crate::tx::gas::Gas { speed: crate::tx::fees::Speed::Normal, cap: 1, wait_for: None };
    let how = crate::tx::send::How { gas, yes: true, replace: false, dir: std::env::temp_dir() };
    let mut c = super::super::Ctx { rpc, home: None, how, _lock: None };
    let r = super::logs(&mut c, json!({"address": "0x00"}), FROM_BLOCK);
    assert!(r.is_err_and(|e| e.contains("16 MiB")));
    assert_eq!(asked.load(Ordering::Relaxed), 2, "the second page passes 16 MiB");
}
