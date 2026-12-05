#!/bin/bash
# Fetch tdoku at the pinned commit and unpack its datasets, unchanged, verifying every
# byte against bench/data/SHA256SUMS. Idempotent.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
TDOKU_COMMIT=af426180dc53aef89b82868e7b3fdfcf42165654
mkdir -p "$ROOT/third_party"
if [ ! -d "$ROOT/third_party/tdoku/.git" ]; then
  git clone -q https://github.com/t-dillon/tdoku "$ROOT/third_party/tdoku"
fi
cd "$ROOT/third_party/tdoku"
[ "$(git rev-parse HEAD)" = "$TDOKU_COMMIT" ] || git checkout -q "$TDOKU_COMMIT"
[ -f data/puzzles0_kaggle ] || unzip -q -o data.zip
sha256sum --quiet -c "$ROOT/bench/data/SHA256SUMS"
echo "datasets OK (tdoku $TDOKU_COMMIT)"
