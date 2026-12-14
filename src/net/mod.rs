// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The only way out of the machine: JSON-RPC over HTTPS, through Tor or Nym
//! and never in the clear. A node is trusted to answer and for nothing
//! else: what it answers is held to the pool by the wallet core.

pub mod agent;
mod agree;
#[cfg(test)]
pub mod fake_node;
pub mod hosts;
mod number;
mod patient;
mod probe;
pub mod reply;
pub mod route;
pub mod rpc;
mod second;
mod strict;

pub use route::Route;
pub use rpc::Rpc;
