// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What a fake node holds at the block a request names, as a real node
//! answers it: the logs inside the range asked, and the counts of the pool
//! less the events of later blocks. A count set apart from the logs stays
//! apart by the same amount, so a forged count is still forged.

use serde_json::Value;

use super::forged_node::Pool;
use crate::net::reply::quantity;

fn number(v: &Value) -> Option<u64> {
    quantity(v).and_then(|n| u64::try_from(n).ok())
}

/// The logs of `logs` from `from` to `to` of `filter`, both included.
pub fn within(logs: &[Value], filter: &Value) -> Vec<Value> {
    let (from, to) = (number(&filter["fromBlock"]).unwrap_or(0), number(&filter["toBlock"]).unwrap_or(u64::MAX));
    logs.iter().filter(|l| number(&l["blockNumber"]).is_some_and(|b| (from..=to).contains(&b))).cloned().collect()
}

/// `pool` at block `at` of an eth_call, or as it is for "latest".
pub fn pool_at(pool: &Pool, (pays, transfers): (&[Value], &[Value]), at: &Value) -> Pool {
    let Some(at) = number(at) else { return pool.clone() };
    let later = |l: &[Value]| l.iter().filter(|x| number(&x["blockNumber"]).is_some_and(|b| b > at)).count() as u64;
    Pool {
        tail: pool.tail.saturating_sub(later(pays)),
        count: pool.count.saturating_sub(later(transfers)),
        ..pool.clone()
    }
}
