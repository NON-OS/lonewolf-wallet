// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A check of this installation, line by line: the vault and its file
//! rights, its words, the route, the nodes and the pool code. Each line says
//! what it found; the run fails if any line failed.

use std::path::Path;

use super::open::vault_text;
use crate::cli::Cli;
use crate::keys::eth::{checksummed, Signer};
use crate::keys::{vault, words};
use crate::ui::{ask, banner, motion, panel};

struct Report {
    failed: usize,
}

impl Report {
    fn line(&mut self, name: &str, got: Result<String, String>) {
        match got {
            Ok(said) => panel::check(name, true, &said),
            Err(why) => {
                self.failed = self.failed.saturating_add(1);
                panel::check(name, false, &why);
            }
        }
    }
}

#[cfg(unix)]
fn rights(path: &Path) -> Result<String, String> {
    use std::os::unix::fs::PermissionsExt;
    let file = std::fs::metadata(path).map_err(|e| e.to_string())?.permissions().mode() & 0o777;
    let dir = path.parent().and_then(|d| std::fs::metadata(d).ok()).map_or(0, |m| m.permissions().mode() & 0o777);
    if file & 0o077 != 0 || dir & 0o077 != 0 {
        return Err(format!(
            "others may read it (file {file:o}, folder {dir:o}); chmod 600 the file and 700 the folder"
        ));
    }
    Ok(format!("only you may read it (file {file:o}, folder {dir:o})"))
}

#[cfg(not(unix))]
fn rights(_: &Path) -> Result<String, String> {
    Ok(String::from("not checked on this system: keep the vault in your own user folder"))
}

fn words_of(home: Option<&Path>) -> Result<String, String> {
    let (w, account) = vault::open(&vault_text(home)?, &ask::password("vault password")?)?;
    if !words::tagged(&w) {
        return Err(String::from("the words were not made by LØNEWOLF"));
    }
    let signer = Signer::from_words(&w)?;
    if checksummed(&signer.address) != account {
        return Err(String::from("the vault names another account than its words open"));
    }
    Ok(format!("open, LØNEWOLF words, account {account}"))
}

pub fn run(cli: &Cli) -> Result<(), String> {
    let home = cli.home.as_deref();
    let mut r = Report { failed: 0 };
    banner::screen("DOCTOR", "this installation, checked from the vault to the pool", &banner::local());
    let path = vault::path(home)?;
    let have = path.exists();
    let words = have.then(|| words_of(home));
    panel::heading("Checks");
    r.line("vault", if have { Ok(path.display().to_string()) } else { Err(String::from("none yet: lonewolf init")) });
    if have {
        r.line("rights", rights(&path));
        if let Some(words) = words {
            r.line("words", words);
        }
    }
    match super::online(cli) {
        Err(why) => r.line("route", Err(why)),
        Ok((route, mut rpc)) => {
            r.line("route", Ok(route.said()));
            if matches!(route, crate::net::Route::Tor { .. }) {
                let exit = motion::during("asking the Tor Project", "is this a Tor exit", || {
                    crate::net::agent::tor_exit(&route)
                });
                r.line("tor exit", exit);
            }
            let read =
                motion::during("reading the chain", "head block and pool code", || super::status::read(&mut rpc));
            match read {
                Err(why) => r.line("nodes", Err(why)),
                Ok(h) => {
                    r.line("nodes", Ok(format!("mainnet, head block {}", h.head)));
                    let code = if h.code_ok {
                        Ok(String::from("the checked deployment"))
                    } else {
                        Err(String::from("NOT the checked deployment"))
                    };
                    r.line("pool code", code);
                }
            }
        }
    }
    if r.failed == 0 {
        panel::done("All checks passed.");
        return Ok(());
    }
    Err(format!("{} check(s) failed.", r.failed))
}
