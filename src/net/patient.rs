// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A public node is many servers behind one name, and the server that
//! answers a read may be a block or two behind the one that named the
//! head: it refuses a block it does not hold yet. A refused read is asked
//! again after a growing pause, 7.5 seconds in all, before the refusal is
//! given on.

use std::time::Duration;

use super::reply::refused;

const PAUSES_MS: [u64; 5] = [0, 500, 1_000, 2_000, 4_000];

/// The pause before each ask: none before the first.
pub(super) fn pauses() -> impl Iterator<Item = Duration> {
    PAUSES_MS.into_iter().map(|ms| Duration::from_millis(if cfg!(test) { ms / 100 } else { ms }))
}

/// The reply of `ask`, asked again while it is a refusal and pauses remain.
pub(super) fn patient(mut ask: impl FnMut() -> Result<Vec<u8>, String>) -> Result<Vec<u8>, String> {
    let mut reply = Err(String::from("no node was asked"));
    for pause in pauses() {
        std::thread::sleep(pause);
        reply = ask();
        if !matches!(&reply, Ok(r) if refused(r)) {
            break;
        }
    }
    reply
}

#[cfg(test)]
mod tests {
    use super::patient;

    #[test]
    fn a_refusal_is_asked_again_and_an_answer_ends_it() {
        let (no, yes) = (br#"{"error":{"message":"header not found"}}"#.to_vec(), br#"{"result":"0x1"}"#.to_vec());
        let mut asked = 0;
        let r = patient(|| {
            asked += 1;
            Ok(if asked < 3 { no.clone() } else { yes.clone() })
        });
        assert_eq!((r, asked), (Ok(yes), 3));
        let mut asked = 0;
        let r = patient(|| {
            asked += 1;
            Ok(no.clone())
        });
        assert_eq!((r, asked), (Ok(no), 5));
        let mut asked = 0;
        assert!(patient(|| {
            asked += 1;
            Err(String::from("down"))
        })
        .is_err());
        assert_eq!(asked, 1);
    }
}
