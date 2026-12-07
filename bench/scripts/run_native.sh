#!/bin/bash
# Run the native benchmark matrix through the shared harness and append JSON lines to
# bench/results/native_<profile>_<flavour>.jsonl. One worker process per (solver, dataset,
# mode); every answer is validated against the golden files; the worker pins itself to
# core 3. Each dataset is one lock acquisition, so other jobs can interleave.
#
#   run_native.sh <quick|full> <tuned|portable> [top|rest|gss|schoku|ours|"a,b,c"] [datasets...]
#
# quick: 20,000-puzzle stride samples, 5 passes   (iteration; minutes)
# full:  up to 250,000 puzzles, 9+ passes         (the tables in BENCHMARK.md / RESULTS.md)
# Solver sets:
#   top   our engines + every solver that has ever led a dataset (default)
#   rest  the remaining tdoku comparison solvers (slow ones; capped n)
#   gss   the nine gss configurations beside apex and tdoku (slow ones; capped n)
#   schoku  the four Schoku rows beside apex and tdoku (needs bench/scripts/build_schoku.sh)
#   ours  our engines + upstream tdoku + the four 2026 rivals
# Environment: PERMUTE=<seed> adds --permute (validity-preserving random transform per puzzle),
#              LIMITS=1,2  OUT=<file>  EXTRA="--timeout-ms 5000"
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"; cd "$ROOT"
profile="${1:?quick|full}"; flavour="${2:?tuned|portable}"; set_="${3:-top}"; shift $(( $# < 3 ? $# : 3 ))
BIN="target/field-$flavour/release/competitors"
[ -x "$BIN" ] || { echo "build first: bench/scripts/build_field.sh $flavour" >&2; exit 1; }
D=third_party/tdoku/data
ALL="puzzles0_kaggle puzzles1_unbiased puzzles2_17_clue puzzles3_magictour_top1465 puzzles4_forum_hardest_1905 puzzles5_forum_hardest_1905_11+ puzzles6_forum_hardest_1106 puzzles7_serg_benchmark puzzles8_gen_puzzles"
datasets="${*:-$ALL}"
OURS="$("$BIN" solvers | grep -E '^(faithful|tdoku_port|apex.*)$' | paste -sd, -)"
case "$set_" in
  top)  solvers="$OURS,tdoku,tdoku_cc_fs,tdoku_pr14,tdoku_pr14_fs,hydrosudoku,fastdoku,sudoku_race,rust_sudoku,fsss2,fsss2_locked,sk_bforce2,jczsolve";;
  ours) solvers="$OURS,tdoku,tdoku_pr14,hydrosudoku,fastdoku,sudoku_race";;
  rest) solvers="jsolve,fsss,bb_sudoku,kudoku,fast_solv_9r2,zerodoku,norvig,lhl_sudoku,minisat_minimal,minisat_natural,minisat_complete,minisat_augmented,tdev_dpll_triad,tdev_dpll_triad_scc_i,tdev_dpll_triad_scc_h,tdev_dpll_triad_scc_ih";;
  gss)  solvers="apex,tdoku,gss,gss1,gss2,gss3,gss4,gss5,gss6,gss7,gss8";;
  schoku) solvers="apex,tdoku,tdoku_cc_fs,schoku,schoku_md,schoku_regular,schoku_lib";;
  *)    solvers="$set_";;
esac
case "$profile" in
  quick) args="--n 20000 --passes 5 --min-time-ms 250 --warmup 2 --warmup-ms 100";;
  full)  args="--n 250000 --passes 9 --min-time-ms 1000 --warmup 3 --warmup-ms 300";;
  *) echo "profile must be quick or full" >&2; exit 2;;
esac
[ "$set_" = rest ] || [ "$set_" = gss ] && args="--n 5000 --passes 3 --min-time-ms 200 --warmup 1 --warmup-ms 50 --timeout-ms 5000"
[ -n "${PERMUTE:-}" ] && args="$args --permute $PERMUTE"
OUT="${OUT:-bench/results/native_${profile}_${flavour}.jsonl}"
mkdir -p "$(dirname "$OUT")"
for ds in $datasets; do
  flock /tmp/sudoku-bench.lock "$BIN" run --solvers "$solvers" --datasets "$ds=$D/$ds" \
    --golden-dir bench/golden/full --limits "${LIMITS:-1,2}" $args ${EXTRA:-} --out "$OUT"
done
