/-
LØNEWOLF · the NØNOS shielded pool from a terminal
SPDX-License-Identifier: AGPL-3.0-or-later

Gas, as src/tx/fees.rs, src/tx/gas.rs and src/tx/send.rs compute it.
The fee asked is 2 · base + tip, held to the cap; a base fee above the cap
less the tip is refused before anything is signed.
-/
namespace Lonewolf.Gas

/-- `priced`: the max fee signed, or `none` when the cap is too low now. -/
def priced (base tip cap : Nat) : Option Nat :=
  if base + tip > cap then none else some (min (2 * base + tip) cap)

/-- No transaction is signed with a max fee above the cap the person set. -/
theorem priced_le_cap {base tip cap m : Nat} (h : priced base tip cap = some m) :
    m ≤ cap := by
  unfold priced at h; split at h
  · cases h
  · cases h; exact Nat.min_le_right _ _

/-- And the signed fee covers the block it is priced for, so it can land. -/
theorem priced_covers {base tip cap m : Nat} (h : priced base tip cap = some m) :
    base + tip ≤ m := by
  unfold priced at h; split at h
  · cases h
  · rename_i hc; cases h
    simp only [Nat.le_min]; omega

/-- The gas limit is the estimate and a fifth more, never below it. -/
theorem limit_ge (estimate : Nat) : estimate ≤ estimate * 6 / 5 := by
  omega

/-- What EIP-1559 charges: the used gas at the base fee plus the tip, never
more than the max fee, and the value sent. -/
def charged (used base tip maxFee value : Nat) : Nat :=
  used * min maxFee (base + tip) + value

/-- The "at most" line of a review, gas limit times max fee plus value, is a
true bound: no block, at any base fee, takes more. -/
theorem at_most_bounds (used limit base tip maxFee value : Nat) (hu : used ≤ limit) :
    charged used base tip maxFee value ≤ limit * maxFee + value := by
  unfold charged
  have : used * min maxFee (base + tip) ≤ limit * maxFee :=
    Nat.mul_le_mul hu (Nat.min_le_left _ _)
  omega

end Lonewolf.Gas
