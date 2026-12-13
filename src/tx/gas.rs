// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The gas a person allows: a speed, a cap no fee may pass, and a base fee
//! worth waiting for. Nothing is signed above the cap.

use std::time::{Duration, Instant};

use super::fees::{self, shown, Fees, Speed};
use crate::net::Rpc;
use crate::ui::{meter, motion, panel};

/// How gas is paid: the speed, the most a unit of gas may cost, and an
/// optional base fee to wait for.
#[derive(Debug, Clone, Copy)]
pub struct Gas {
    pub speed: Speed,
    pub cap: u128,
    pub wait_for: Option<u128>,
}

const WAIT_LIMIT: Duration = Duration::from_secs(2 * 3600);

pub fn priced(rpc: &mut Rpc, gas: &Gas) -> Result<Fees, String> {
    let start = Instant::now();
    let mut tick = 0usize;
    loop {
        let f = fees::now(rpc, gas.speed)?;
        let waiting = gas.wait_for.is_some_and(|w| f.base > w);
        if !waiting {
            meter::clear();
            if f.base.saturating_add(f.tip) > gas.cap {
                return Err(format!(
                    "Gas costs {} now, above the cap of {}. Wait, or raise --max-fee-gwei.",
                    shown(f.base.saturating_add(f.tip)),
                    shown(gas.cap)
                ));
            }
            let max_fee = f.max_fee.min(gas.cap);
            if max_fee < f.base.saturating_mul(5).saturating_div(4).saturating_add(f.tip) {
                panel::warn("The cap leaves little room over the base fee: if the base fee rises, the transaction waits. Raise --max-fee-gwei for room.");
            }
            return Ok(Fees { max_fee, ..f });
        }
        if start.elapsed() > WAIT_LIMIT {
            return Err(String::from("The base fee did not fall to the target in two hours."));
        }
        let note = format!("base fee {} now", shown(f.base));
        meter::spin("waiting for gas", tick, &note);
        motion::wait("waiting for gas", &note, Duration::from_secs(12), &mut tick);
    }
}
