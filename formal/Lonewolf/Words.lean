/-
LØNEWOLF · the NØNOS shielded pool from a terminal
SPDX-License-Identifier: AGPL-3.0-or-later

The recovery words, as src/keys/words.rs draws them.
-/
namespace Lonewolf.Words

/-- The backup check draws a byte, refuses 240 and up, and takes it modulo
24: every one of the 24 places has exactly 10 bytes that pick it. -/
theorem quiz_uniform :
    ∀ r : Fin 24, ((List.range 240).filter (fun b => b % 24 = r.val)).length = 10 := by
  decide

/-- Without the refusal a byte would favour the first 16 places. -/
theorem quiz_needs_refusal :
    ((List.range 256).filter (fun b => b % 24 = 0)).length = 11 ∧
    ((List.range 256).filter (fun b => b % 24 = 23)).length = 10 := by
  decide

set_option exponentiation.threshold 2000000 in
set_option maxRecDepth 100000 in
/-- The tag fixes 12 bits, so a phrase of another wallet passes it with
chance 1 in 4,096; `fresh` tries 1,000,000 draws. The chance that all of them
miss is below 2^-350: (4095/4096)^1000000 · 2^350 < 1. -/
theorem fresh_fails_below_2_pow_350 :
    4095 ^ 1000000 * 2 ^ 350 < 4096 ^ 1000000 := by
  decide

end Lonewolf.Words
