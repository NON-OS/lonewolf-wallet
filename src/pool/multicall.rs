// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Many reads of the pool in one `eth_call`: `aggregate((address,bytes)[])`
//! of Multicall3, the contract at one address on every chain that makes
//! each call in turn and returns every answer, all at one block. A node
//! that runs it is trusted no more than one that answers the calls one by
//! one: what it returns is held word for word to what the wallet built.

/// Multicall3, 0xcA11bde05977b3631167028862bE2a173976CA11.
pub const MULTICALL3: [u8; 20] = [
    0xca, 0x11, 0xbd, 0xe0, 0x59, 0x77, 0xb3, 0x63, 0x11, 0x67, 0x02, 0x88, 0x62, 0xbe, 0x2a, 0x17, 0x39, 0x76, 0xca,
    0x11,
];

fn word(n: usize) -> Vec<u8> {
    let mut w = vec![0u8; 24];
    w.extend(u64::try_from(n).unwrap_or(u64::MAX).to_be_bytes());
    w
}

/// The data of `aggregate` calling `to` with each of `calls` in turn.
pub fn encode(to: &[u8; 20], calls: &[Vec<u8>]) -> Vec<u8> {
    let padded = |n: usize| n.div_ceil(32).saturating_mul(32);
    let mut out = crate::cmd::read::selector("aggregate((address,bytes)[])");
    out.extend(word(32));
    out.extend(word(calls.len()));
    let mut at = calls.len().saturating_mul(32);
    for c in calls {
        out.extend(word(at));
        at = at.saturating_add(96).saturating_add(padded(c.len()));
    }
    for c in calls {
        out.extend(crate::cmd::read::padded(to));
        out.extend(word(64));
        out.extend(word(c.len()));
        out.extend(c);
        out.resize(out.len().saturating_add(padded(c.len()).saturating_sub(c.len())), 0);
    }
    out
}

/// The word at byte `at`, as a number that fits a `usize`.
fn number(data: &[u8], at: usize) -> Option<usize> {
    let w = data.get(at..at.checked_add(32)?)?;
    let (high, low) = w.split_at(24);
    if high.iter().any(|b| *b != 0) {
        return None;
    }
    usize::try_from(u64::from_be_bytes(low.try_into().ok()?)).ok()
}

/// The answers of `aggregate`, `(uint256 block, bytes[] answers)`: `n`
/// answers of one 32-byte word each, or none for any other reply.
pub fn decode(reply: &[u8], n: usize) -> Option<Vec<[u8; 32]>> {
    let list = number(reply, 32)?;
    if number(reply, list)? != n {
        return None;
    }
    let base = list.checked_add(32)?;
    (0..n)
        .map(|i| {
            let at = base.checked_add(number(reply, base.checked_add(i.checked_mul(32)?)?)?)?;
            if number(reply, at)? != 32 {
                return None;
            }
            reply.get(at.checked_add(32)?..at.checked_add(64)?)?.try_into().ok()
        })
        .collect()
}

#[cfg(test)]
#[path = "multicall_test.rs"]
mod tests;
