#!/usr/bin/env bash
# LØNEWOLF · the NØNOS shielded pool from a terminal
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Builds the proofs and lists the axioms every theorem rests on. Only the
# three axioms of Lean itself are allowed: no sorry, no native code.
set -euo pipefail
cd "$(dirname "$0")/../formal"
lake build
names=$(grep -ho '^theorem [A-Za-z0-9_]*' Lonewolf/*.lean | awk '{print $2}')
ns() { grep -l "theorem $1\b" Lonewolf/*.lean | head -1 | sed 's|Lonewolf/||; s|\.lean||'; }
{
  echo "import Lonewolf"
  for n in $names; do echo "#print axioms Lonewolf.$(ns "$n").$n"; done
} > /tmp/lonewolf_axioms.lean
out=$(lake env lean /tmp/lonewolf_axioms.lean)
bad=$(echo "$out" | grep -E 'sorryAx|Lean\.ofReduceBool|Lean\.trustCompiler' || true)
if [ -n "$bad" ]; then
  echo "$bad"
  exit 1
fi
echo "lean: $(echo "$names" | wc -w) theorems, none rests on sorry or native code"
