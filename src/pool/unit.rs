// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The step of an asset, the base units in one unit of the pool, from the
//! published rule and the decimals this program knows, never from a node
//! alone. A node that says another step is refused: with a smaller step a
//! payment out would move more than the person asked for.

use shielded_pool_core::pool::{unit_for, UNIT};

use super::asset::{is_eth, Asset};
use super::POOL;
use crate::net::Rpc;

/// The step of a known asset by the rule of the pool.
pub fn expected(a: &Asset) -> Option<u128> {
    if is_eth(a) {
        Some(UNIT)
    } else {
        unit_for(Some(a.decimals))
    }
}

/// The step of `a`, held to the rule: refused when the node says otherwise.
pub fn checked(rpc: &mut Rpc, a: &Asset) -> Result<u128, String> {
    let want = expected(a).ok_or_else(|| format!("The pool takes no {}.", a.name))?;
    let said = shield_pool_wallet::unit(rpc, &POOL, &a.address).map_err(|e| e.to_string())?;
    if said != want {
        return Err(format!(
            "The node says one {} step is {said} base units; the pool rule says {want}. Nothing was signed.",
            a.name
        ));
    }
    Ok(want)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pool::asset::{ETH, NOX, USDC};

    #[test]
    fn the_steps_follow_the_rule_of_the_pool() {
        assert_eq!(expected(&ETH), Some(1_000_000_000));
        assert_eq!(expected(&NOX), Some(1_000_000_000));
        assert_eq!(expected(&USDC), Some(1_000));
    }
}
