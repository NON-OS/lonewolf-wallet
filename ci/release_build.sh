#!/usr/bin/env bash
# LØNEWOLF · the NØNOS shielded pool from a terminal
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Builds the release binary so that two builds of one commit give the same
# bytes, wherever the checkout and the cargo home are. The paths of both are
# replaced in the binary by /lonewolf and /cargo, and the time is the time
# of the commit. Prints the SHA-256 of the result.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$(pwd -P)
export CARGO_HOME=${CARGO_HOME:-$HOME/.cargo}
mkdir -p "$CARGO_HOME"
cargo_home=$(cd "$CARGO_HOME" && pwd -P)
export SOURCE_DATE_EPOCH=${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct 2> /dev/null || echo 0)}
export TZ=UTC LC_ALL=C
unset RUSTFLAGS
# The last matching prefix wins, so the cargo home comes last: it may be
# inside the checkout.
sep=$'\x1f'
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$root=/lonewolf$sep--remap-path-prefix=$cargo_home=/cargo"
cargo build --locked --release
bin=target/release/lonewolf
[ -f "$bin.exe" ] && bin="$bin.exe"
sha256sum "$bin"
