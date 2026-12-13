/-
LØNEWOLF · the NØNOS shielded pool from a terminal
SPDX-License-Identifier: AGPL-3.0-or-later

Amounts, as src/pool/amount.rs computes them.
`units_of` takes a whole number of pool units or refuses; `shown` cuts and
never rounds up.
-/
namespace Lonewolf.Amount

/-- `units_of`: `none` unless `base` is a non-zero multiple of `unit`. -/
def unitsOf (base unit : Nat) : Option Nat :=
  if unit = 0 ∨ base = 0 then none
  else if base % unit = 0 then some (base / unit) else none

/-- What the pool pays out for `units` is exactly what was typed: nothing is
lost and nothing is added. -/
theorem unitsOf_exact {base unit u : Nat} (h : unitsOf base unit = some u) :
    u * unit = base := by
  unfold unitsOf at h
  split at h
  · cases h
  · split at h
    · rename_i hm
      cases h
      have := Nat.div_add_mod base unit
      rw [hm, Nat.add_zero] at this
      rw [Nat.mul_comm]; exact this
    · cases h

/-- A refused amount is one the pool could not hold exactly. -/
theorem unitsOf_none_of_rest {base unit : Nat} (h : base % unit ≠ 0) :
    unitsOf base unit = none := by
  unfold unitsOf; split
  · rfl
  · simp [h]

/-- `shown`: the whole part and the first `places` decimals, cut. -/
def shownValue (base one step : Nat) : Nat :=
  (base / one) * one + ((base % one) / step) * step

/-- What a screen shows is never more than what is held. -/
theorem shown_le (base one step : Nat) : shownValue base one step ≤ base := by
  unfold shownValue
  have h1 := Nat.div_add_mod base one
  have h2 := Nat.div_add_mod (base % one) step
  have : (base % one) / step * step ≤ base % one := by
    rw [Nat.mul_comm]; exact Nat.mul_div_le (base % one) step
  rw [Nat.mul_comm (base / one) one]
  omega

/-- And it is short by less than one shown step. -/
theorem shown_close (base one step : Nat) (hs : 0 < step) :
    base < shownValue base one step + step := by
  unfold shownValue
  have h1 := Nat.div_add_mod base one
  have h2 := Nat.div_add_mod (base % one) step
  have h3 := Nat.mod_lt (base % one) hs
  rw [Nat.mul_comm (base / one) one, Nat.mul_comm ((base % one) / step) step]
  omega

end Lonewolf.Amount
