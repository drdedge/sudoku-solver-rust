#!/usr/bin/env bash
# Generates bench/web/ref/<dataset>.sol with native tdoku (limit 1 for the solution, limit 2 for the count).
# Format: see bench/web/ref/README.md. Idempotent; rebuilds the tiny CLI every time.
#   bench/scripts/make_refs.sh [dataset ...]      (default: the five default benchmark datasets)
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TDOKU="$ROOT/third_party/tdoku"
BUILD="$TDOKU/build_wasm/native_ref"
PIN="taskset -c 0-2"; command -v taskset >/dev/null || PIN=""
mkdir -p "$BUILD" "$ROOT/bench/web/ref"
$PIN clang++ -O3 -march=native -std=c++17 -DNDEBUG -I "$TDOKU/include" -I "$TDOKU/src" \
  "$TDOKU/src/solver_dpll_triad_simd.cc" "$TDOKU/src/util.cc" "$ROOT/bench/web/native/ref_solve.cc" \
  -o "$BUILD/ref_solve"
DATASETS=("$@")
[ ${#DATASETS[@]} -gt 0 ] || DATASETS=(puzzles0_kaggle puzzles2_17_clue puzzles3_magictour_top1465 "puzzles5_forum_hardest_1905_11+" puzzles6_forum_hardest_1106)
for d in "${DATASETS[@]}"; do
  $PIN "$BUILD/ref_solve" "$TDOKU/data/$d" > "$ROOT/bench/web/ref/$d.sol"
done
(cd "$ROOT/bench/web/ref" && sha256sum -- *.sol > SHA256SUMS && wc -l -- *.sol)
