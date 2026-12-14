// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The notes this wallet holds in the tree, each with its position and the
//! nullifier that spends it. A nullifier is the key of `spent(bytes32)` on
//! the pool: anyone who has it sees on chain the moment its note is spent,
//! and learns nothing else. Publishing it is how a note is watched, as the
//! notes of a challenge are. It links the note to its spend, so a note kept
//! private keeps its nullifier private too.

use serde_json::json;

use super::open::{session, unlock};
use super::Ctx;
use crate::keys::seal::hex;
use crate::pool::amount::shown;
use crate::pool::asset;
use crate::ui::{panel, style};

pub fn run(c: &mut Ctx) -> Result<(), String> {
    let (words, _) = unlock(c.home.as_deref())?;
    let s = session(&mut c.rpc, &words)?;
    let mut units = c.rpc.apart()?;
    let view = s.parts().1;
    let mut rows = Vec::new();
    for o in view.unspent() {
        let value = match asset::of(&o.note.asset) {
            Some(a) => {
                let unit = crate::pool::unit::checked(&mut units, &a)?;
                format!("{} {}", shown(u128::from(o.note.value).saturating_mul(unit), a.decimals, 9), a.name)
            }
            None => format!("{} units of 0x{}", o.note.value, hex(&o.note.asset)),
        };
        rows.push((value, o.position, format!("0x{}", hex(&o.nullifier))));
    }
    let waiting = view.queued().len();
    if style::json() {
        let notes: Vec<_> = rows.iter().map(|(v, p, n)| json!({"value": v, "position": p, "nullifier": n})).collect();
        println!("{}", json!({"notes": notes, "waiting": waiting, "read_to": s.read_to()}));
        return Ok(());
    }
    panel::heading("Notes in the tree");
    if rows.is_empty() {
        panel::row("none", "no note of this wallet is in the tree yet");
    }
    for (value, position, nullifier) in &rows {
        panel::row(&format!("leaf {position}"), value);
        panel::row("nullifier", nullifier);
    }
    if waiting > 0 {
        panel::row("waiting", &format!("{waiting} pending; lonewolf insert puts them in the tree"));
    }
    panel::tip("A nullifier shows on chain when its note is spent: spent(bytes32) on the pool turns true. Publish it only for a note meant to be watched.");
    Ok(())
}
