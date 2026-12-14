// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The one secret: 24 recovery words made here, never imported. They open
//! the shielded account (X-Wing, post-quantum, in the pool core) and the
//! Ethereum accounts that pay gas (secp256k1, as Ethereum requires). On disk
//! they exist only sealed in the vault.

pub mod eth;
pub mod guard;
mod path;
pub mod seal;
pub mod vault;
pub mod words;
mod words_read;
