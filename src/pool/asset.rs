// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The assets LØNEWOLF names: ETH, NOX and USDC on mainnet. The pool takes
//! any ERC-20; this wallet names these three, and no other token yet.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Asset {
    pub name: &'static str,
    /// Twenty zero bytes for ETH.
    pub address: [u8; 20],
    pub decimals: u32,
}

pub const ETH: Asset = Asset { name: "ETH", address: [0; 20], decimals: 18 };
pub const NOX: Asset = Asset {
    name: "NOX",
    address: [
        0x0a, 0x26, 0xc8, 0x0b, 0xe4, 0xe0, 0x60, 0xe6, 0x88, 0xd7, 0xc2, 0x3a, 0xdd, 0xb9, 0x2c, 0xbb, 0x5d, 0x2c,
        0x9e, 0xca,
    ],
    decimals: 18,
};
pub const USDC: Asset = Asset {
    name: "USDC",
    address: [
        0xa0, 0xb8, 0x69, 0x91, 0xc6, 0x21, 0x8b, 0x36, 0xc1, 0xd1, 0x9d, 0x4a, 0x2e, 0x9e, 0xb0, 0xce, 0x36, 0x06,
        0xeb, 0x48,
    ],
    decimals: 6,
};
pub const KNOWN: [Asset; 3] = [ETH, NOX, USDC];

/// The asset a person names, in any letter case.
pub fn named(text: &str) -> Result<Asset, String> {
    KNOWN
        .into_iter()
        .find(|a| a.name.eq_ignore_ascii_case(text))
        .ok_or_else(|| format!("{text} is not an asset LØNEWOLF names: ETH, NOX or USDC."))
}

/// The asset of a contract, for a balance line.
pub fn of(address: &[u8; 20]) -> Option<Asset> {
    KNOWN.into_iter().find(|a| a.address == *address)
}

pub fn is_eth(a: &Asset) -> bool {
    a.address == [0; 20]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_addresses() {
        assert_eq!(named("nox"), Ok(NOX));
        assert_eq!(NOX.address[0], 0x0a);
        assert_eq!(USDC.address[19], 0x48);
        assert!(named("doge").is_err());
        assert_eq!(of(&[0; 20]), Some(ETH));
    }
}
