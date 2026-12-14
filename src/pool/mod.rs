// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The pool on Ethereum mainnet, the assets it is used with, amounts read
//! exactly, and the checks every call passes before it is signed.

pub mod amount;
pub mod anchor;
pub mod asset;
pub mod check;
#[cfg(test)]
mod forged_at;
#[cfg(test)]
mod forged_node;
#[cfg(test)]
mod forged_test;
#[cfg(test)]
mod lag_test;
pub mod multicall;
#[cfg(test)]
mod nullifier_test;
#[cfg(test)]
mod smuggle_spend_test;
#[cfg(test)]
mod smuggle_test;
pub mod unit;

/// The pool, deployed from NON-OS/shielded-pool commit 714ac3c (source
/// record cbbec04), the T2 proof set.
pub const POOL: [u8; 20] = [
    0xaf, 0xd3, 0x2f, 0x7b, 0x0e, 0x40, 0x84, 0x42, 0x57, 0x85, 0x34, 0x73, 0x60, 0x2f, 0x8c, 0xb6, 0x57, 0x0e, 0x21,
    0xe2,
];
/// The block of the first deployment transaction: where a read starts.
pub const FROM_BLOCK: u64 = 26_627_829;
/// keccak-256 of the runtime code at `POOL`, read at a finalized block
/// after the deployment was checked against its source.
pub const CODEHASH: &str = "0xc02f623fcf36bf36df1e2dc010e27ac8605bbe9242e35564816f2f90d49a4480";
