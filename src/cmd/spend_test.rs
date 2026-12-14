// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

#[test]
fn one_transfer_moves_at_most_its_notes() {
    let label = |u: u128| format!("{u} ETH");
    assert!(super::within(5, (10, 0), (6, 2), &label).is_ok());
    let split = super::within(7, (10, 0), (6, 2), &label);
    assert_eq!(
        split,
        Err(String::from(
            "The most one transfer can move is 6 ETH (your two largest notes); send it in several payments."
        ))
    );
    assert!(super::within(7, (10, 0), (6, 1), &label).is_err_and(|e| e.contains("(your largest note)")));
    assert!(super::within(11, (10, 0), (10, 1), &label).is_err_and(|e| !e.contains("pending")));
    assert!(super::within(11, (10, 3), (10, 1), &label).is_err_and(|e| e.contains("3 ETH more is pending")));
}
