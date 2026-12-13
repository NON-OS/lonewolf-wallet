// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The commands. Those that need the chain get a route, checked first, and
//! the nodes of that route; the others never open a connection.

mod balance;
mod deposit;
mod doctor;
mod explore;
mod explore_log;
mod explore_tx;
mod guide;
mod guide_text;
mod home;
mod init;
mod init_words;
mod open;
pub mod read;
mod spend;
mod status;

use std::path::PathBuf;

use crate::cli::{Cli, Command};
use crate::net::{Route, Rpc};
use crate::tx::fees::{gwei, Speed};
use crate::tx::gas::Gas;
use crate::ui::banner;

/// What a command that reaches the chain works with.
pub struct Ctx {
    pub rpc: Rpc,
    pub home: Option<PathBuf>,
    pub gas: Gas,
    pub yes: bool,
}

fn gas_of(cli: &Cli) -> Result<Gas, String> {
    let speed = match cli.speed.as_str() {
        "slow" => Speed::Slow,
        "normal" => Speed::Normal,
        "fast" => Speed::Fast,
        other => return Err(format!("{other} is not a speed: slow, normal or fast.")),
    };
    let wait_for = cli.wait_for_gwei.as_deref().map(gwei).transpose()?;
    Ok(Gas { speed, cap: gwei(&cli.max_fee_gwei)?, wait_for })
}

/// The route, then the nodes on it: nothing is sent when Tor is missing.
pub fn online(cli: &Cli) -> Result<(Route, Rpc), String> {
    let local = cli.rpc.as_deref().is_some_and(crate::net::hosts::is_local);
    let route = Route::chosen(cli.tor.as_deref(), cli.nym.as_deref(), local)?;
    let rpc = Rpc::new(&route, cli.rpc.as_deref())?;
    Ok((route, rpc))
}

pub fn run(cli: Cli) -> Result<(), String> {
    let Some(command) = &cli.command else { return home::run(cli.home.as_deref()) };
    match command {
        Command::Init { restore } => return init::run(cli.home.as_deref(), *restore),
        Command::Guide { topic } => return guide::run(topic.as_deref()),
        Command::Howl => {
            banner::full();
            return Ok(());
        }
        Command::Doctor => return doctor::run(&cli),
        Command::Address { full } => return open::address(cli.home.as_deref(), *full),
        _ => {}
    }
    let (route, mut rpc) = online(&cli)?;
    let (word, what) = titled(command);
    banner::screen(word, what, &banner::route("MAINNET", &route.said()));
    status::guard(&mut rpc)?;
    let mut c = Ctx { rpc, home: cli.home.clone(), gas: gas_of(&cli)?, yes: cli.yes };
    match command {
        Command::Balance => balance::run(&mut c),
        Command::Deposit { amount, asset } => deposit::run(&mut c, amount, asset),
        Command::Send { amount, asset, to } => spend::send(&mut c, amount, asset, to),
        Command::Withdraw { amount, asset, to } => spend::withdraw(&mut c, amount, asset, to.as_deref()),
        Command::Insert { asset } => spend::insert(&mut c, asset.as_deref()),
        Command::Status => status::run(&mut c),
        Command::Explore { what, target } => explore::run(&mut c, what, target.as_deref()),
        _ => Ok(()),
    }
}

/// The title of a screen on the chain, and what it does.
fn titled(command: &Command) -> (&'static str, &'static str) {
    match command {
        Command::Balance => ("BALANCE", "what this wallet holds, in the open and in the pool"),
        Command::Deposit { .. } => ("DEPOSIT", "from the Ethereum account into the pool"),
        Command::Send { .. } => ("SEND", "a private payment inside the pool"),
        Command::Withdraw { .. } => ("WITHDRAW", "out of the pool, to an Ethereum account"),
        Command::Insert { .. } => ("INSERT", "pending notes into the tree, so they can be spent"),
        Command::Status => ("STATUS", "the pool on chain, its code checked"),
        Command::Explore { .. } => ("EXPLORER", "blocks, transactions, addresses and the pool"),
        _ => ("LØNEWOLF", "the NØNOS shielded pool"),
    }
}
