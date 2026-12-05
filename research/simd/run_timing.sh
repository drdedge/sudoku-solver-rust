#!/bin/bash
# Locked timing series (one flock per dataset, each well under 60 s). Usage: run_timing.sh <binary> <tag> [solvers]
set -u
cd "$(dirname "$0")/../.."
B=$1; TAG=$2; SOLVERS=${3:-tdoku_port,hydrosudoku,fe_y2,fe_z4,fes_y2,fes_z4}
D=third_party/tdoku/data
run() { # name path n limits
  flock /tmp/sudoku-bench.lock $B run --solvers $SOLVERS --datasets $1=$2 --limits $4 --n $3 --passes 5 --min-time-ms 300 --out research/simd/out/$TAG.$1.jsonl 2>&1 | grep -E "status=" 
}
run puzzles0_kaggle $D/puzzles0_kaggle 100000 2,1
run puzzles2_17_clue $D/puzzles2_17_clue 50000 2,1
run puzzles1_unbiased $D/puzzles1_unbiased 50000 2,1
run puzzles8_gen_puzzles $D/puzzles8_gen_puzzles 50000 2,1
run puzzles7_serg_benchmark $D/puzzles7_serg_benchmark 10000 2,1
run props bench/data/props 20000 2,1
run puzzles3_magictour_top1465 $D/puzzles3_magictour_top1465 1465 2
run puzzles6_forum_hardest_1106 $D/puzzles6_forum_hardest_1106 375 2
echo SERIES-DONE
