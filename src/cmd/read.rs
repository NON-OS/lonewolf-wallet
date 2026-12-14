// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Reads every command shares: balances, calls and the number of a word.

use serde_json::json;

use crate::keys::eth::checksummed;
use crate::keys::seal::{hex, unhex};
use crate::net::reply::quantity;
use crate::net::Rpc;

pub fn eth_balance(rpc: &mut Rpc, who: &[u8; 20]) -> Result<u128, String> {
    quantity(&rpc.call("eth_getBalance", json!([checksummed(who), "latest"]))?).ok_or_else(|| "No balance.".into())
}

/// An `eth_call` of `data` on `to`, as bytes.
pub fn call(rpc: &mut Rpc, to: &[u8; 20], data: &[u8]) -> Result<Vec<u8>, String> {
    let got = rpc.call("eth_call", json!([{"to": checksummed(to), "data": format!("0x{}", hex(data))}, "latest"]))?;
    unhex(got.as_str().and_then(|s| s.strip_prefix("0x")).unwrap_or(""))
}

/// The low 128 bits of the first word of `data`, or None when it is wider.
pub fn word(data: &[u8]) -> Option<u128> {
    let w = data.get(..32)?;
    if w.iter().take(16).any(|b| *b != 0) {
        return None;
    }
    Some(u128::from_be_bytes(w.get(16..)?.try_into().ok()?))
}

pub fn selector(signature: &str) -> Vec<u8> {
    stark8::keccak::keccak256(signature.as_bytes()).get(..4).unwrap_or_default().to_vec()
}

pub fn padded(address: &[u8; 20]) -> Vec<u8> {
    let mut w = vec![0u8; 12];
    w.extend_from_slice(address);
    w
}

pub fn token_balance(rpc: &mut Rpc, token: &[u8; 20], who: &[u8; 20]) -> Result<u128, String> {
    let mut data = selector("balanceOf(address)");
    data.extend(padded(who));
    word(&call(rpc, token, &data)?).ok_or_else(|| String::from("The token gave no balance."))
}

/// A 0x address of twenty bytes: all lower or all upper case, or in mixed
/// case only with a right EIP-55 checksum, so a mistyped letter is caught.
pub fn address(text: &str) -> Result<[u8; 20], String> {
    let shown = crate::ui::text::clean(text);
    if text.chars().any(|c| c.is_whitespace()) || shown != text {
        return Err(format!(
            "{shown} holds spaces or invisible characters, which an address never has. \
             Copy it again from its source."
        ));
    }
    let digits = text.strip_prefix("0x").unwrap_or("-");
    let bytes = unhex(digits).map_err(|_| format!("{shown} is not a 0x address."))?;
    let a: [u8; 20] = bytes.try_into().map_err(|_| format!("{shown} is not a 0x address of 20 bytes."))?;
    let one_case = digits == digits.to_lowercase() || digits == digits.to_uppercase();
    if !one_case && crate::keys::eth::checksummed(&a) != text {
        return Err(format!("{shown} fails its checksum: a letter is wrong. Copy the address again."));
    }
    Ok(a)
}

/// An account to withdraw to: never the zero address, the pool or a token,
/// where the money would be lost.
pub fn receiver_of(text: &str) -> Result<[u8; 20], String> {
    let a = address(text)?;
    let token = crate::pool::asset::KNOWN.iter().any(|k| k.address == a);
    if a == [0; 20] || a == crate::pool::POOL || token {
        return Err(String::from(
            "That address cannot receive a withdrawal: it is the zero address, the pool or a token.",
        ));
    }
    Ok(a)
}

/// A nox1 address as it is checked by eye: the fingerprint the core gives
/// it and the last 8 characters of its canonical text, never a cut copy.
pub fn nox_shown(nox: &str) -> String {
    match shielded_pool_core::keys::Address::parse(nox) {
        Ok(a) => {
            let text = a.text();
            let tail: String = text.chars().skip(text.chars().count().saturating_sub(8)).collect();
            format!("nox1…{tail} · fingerprint {}", a.fingerprint())
        }
        Err(_) => String::from("not a nox1 address"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mistyped_address_and_a_lost_receiver_are_refused() {
        let pool = "0x5a9f8258047e7A328A11B324f7B8f990FC6249DF";
        assert!(address(pool).is_ok());
        assert!(address(&pool.to_lowercase()).is_ok());
        assert!(address("0x5A9f8258047e7A328A11B324f7B8f990FC6249DF").is_err());
        assert!(receiver_of(pool).is_err());
        assert!(receiver_of(&format!("0x{}", "0".repeat(40))).is_err());
        assert!(receiver_of("0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA").is_err());
        assert!(receiver_of("0x26b11E6D46A61AEeA0ee3cAee3BDc9e2B23dEeA0").is_ok());
        assert!(address("0x5a9f8258047e7A328A11B324f7B8f990FC6249DF\u{200b}").is_err_and(|e| e.contains("invisible")));
        assert!(address(" 0x5a9f8258047e7A328A11B324f7B8f990FC6249DF").is_err_and(|e| e.contains("spaces")));
        assert_eq!(nox_shown("nox1q"), "not a nox1 address");
        let words = crate::keys::words::fresh().unwrap_or_default();
        let nox = crate::cmd::open::account(&words).and_then(|s| s.address().map_err(|e| e.to_string()));
        let nox = nox.unwrap_or_default();
        let tail = nox.get(nox.len().saturating_sub(8)..).unwrap_or("");
        assert!(nox.len() > 240 && nox_shown(&nox).starts_with(&format!("nox1…{tail} · fingerprint ")));
    }
}
