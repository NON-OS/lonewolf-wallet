// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Ethereum accounts of the words, m/44'/60'/0'/0/i, as every Ethereum
//! wallet derives them (path.rs): account 0 deposits, account 1 sends the
//! transfers of the pool. They sign gas and calls; they hold no shielded
//! value.

use k256::ecdsa::{RecoveryId, Signature, SigningKey};
use nonos_hd::bip39::{seed_from_words, word_index};
use stark8::keccak::keccak256;
use zeroize::Zeroizing;

pub struct Signer {
    key: SigningKey,
    pub address: [u8; 20],
}

fn uncompressed(secret: &[u8; 32]) -> Option<[u8; 65]> {
    let key = SigningKey::from_slice(secret).ok()?;
    key.verifying_key().to_sec1_point(false).as_bytes().try_into().ok()
}

/// The address of an uncompressed public key: the last 20 bytes of its hash.
pub fn address_of(point: &[u8; 65]) -> [u8; 20] {
    let [_, key @ ..] = point;
    let hash = keccak256(key);
    let mut out = [0u8; 20];
    for (o, h) in out.iter_mut().zip(hash.iter().skip(12)) {
        *o = *h;
    }
    out
}

impl Signer {
    /// The deposit account of the words.
    pub fn from_words(words: &str) -> Result<Signer, String> {
        Signer::at(words, super::path::DEPOSIT)
    }

    /// The settle account of the words: it sends every pool transfer.
    pub fn settle(words: &str) -> Result<Signer, String> {
        Signer::at(words, super::path::SETTLE)
    }

    fn at(words: &str, index: u32) -> Result<Signer, String> {
        let bad = || String::from("The recovery words did not open an Ethereum account.");
        let indices: Option<Vec<u16>> = words.split(' ').map(|w| word_index(w.as_bytes())).collect();
        let indices = Zeroizing::new(indices.ok_or_else(bad)?);
        let mut seed = Zeroizing::new([0u8; 64]);
        if !seed_from_words(&indices, b"", &mut seed) {
            return Err(bad());
        }
        let secret = super::path::account(&seed, index, uncompressed).ok_or_else(bad)?;
        let point = uncompressed(&secret).ok_or_else(bad)?;
        let key = SigningKey::from_slice(secret.as_slice()).map_err(|_| bad())?;
        Ok(Signer { key, address: address_of(&point) })
    }

    /// The account of a raw secret: for the tests of signing only.
    #[cfg(test)]
    pub fn from_secret(secret: &[u8; 32]) -> Option<Signer> {
        let point = uncompressed(secret)?;
        Some(Signer { key: SigningKey::from_slice(secret).ok()?, address: address_of(&point) })
    }

    /// A low-s signature of a 32-byte hash, with its y parity.
    pub fn sign(&self, hash: &[u8; 32]) -> (Signature, RecoveryId) {
        self.key.sign_prehash_recoverable(hash)
    }
}

/// An address as EIP-55 mixed-case hex.
pub fn checksummed(address: &[u8; 20]) -> String {
    let lower: String = address.iter().map(|b| format!("{b:02x}")).collect();
    let hash = keccak256(lower.as_bytes());
    let mixed = lower.chars().enumerate().map(|(i, c)| {
        let nibble = hash.get(i / 2).map_or(0, |b| if i % 2 == 0 { b >> 4 } else { b & 15 });
        if nibble >= 8 {
            c.to_ascii_uppercase()
        } else {
            c
        }
    });
    format!("0x{}", mixed.collect::<String>())
}

#[cfg(test)]
#[path = "eth_test.rs"]
mod tests;
