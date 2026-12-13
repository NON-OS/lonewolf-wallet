// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Ethereum accounts of the words, m/44'/60'/0'/0/i, walked with the
//! BIP-32 steps of the NØNOS keyring. Account 0 deposits; account 1 sends
//! and pays for every transfer out of the pool, so the chain does not show
//! the account that deposited as the one that withdraws. Every extended
//! key wipes itself when dropped.

use nonos_hd::bip32::{child_hardened, child_normal, compress_pubkey, master_from_seed, Xprv};
use zeroize::Zeroizing;

/// The account that deposits into the pool.
pub const DEPOSIT: u32 = 0;
/// The account that sends, and pays the gas of, every transfer in the pool.
pub const SETTLE: u32 = 1;

fn normal(parent: &Xprv, index: u32, pubkey: fn(&[u8; 32]) -> Option<[u8; 65]>) -> Option<Xprv> {
    let point = Zeroizing::new(pubkey(&parent.key)?);
    child_normal(parent, &compress_pubkey(&point)?, index)
}

/// The secret of account `index` of `seed`, or none where a step fails.
pub fn account(seed: &[u8; 64], index: u32, pubkey: fn(&[u8; 32]) -> Option<[u8; 65]>) -> Option<Zeroizing<[u8; 32]>> {
    let master = master_from_seed(seed)?;
    let purpose = child_hardened(&master, 44)?;
    let coin = child_hardened(&purpose, 60)?;
    let first = child_hardened(&coin, 0)?;
    let change = normal(&first, 0, pubkey)?;
    let leaf = normal(&change, index, pubkey)?;
    Some(Zeroizing::new(leaf.key))
}
