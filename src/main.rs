// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! LØNEWOLF: deposit into, pay through and withdraw from the NØNOS shielded
//! pool on Ethereum, alone, with only a node. Every proof is made on this
//! machine and every call is read back byte for byte before it is signed.

mod cli;
mod cli_style;
mod cmd;
mod keys;
mod net;
mod pool;
mod tx;
mod ui;

use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    if let Err(why) = keys::guard::seal_process() {
        eprintln!("{why}");
        return ExitCode::FAILURE;
    }
    let cli = cli::Cli::parse();
    ui::style::init(cli.no_color, cli.json);
    let done = cmd::run(cli);
    ui::card::flush();
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            ui::meter::clear();
            ui::panel::failure(&why);
            ExitCode::FAILURE
        }
    }
}
