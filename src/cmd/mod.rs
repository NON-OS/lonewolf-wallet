// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The commands. Those that need the chain get a route, checked first, and
//! the nodes of that route; the others never open a connection.

mod balance;
mod claim;
mod deposit;
mod doctor;
mod explore;
mod explore_log;
mod explore_tx;
mod guide;
mod guide_text;
mod held;
mod home;
mod init;
mod init_show;
mod init_words;
mod notes;
pub mod open;
mod pay;
pub mod read;
mod receiver;
mod spend;
mod status;
mod titles;
mod withdraw;

use std::fs::File;
use std::io::IsTerminal;
use std::path::PathBuf;

use crate::cli::{Cli, Command};
use crate::net::{Route, Rpc};
use crate::tx::fees::{gwei, Speed};
use crate::tx::gas::Gas;
use crate::tx::send::How;
use crate::ui::{banner, panel};

/// What a command that reaches the chain works with: the nodes that read
/// the pool, and how a transaction is paid. A command that may sign holds
/// the lock of the wallet while it runs.
pub struct Ctx {
    pub rpc: Rpc,
    pub home: Option<PathBuf>,
    pub how: How,
    _lock: Option<File>,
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
    if cli.rpc.as_deref().is_some_and(crate::net::hosts::keyed) {
        panel::warn("The node URL seems to hold an API key. The key names you to whoever runs the node, with every request, whatever route they take.");
    }
    if rpc.alone() {
        panel::warn("Only the node you named is read, so nothing it says is checked against a second node. A node that lies or lags can show a false or stale balance; a spend built on it fails on chain and costs only its gas. Leave out --rpc to read through several nodes.");
    }
    if local {
        panel::warn("A node on this machine broadcasts what it is sent to the public network from this IP address. Name a node through Tor to send through the private relays.");
    }
    Ok((route, rpc))
}

pub fn run(cli: Cli) -> Result<(), String> {
    let script = std::env::var("LONEWOLF_SCRIPT").is_ok_and(|v| v == "1");
    if cli.yes && std::io::stdin().is_terminal() && !script {
        return Err(String::from(
            "--yes is for scripts. In a terminal, type the confirmation; a script sets LONEWOLF_SCRIPT=1.",
        ));
    }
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
    let dir = crate::keys::vault::path(cli.home.as_deref())?.parent().map(PathBuf::from).unwrap_or_default();
    let signs = matches!(command, Command::Deposit { .. } | Command::Send { .. } | Command::Withdraw { .. })
        || matches!(command, Command::Insert | Command::Claim { .. });
    let _lock = if signs { crate::tx::lock::hold(&dir)? } else { None };
    let (word, what) = titles::titled(command);
    banner::screen(word, what, &banner::route("MAINNET", &route.said()));
    status::guard(&mut rpc)?;
    let how = How { gas: gas_of(&cli)?, yes: cli.yes, replace: cli.replace, dir };
    let mut c = Ctx { rpc, home: cli.home.clone(), how, _lock };
    match command {
        Command::Balance => balance::run(&mut c),
        Command::Deposit { amount, asset } => deposit::run(&mut c, amount, asset),
        Command::Send { amount, asset, to } => pay::send(&mut c, amount, asset, to),
        Command::Withdraw { amount, asset, to, to_self, to_contract, no_checksum } => {
            let allow = receiver::Allow { to_self: *to_self, to_contract: *to_contract, no_checksum: *no_checksum };
            withdraw::run(&mut c, amount, asset, to, allow)
        }
        Command::Claim { to, asset } => claim::run(&mut c, to, asset),
        Command::Insert => pay::insert(&mut c),
        Command::Status => status::run(&mut c),
        Command::Notes => held::run(&mut c),
        Command::Explore { what, target } => explore::run(&mut c, what, target.as_deref()),
        _ => Ok(()),
    }
}
