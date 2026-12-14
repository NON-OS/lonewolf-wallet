// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The title of each screen on the chain.

use crate::cli::Command;

/// The title of a screen on the chain, and what it does.
pub fn titled(command: &Command) -> (&'static str, &'static str) {
    match command {
        Command::Balance => ("BALANCE", "what this wallet holds, in the open and in the pool"),
        Command::Deposit { .. } => ("DEPOSIT", "from the Ethereum account into the pool"),
        Command::Send { .. } => ("SEND", "a private payment inside the pool"),
        Command::Withdraw { .. } => ("WITHDRAW", "out of the pool, to an Ethereum account"),
        Command::Claim { .. } => ("CLAIM", "a payout the pool holds for an account that refused it"),
        Command::Insert => ("INSERT", "pending notes into the tree, so they can be spent"),
        Command::Status => ("STATUS", "the pool on chain, its code checked"),
        Command::Notes => ("NOTES", "each note in the tree and the nullifier that spends it"),
        Command::Explore { .. } => ("EXPLORER", "blocks, transactions, addresses and the pool"),
        _ => ("LØNEWOLF", "the NØNOS shielded pool"),
    }
}
