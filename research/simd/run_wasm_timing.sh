#!/bin/bash
# Locked Node timing of the wasm module (core 3, one flock per dataset).
cd "$(dirname "$0")/../.."
W=$1; D=third_party/tdoku/data
run() { flock /tmp/sudoku-bench.lock taskset -c 3 node research/simd/wasm/bench.mjs $W $1 $2 $3 7; }
run $D/puzzles0_kaggle 50000 2
run $D/puzzles0_kaggle 50000 1
run $D/puzzles2_17_clue 49158 2
run $D/puzzles1_unbiased 50000 2
run $D/puzzles8_gen_puzzles 50000 2
run $D/puzzles7_serg_benchmark 10000 2
run $D/puzzles6_forum_hardest_1106 375 2
echo WASM-DONE
