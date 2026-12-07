#!/bin/bash
# Reproduce every table and figure of BENCHMARK.md and RESULTS.md (native part) from scratch.
# Run on an otherwise idle machine; takes a few hours. The browser tables are produced
# separately (bench/scripts/setup_web.sh, bench/web/run_matrix.mjs; see bench/web/TOOLCHAIN.md).
# Correctness gates the run: if the differential test of the final engine is not clean, no
# timing is taken.
#   SKIP_SETUP=1   skip fetching and building third-party code (already done)
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"; cd "$ROOT"
S=bench/scripts; R=bench/results
log() { echo "$(date -u +%T) $*"; }
if [ -z "${SKIP_SETUP:-}" ]; then
  $S/fetch_data.sh
  $S/build_tdoku.sh
  $S/fetch_competitors.sh
  $S/build_schoku.sh
  $S/make_golden.sh
fi
(cd engine && ./build_wasm.sh && cd npm && node test.mjs)
$S/build_field.sh all
$S/differential.sh
$S/differential_apex.sh || { log "differential test failed: no timing"; exit 1; }
for a in "simd apex" "simd tdoku_port" "nosimd tdoku_port"; do taskset -c 0-2 node $S/differential_wasm.mjs $a; done > $R/differential_wasm.jsonl \
  || { log "wasm differential test failed: no timing"; exit 1; }
LEAD="apex,tdoku_port,tdoku,tdoku_cc_fs,tdoku_pr14,tdoku_pr14_fs,hydrosudoku,fastdoku,sudoku_race"
rm -f $R/native_quick_tuned*.jsonl $R/native_quick_portable*.jsonl $R/native_full_tuned*.jsonl
$S/run_native.sh quick tuned top
PERMUTE=20261205 OUT=$R/native_quick_tuned_permuted.jsonl $S/run_native.sh quick tuned "$LEAD"
$S/run_native.sh quick portable top
for r in 2 3; do                                                            # rounds 2 and 3 of the leaders
  OUT=$R/native_quick_tuned_r$r.jsonl $S/run_native.sh quick tuned "$LEAD"
  PERMUTE=20261205 OUT=$R/native_quick_tuned_permuted_r$r.jsonl $S/run_native.sh quick tuned "$LEAD"
  OUT=$R/native_quick_portable_r$r.jsonl $S/run_native.sh quick portable "$LEAD"
done
$S/run_native.sh full tuned "$LEAD"
for r in 2 3; do OUT=$R/native_full_tuned_r$r.jsonl $S/run_native.sh full tuned "$LEAD"; done
OUT=$R/native_quick_tuned_rest.jsonl $S/run_native.sh quick tuned rest
OUT=$R/native_quick_tuned_gss.jsonl $S/run_native.sh quick tuned gss
for r in "" _r2 _r3; do                                                     # Schoku, three rounds
  OUT=$R/native_quick_tuned_schoku$r.jsonl $S/run_native.sh quick tuned schoku
  PERMUTE=20261205 OUT=$R/native_quick_tuned_permuted_schoku$r.jsonl $S/run_native.sh quick tuned schoku
  OUT=$R/native_quick_portable_schoku$r.jsonl $S/run_native.sh quick portable schoku
done
python3 $S/gss_schoku_facts.py > $R/gss_schoku_facts.md
$S/run_second_machine.sh                                                    # closest builds and Schoku again, with a reversed-order round
python3 $S/cpu207_facts.py > $R/cpu207_facts.md
$S/run_tdoku_bench.sh
python3 $S/make_charts.py
python3 $S/make_benchmark_md.py > BENCHMARK.md
python3 $S/make_results_md.py > RESULTS.md
log done
