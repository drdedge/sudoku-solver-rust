#!/bin/bash
# Regenerate golden answers (solution + solution count with limit 2) for every dataset
# and compare with the frozen hashes in bench/golden/SHA256SUMS.
#   make_golden.sh            verify against frozen hashes
#   make_golden.sh --freeze   (re)write the frozen hashes
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"; cd "$ROOT"
mkdir -p bench/golden/full
for f in third_party/tdoku/data/puzzles* bench/data/mixed bench/data/props; do
  [ -f "$f" ] || continue
  name=$(basename "$f")
  [ -f "bench/golden/full/$name.sol" ] || taskset -c 0-2 target/release/sbench golden --dataset "$f" --out "bench/golden/full/$name.sol" --threads 3
done
cp bench/golden/full/mixed.sol bench/golden/full/props.sol bench/golden/ 2>/dev/null || true
if [ "${1:-}" = "--freeze" ]; then
  (cd bench/golden/full && sha256sum *.sol) > bench/golden/SHA256SUMS
  echo "frozen: bench/golden/SHA256SUMS"
else
  (cd bench/golden/full && sha256sum --quiet -c ../SHA256SUMS) && echo "golden answers match frozen hashes"
fi
