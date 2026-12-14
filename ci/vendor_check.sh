#!/usr/bin/env bash
# LØNEWOLF · the NØNOS shielded pool from a terminal
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The vendored wallet crates must be, byte for byte and mode for mode, the
# crates of NON-OS/microkernel at the commit in vendor/PIN, and that commit
# must be on microkernel main. Nothing may swap a crate at build time.
# MICROKERNEL_URL points the check at another copy, for a local test.
set -euo pipefail
cd "$(dirname "$0")/.."
url=${MICROKERNEL_URL:-https://github.com/NON-OS/microkernel.git}
crates="nonos_eth_rpc shield_pool_chain shield_pool_wallet"
pin=$(tr -d '[:space:]' < vendor/PIN)
if ! [[ "$pin" =~ ^[0-9a-f]{40}$ ]]; then
  echo "vendor/PIN is not a full commit id: $pin"
  exit 1
fi

# No build-time substitution of a crate.
if grep -nE '^[[:space:]]*\[(patch|replace)([].]|$)' Cargo.toml; then
  echo "Cargo.toml has a [patch] or [replace] section"
  exit 1
fi
if compgen -G '.cargo/config*' > /dev/null; then
  echo "a .cargo/config file is present"
  exit 1
fi

# No links, and nothing in vendor/ but the pin and the three crates.
links=$(find vendor -type l)
if [ -n "$links" ]; then
  echo "symbolic links in vendor/:"
  echo "$links"
  exit 1
fi
have=$(find vendor -mindepth 1 -maxdepth 1 -printf '%f\n' | sort | tr '\n' ' ')
want=$(printf '%s\n' PIN $crates | sort | tr '\n' ' ')
if [ "$have" != "$want" ]; then
  echo "vendor/ holds: $have"
  echo "expected:      $want"
  exit 1
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git -C "$work" init -q --object-format=sha1
git -C "$work" fetch -q --depth 1 "$url" "$pin"
git -C "$work" update-ref refs/pin FETCH_HEAD
if [ "$(git -C "$work" rev-parse refs/pin)" != "$pin" ]; then
  echo "the fetched commit is not $pin"
  exit 1
fi

# The pin must be history of main, not a side branch.
git -C "$work" fetch -q "$url" main
if ! git -C "$work" merge-base --is-ancestor refs/pin FETCH_HEAD; then
  echo "microkernel $pin is not an ancestor of microkernel main"
  exit 1
fi

# Hash each crate as a git tree in the same object format and compare tree
# ids. A tree id covers every path, blob id and file mode.
for crate in $crates; do
  idx="$work/index.$crate"
  GIT_INDEX_FILE="$idx" git --git-dir="$work/.git" --work-tree="vendor/$crate" \
    -c core.fileMode=true -c core.autocrlf=false -c core.symlinks=true add -A -f .
  got=$(GIT_INDEX_FILE="$idx" git --git-dir="$work/.git" write-tree)
  ref=$(git -C "$work" rev-parse "refs/pin:userland/$crate")
  if [ "$got" != "$ref" ]; then
    echo "vendor/$crate differs from microkernel $pin:"
    diff <(git -C "$work" ls-tree -r "$ref") <(git -C "$work" ls-tree -r "$got") || true
    exit 1
  fi
  echo "vendor/$crate: tree $ref, the same as microkernel $pin"
done
