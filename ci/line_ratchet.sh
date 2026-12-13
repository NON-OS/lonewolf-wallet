#!/usr/bin/env bash
# LØNEWOLF · the NØNOS shielded pool from a terminal
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Every Rust file of LØNEWOLF is at most 125 lines.
set -euo pipefail
cd "$(dirname "$0")/.."
over=$(find src -name '*.rs' -exec awk 'END { if (NR > 125) print FILENAME ": " NR " lines" }' {} \;)
if [ -n "$over" ]; then
  echo "$over"
  exit 1
fi
echo "line ratchet: $(find src -name '*.rs' | wc -l) files, none over 125 lines"
