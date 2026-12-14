// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The pool on Ethereum mainnet, the assets it is used with, amounts read
//! exactly, and the checks every call passes before it is signed.

pub mod amount;
pub mod anchor;
pub mod asset;
pub mod check;
#[cfg(test)]
mod forged_node;
#[cfg(test)]
mod forged_test;
#[cfg(test)]
mod lag_test;
pub mod multicall;
pub mod unit;

/// The pool, deployed from NON-OS/shielded-pool commit 41fa982 (tag v1.0.0),
/// the T2 proof set.
pub const POOL: [u8; 20] = [
    0x5a, 0x9f, 0x82, 0x58, 0x04, 0x7e, 0x7a, 0x32, 0x8a, 0x11, 0xb3, 0x24, 0xf7, 0xb8, 0xf9, 0x90, 0xfc, 0x62, 0x49,
    0xdf,
];
/// The block of the first deployment transaction: where a read starts.
pub const FROM_BLOCK: u64 = 26_623_074;
/// keccak-256 of the runtime code at `POOL`, read at a finalized block
/// after the deployment was checked against its source.
pub const CODEHASH: &str = "0x98dec5f49dbffff52139d9c22261f17bfa91c7b69c701896e317bb61d6098ead";
