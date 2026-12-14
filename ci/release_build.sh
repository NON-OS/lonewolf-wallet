#!/usr/bin/env bash
# LØNEWOLF · the NØNOS shielded pool from a terminal
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Builds the release binary so that two builds of one commit give the same
# bytes, wherever the checkout and the cargo home are and whoever builds:
# the compiler of rust-toolchain.toml, the crates of Cargo.lock and vendor/,
# the time of the commit, and the paths of the checkout and of the cargo
# home replaced in the binary by /lonewolf and /cargo. The release profile
# of Cargo.toml fixes the rest: one codegen unit, LTO, symbols stripped.
# Refuses a binary that still names a path of the build machine, then
# writes target/release/SHA256SUMS and prints it.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$(pwd -P)
export CARGO_HOME=${CARGO_HOME:-$HOME/.cargo}
mkdir -p "$CARGO_HOME"
cargo_home=$(cd "$CARGO_HOME" && pwd -P)
export SOURCE_DATE_EPOCH=${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct 2> /dev/null || echo 0)}
export TZ=UTC LC_ALL=C
export CARGO_TARGET_DIR="$root/target"
# Nothing from the environment may change the profile or the flags.
unset RUSTFLAGS CARGO_BUILD_RUSTFLAGS CARGO_PROFILE_RELEASE_STRIP CARGO_PROFILE_RELEASE_DEBUG
unset CARGO_PROFILE_RELEASE_LTO CARGO_PROFILE_RELEASE_CODEGEN_UNITS CARGO_PROFILE_RELEASE_PANIC
# A cargo config file can change the profile, the linker or the flags, so
# none may be found where cargo looks for one.
dir=$root
while :; do
  for f in "$dir/.cargo/config" "$dir/.cargo/config.toml"; do
    [ -e "$f" ] && { echo "a cargo config file is present: $f"; exit 1; }
  done
  [ "$dir" = / ] && break
  dir=$(dirname "$dir")
done
for f in "$cargo_home/config" "$cargo_home/config.toml"; do
  [ -e "$f" ] && { echo "a cargo config file is present: $f"; exit 1; }
done
# The last matching prefix wins, so the cargo home comes last: it may be
# inside the checkout.
sep=$'\x1f'
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$root=/lonewolf$sep--remap-path-prefix=$cargo_home=/cargo"
cargo build --locked --release
name=lonewolf
[ -f "target/release/$name.exe" ] && name=lonewolf.exe
bin="target/release/$name"

# No path of the build machine may be left in the binary.
for path in /home/ /root/ /Users/ "$root/" "$cargo_home/"; do
  if grep -aqF -- "$path" "$bin"; then
    echo "$bin still names $path"
    exit 1
  fi
done

(cd target/release && sha256sum "$name" > SHA256SUMS)
cat target/release/SHA256SUMS
