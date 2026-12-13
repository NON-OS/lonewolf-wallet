// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A type 2 transaction (EIP-1559): its signing hash and its signed bytes.

use stark8::keccak::keccak256;

use super::rlp::{bytes, list, uint};
use crate::keys::eth::Signer;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub chain_id: u64,
    pub nonce: u64,
    pub tip: u128,
    pub max_fee: u128,
    pub gas: u64,
    pub to: [u8; 20],
    pub value: u128,
    pub data: Vec<u8>,
}

impl Tx {
    fn fields(&self) -> Vec<Vec<u8>> {
        vec![
            uint(u128::from(self.chain_id)),
            uint(u128::from(self.nonce)),
            uint(self.tip),
            uint(self.max_fee),
            uint(u128::from(self.gas)),
            bytes(&self.to),
            uint(self.value),
            bytes(&self.data),
            list(&[]),
        ]
    }

    pub fn signing_hash(&self) -> [u8; 32] {
        let mut payload = vec![2u8];
        payload.extend(list(&self.fields()));
        keccak256(&payload)
    }

    /// The signed transaction as `eth_sendRawTransaction` takes it.
    pub fn signed(&self, signer: &Signer) -> Result<Vec<u8>, String> {
        let (sig, recid) = signer.sign(&self.signing_hash());
        let (r, s) = sig.split_bytes();
        let mut fields = self.fields();
        fields.push(uint(u128::from(recid.is_y_odd())));
        fields.push(bytes(strip(&r)));
        fields.push(bytes(strip(&s)));
        let mut out = vec![2u8];
        out.extend(list(&fields));
        Ok(out)
    }

    /// The most this transaction can cost: all its gas at the fee cap, and its value.
    pub fn most(&self) -> Option<u128> {
        u128::from(self.gas).checked_mul(self.max_fee)?.checked_add(self.value)
    }
}

fn strip(b: &[u8]) -> &[u8] {
    let zeros = b.iter().take_while(|x| **x == 0).count();
    b.get(zeros..).unwrap_or_default()
}

#[cfg(test)]
#[path = "sign_test.rs"]
mod tests;
