#!/bin/bash
# third timing batch: AVX-512 back end (f_pz*) next to the AVX2 one and tdoku_port
cd /home/user/sudoku-solver-rust
H=${HBIN:-target/research-heuristics-c/release/research-heuristics}
D=third_party/tdoku/data
R=research/heuristics/results
TAG=${1:-r1}
S=tdoku_port,f_pr,f_pz,f_pz2,f_pz2_fail1,f_pz2_w120f
flock /tmp/sudoku-bench.lock $H run --solvers $S --datasets puzzles6_forum_hardest_1106=$D/puzzles6_forum_hardest_1106,puzzles3_magictour_top1465=$D/puzzles3_magictour_top1465 --limits 1,2 --n 10000 --passes 7 --min-time-ms 300 --out $R/z1_$TAG.jsonl > $R/z1_$TAG.txt 2>&1
flock /tmp/sudoku-bench.lock $H run --solvers $S --datasets puzzles7_serg_benchmark=$D/puzzles7_serg_benchmark --limits 1,2 --n 10000 --passes 7 --min-time-ms 300 --out $R/z2_$TAG.jsonl > $R/z2_$TAG.txt 2>&1
flock /tmp/sudoku-bench.lock $H run --solvers $S --datasets "puzzles5_forum_hardest_1905_11+=$D/puzzles5_forum_hardest_1905_11+" --limits 1,2 --n 3000 --passes 5 --min-time-ms 300 --out $R/z3_$TAG.jsonl > $R/z3_$TAG.txt 2>&1
flock /tmp/sudoku-bench.lock $H run --solvers $S --datasets puzzles2_17_clue=$D/puzzles2_17_clue,puzzles8_gen_puzzles=$D/puzzles8_gen_puzzles,puzzles0_kaggle=$D/puzzles0_kaggle --limits 1,2 --n 50000 --passes 5 --min-time-ms 300 --out $R/z4_$TAG.jsonl > $R/z4_$TAG.txt 2>&1
if [ "$TAG" = r1 ]; then
flock /tmp/sudoku-bench.lock $H run --solvers f_pz,f_pz2,f_pz2_fail1,f_pz2_w120f --datasets props=bench/data/props --limits 1,2 --passes 3 --min-time-ms 100 --out $R/props3.jsonl > $R/props3.txt 2>&1
flock /tmp/sudoku-bench.lock $H run --solvers tdoku_port,f_pz2_fail1,f_pz2_w120f --datasets mixed=bench/data/mixed,puzzles1_unbiased=$D/puzzles1_unbiased --limits 2 --n 20000 --passes 5 --min-time-ms 300 --out $R/z5_$TAG.jsonl > $R/z5_$TAG.txt 2>&1
fi
echo done > $R/time3_$TAG.done
