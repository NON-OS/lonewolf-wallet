// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The command line: global options, then one command.

use std::path::PathBuf;

use clap::builder::styling::{Color, RgbColor, Style, Styles};
use clap::{Parser, Subcommand};

const fn ink(r: u8, g: u8, b: u8) -> Style {
    Style::new().fg_color(Some(Color::Rgb(RgbColor(r, g, b))))
}

const STYLES: Styles = Styles::styled()
    .header(ink(255, 255, 255).bold())
    .usage(ink(255, 255, 255).bold())
    .literal(ink(238, 238, 238).bold())
    .placeholder(ink(132, 132, 132))
    .valid(ink(238, 238, 238))
    .invalid(ink(255, 255, 255).bold())
    .error(ink(255, 255, 255).bold());

#[derive(Parser)]
#[command(
    styles = STYLES,
    name = "lonewolf",
    version,
    about = "LØNEWOLF · the NØNOS shielded pool from a terminal",
    long_about = "Deposit into, pay through and withdraw from the NØNOS shielded pool on Ethereum, \
                  with proofs made on this machine, over Tor, with nobody in between."
)]
pub struct Cli {
    /// Your own node, used alone in place of the public ones: https or an
    /// .onion through Tor, or plain http on this machine (asked directly).
    #[arg(long, global = true, env = "LONEWOLF_RPC", value_name = "URL")]
    pub rpc: Option<String>,
    /// The SOCKS port of Tor, when not 127.0.0.1:9050 (Tor Browser: 127.0.0.1:9150).
    #[arg(long, global = true, value_name = "HOST:PORT")]
    pub tor: Option<String>,
    /// Upcoming: the Nym mixnet, by the SOCKS5 port of a local Nym client.
    #[arg(long, global = true, value_name = "HOST:PORT", num_args = 0..=1, require_equals = true,
          default_missing_value = crate::net::route::NYM, conflicts_with = "tor")]
    pub nym: Option<String>,
    /// The folder of the vault (default ~/.lonewolf).
    #[arg(long, global = true, env = "LONEWOLF_HOME", value_name = "DIR")]
    pub home: Option<PathBuf>,
    /// The most one unit of gas may cost, in gwei.
    #[arg(long, global = true, default_value = "2", value_name = "GWEI")]
    pub max_fee_gwei: String,
    /// slow, normal or fast: the share of recent tips to pay.
    #[arg(long, global = true, default_value = "normal")]
    pub speed: String,
    /// Wait until the base fee is at most this many gwei before signing.
    #[arg(long, global = true, value_name = "GWEI")]
    pub wait_for_gwei: Option<String>,
    /// Sign without the typed confirmation: scripts only, with LONEWOLF_SCRIPT=1 in a terminal.
    #[arg(long, global = true)]
    pub yes: bool,
    /// Sign in place of a transaction of the account still waiting: same nonce, higher fee.
    #[arg(long, global = true)]
    pub replace: bool,
    /// One JSON document on stdout instead of the screen.
    #[arg(long, global = true)]
    pub json: bool,
    #[arg(long, global = true, help = "No colour.")]
    pub no_color: bool,
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand)]
pub enum Command {
    /// Make a new wallet: 24 recovery words, a backup check and a vault.
    Init {
        /// Restore a wallet from words LØNEWOLF made earlier.
        #[arg(long)]
        restore: bool,
    },
    /// The Ethereum account and the private nox1 address.
    Address {
        /// The whole nox1 address, not its fingerprint.
        #[arg(long)]
        full: bool,
    },
    /// Read the pool and show what this wallet holds, public and private.
    Balance,
    /// Move a public balance into a private note: deposit 0.1 eth
    Deposit { amount: String, asset: String },
    /// Pay a nox1 address privately, inside the pool: send 0.05 eth nox1...
    Send { amount: String, asset: String, to: String },
    /// Pay an Ethereum account out of the pool: withdraw 0.05 eth 0x...
    Withdraw {
        amount: String,
        asset: String,
        to: String,
        /// Allow an account of this wallet as the receiver, which links the withdrawal to it.
        #[arg(long)]
        to_self: bool,
        /// Allow a contract as the receiver; ETH reaches it with 2,300 gas only.
        #[arg(long)]
        to_contract: bool,
        /// Allow an address in one letter case, with no checksum, without typing its end back.
        #[arg(long)]
        no_checksum: bool,
    },
    /// Pay out what the pool holds for an account that refused a payout: claim 0x... eth
    Claim { to: String, asset: String },
    /// Insert pending notes into the tree, so they can be spent.
    Insert,
    /// The pool on chain: its code checked, its count, queue and stake.
    Status,
    /// A block explorer: me, tx HASH, address 0x..., block [N], pool.
    Explore {
        #[arg(default_value = "me")]
        what: String,
        target: Option<String>,
    },
    /// The privacy guide: pool, tor, timing, amounts, addresses, gas, keys.
    Guide { topic: Option<String> },
    /// Check this installation: vault, words, Tor, node and pool.
    Doctor,
    /// The wolf.
    Howl,
}
