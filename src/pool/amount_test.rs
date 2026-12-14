// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn decimals_are_read_exactly() {
    assert_eq!(base_of("1", 18), Ok(1_000_000_000_000_000_000));
    assert_eq!(base_of("0.25", 6), Ok(250_000));
    assert_eq!(base_of(".5", 6), Ok(500_000));
    assert_eq!(base_of("2.", 6), Ok(2_000_000));
    assert!(base_of("0.0000001", 6).is_err());
    assert!(base_of("1e3", 18).is_err());
    assert!(base_of("-1", 18).is_err());
    assert!(base_of("", 18).is_err());
    assert!(base_of(".", 18).is_err());
    assert!(base_of("99999999999999999999999999999999999999", 18).is_err());
    assert!(base_of("1,5", 18).is_err_and(|e| e.ends_with("write decimals with a dot: 1.5")));
}

#[test]
fn units_are_whole_or_refused() {
    assert_eq!(units_of(1_000_000_000, 1_000_000_000, 18), Ok(1));
    assert!(units_of(1_500_000_000, 1_000_000_000, 18).is_err_and(|e| e.contains("steps of 0.000000001;")));
    assert!(units_of(0, 1_000, 6).is_err());
    assert!(units_of(1_000, 0, 6).is_err());
}

#[test]
fn shown_is_cut_never_rounded_up() {
    assert_eq!(shown(1_999_999_999_999_999_999, 18, 4), "1.9999");
    assert_eq!(shown(250_000, 6, 2), "0.25");
    assert_eq!(shown(7, 0, 4), "7");
    assert_eq!(shown(5, 18, 9), "<0.000000001");
    assert_eq!(shown(0, 18, 9), "0.000000000");
}
