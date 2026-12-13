// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The recursive length prefix, as far as a type 2 transaction needs it.

fn length(prefix: u8, len: usize) -> Vec<u8> {
    if len < 56 {
        return vec![prefix.saturating_add(len as u8)];
    }
    let bytes: Vec<u8> = len.to_be_bytes().into_iter().skip_while(|b| *b == 0).collect();
    let mut out = vec![prefix.saturating_add(55).saturating_add(bytes.len() as u8)];
    out.extend(bytes);
    out
}

pub fn bytes(b: &[u8]) -> Vec<u8> {
    if let [one] = b {
        if *one < 0x80 {
            return vec![*one];
        }
    }
    let mut out = length(0x80, b.len());
    out.extend_from_slice(b);
    out
}

/// A number, big-endian with no leading zeros; zero is the empty string.
pub fn uint(n: u128) -> Vec<u8> {
    let b: Vec<u8> = n.to_be_bytes().into_iter().skip_while(|x| *x == 0).collect();
    bytes(&b)
}

pub fn list(items: &[Vec<u8>]) -> Vec<u8> {
    let body: Vec<u8> = items.concat();
    let mut out = length(0xc0, body.len());
    out.extend(body);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_yellow_paper_examples() {
        assert_eq!(bytes(b"dog"), [0x83, b'd', b'o', b'g']);
        assert_eq!(uint(0), [0x80]);
        assert_eq!(uint(15), [0x0f]);
        assert_eq!(uint(1024), [0x82, 0x04, 0x00]);
        assert_eq!(list(&[]), [0xc0]);
        assert_eq!(list(&[bytes(b"cat"), bytes(b"dog")]), [0xc8, 0x83, b'c', b'a', b't', 0x83, b'd', b'o', b'g']);
        let long = bytes(&[b'a'; 56]);
        assert_eq!(long.get(..2), Some(&[0xb8, 56][..]));
    }
}
