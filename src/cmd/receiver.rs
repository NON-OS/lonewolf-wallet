// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The receiver of a withdrawal, checked before the password is asked and
//! before any proof is made: not an account of this wallet, which would
//! tie the withdrawal to it; not a contract, which may refuse ETH sent with
//! 2,300 gas; and, written in one letter case with no checksum, typed back
//! at the confirmation, since a mistyped character cannot be caught.

use serde_json::json;

use super::open::vault_account;
use super::read::receiver_of;
use super::Ctx;
use crate::keys::eth::checksummed;
use crate::ui::panel;

/// What the person allowed on the command line.
#[derive(Debug, Clone, Copy, Default)]
pub struct Allow {
    pub to_self: bool,
    pub to_contract: bool,
    pub no_checksum: bool,
}

/// A receiver, the rows its review shows, and the end to type back.
pub struct Receiver {
    pub address: [u8; 20],
    pub rows: Vec<(&'static str, String)>,
    pub tail: Option<String>,
}

const SELF: &str = "a withdrawal to it links the withdrawal to this wallet. Withdraw to a fresh address, \
                    or pass --to-self to do it anyway.";

/// The end of a 0x address to type back, where it has no checksum.
pub fn unchecked_tail(text: &str) -> Option<String> {
    let digits = text.strip_prefix("0x")?;
    let one_case = digits == digits.to_lowercase() || digits == digits.to_uppercase();
    one_case.then(|| digits.get(digits.len().saturating_sub(6)..).unwrap_or("").to_lowercase())
}

/// The receiver `text`, checked against what can be known before the
/// password: the vault header and the code at the address.
pub fn checked(c: &mut Ctx, text: &str, asset: &str, allow: Allow) -> Result<Receiver, String> {
    let address = receiver_of(text)?;
    let shown = checksummed(&address);
    let mut rows = Vec::new();
    let tail = match unchecked_tail(text) {
        None => None,
        Some(_) if allow.no_checksum => None,
        Some(_) if c.how.yes => {
            return Err(String::from("An address without checksum is signed under --yes only with --no-checksum."))
        }
        Some(t) => {
            panel::warn(&format!(
                "{text} is written in one letter case, with no checksum: a mistyped character cannot be \
                 caught. Its checksummed form is {shown}. The confirmation asks for its last 6 characters."
            ));
            Some(t)
        }
    };
    if address == vault_account(c.home.as_deref())? {
        if !allow.to_self {
            return Err(format!("{shown} is the deposit account of this wallet: {SELF}"));
        }
        rows.push(("warn", String::from("RECEIVER your deposit account: links this withdrawal to your deposits")));
    }
    let code = c.rpc.apart()?.call("eth_getCode", json!([shown, "latest"]))?;
    let code = code.as_str().unwrap_or("0x");
    if code.len() > 2 {
        let kind = if code.starts_with("0xef0100") { "delegates to code (EIP-7702)" } else { "is a contract" };
        if !allow.to_contract {
            return Err(format!(
                "{shown} {kind}. The pool sends ETH with 2,300 gas, which a contract may refuse. \
                 Pass --to-contract to withdraw to it anyway."
            ));
        }
        panel::warn(&format!(
            "{shown} {kind}. The pool sends ETH with 2,300 gas; a contract may refuse it, and then the \
             amount waits in the pool until anyone calls claim(to, asset): lonewolf claim {shown} {asset}"
        ));
        rows.push(("warn", format!("RECEIVER {kind}: it may refuse the payout, then claim it")));
    }
    Ok(Receiver { address, rows, tail })
}

/// The settle account as receiver, known once the words are open.
pub fn not_settle(r: &[u8; 20], settle: &[u8; 20], allow: Allow) -> Result<(), String> {
    if r == settle && !allow.to_self {
        return Err(format!("{} is the settle account of this wallet: {SELF}", checksummed(r)));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn an_address_in_one_case_has_its_end_typed_back() {
        let mixed = "0x26b11E6D46A61AEeA0ee3cAee3BDc9e2B23dEeA0";
        assert_eq!(super::unchecked_tail(mixed), None);
        assert_eq!(super::unchecked_tail(&mixed.to_lowercase()).as_deref(), Some("3deea0"));
        assert_eq!(super::unchecked_tail(&mixed.to_uppercase().replace("0X", "0x")).as_deref(), Some("3deea0"));
        assert!(super::not_settle(&[1; 20], &[1; 20], super::Allow::default()).is_err());
        let to_self = super::Allow { to_self: true, ..super::Allow::default() };
        assert!(super::not_settle(&[1; 20], &[1; 20], to_self).is_ok());
    }
}
