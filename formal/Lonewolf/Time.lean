/-
LØNEWOLF · the NØNOS shielded pool from a terminal
SPDX-License-Identifier: AGPL-3.0-or-later

Block times, as src/ui/time.rs turns days since 1970 into a civil date.
-/
namespace Lonewolf.Time

/-- The civil-from-days rule, step by step as in the Rust. -/
def civil (days : Nat) : Nat × Nat × Nat :=
  let z := days + 719468
  let era := z / 146097
  let doe := z - era * 146097
  let yoe := (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365
  let doy := doe - (365 * yoe + yoe / 4 - yoe / 100)
  let mp := (5 * doy + 2) / 153
  let d := doy - (153 * mp + 2) / 5 + 1
  let m := if mp < 10 then mp + 3 else mp - 9
  (yoe + era * 400 + (if m ≤ 2 then 1 else 0), m, d)

/-- Days since 1970 of a civil date, the inverse rule. -/
def days (y m d : Nat) : Nat :=
  let y' := if m ≤ 2 then y - 1 else y
  let era := y' / 400
  let yoe := y' - era * 400
  let mp := if m > 2 then m - 3 else m + 9
  let doy := (153 * mp + 2) / 5 + d - 1
  let doe := yoe * 365 + yoe / 4 - yoe / 100 + doy
  era * 146097 + doe - 719468

theorem epoch : civil 0 = (1970, 1, 1) := by decide
theorem leap_2000 : civil 11016 = (2000, 2, 29) := by decide
theorem leap_2024 : civil 19782 = (2024, 2, 29) := by decide
theorem after_leap_2024 : civil 19783 = (2024, 3, 1) := by decide
theorem no_leap_2100 : civil 47540 = (2100, 2, 28) ∧ civil 47541 = (2100, 3, 1) := by decide

/-- Whether the `n` days from `s` on each come back to themselves. -/
def back (s : Nat) : Nat → Bool
  | 0 => true
  | k + 1 => days (civil s).1 (civil s).2.1 (civil s).2.2 == s && back (s + 1) k

/-! Every day of 1970 to 2105 comes back to itself through its date: 34
leap cycles of four years, one theorem each, 2100 (no leap day) inside. -/

set_option maxRecDepth 20000 in
theorem round_trip_1970 : back 0 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_1974 : back 1461 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_1978 : back 2922 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_1982 : back 4383 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_1986 : back 5844 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_1990 : back 7305 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_1994 : back 8766 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_1998 : back 10227 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2002 : back 11688 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2006 : back 13149 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2010 : back 14610 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2014 : back 16071 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2018 : back 17532 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2022 : back 18993 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2026 : back 20454 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2030 : back 21915 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2034 : back 23376 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2038 : back 24837 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2042 : back 26298 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2046 : back 27759 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2050 : back 29220 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2054 : back 30681 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2058 : back 32142 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2062 : back 33603 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2066 : back 35064 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2070 : back 36525 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2074 : back 37986 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2078 : back 39447 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2082 : back 40908 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2086 : back 42369 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2090 : back 43830 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2094 : back 45291 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2098 : back 46752 1461 = true := by decide

set_option maxRecDepth 20000 in
theorem round_trip_2102 : back 48213 1461 = true := by decide

end Lonewolf.Time
