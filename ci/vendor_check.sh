#!/usr/bin/env bash
# LØNEWOLF · the NØNOS shielded pool from a terminal
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The vendored wallet crates must be, byte for byte, the crates of
# NON-OS/microkernel at the commit in vendor/PIN.
set -euo pipefail
cd "$(dirname "$0")/.."
pin=$(tr -d '[:space:]' < vendor/PIN)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git -C "$work" init -q
git -C "$work" fetch -q --depth 1 https://github.com/NON-OS/microkernel.git "$pin"
for crate in shield_pool_wallet shield_pool_chain nonos_eth_rpc; do
  mkdir -p "$work/$crate"
  git -C "$work" archive FETCH_HEAD "userland/$crate" | tar -x -C "$work/$crate" --strip-components 2
  diff -r "$work/$crate" "vendor/$crate"
  echo "vendor/$crate: the same as microkernel $pin"
done
