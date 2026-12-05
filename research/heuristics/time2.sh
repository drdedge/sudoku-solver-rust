#!/bin/bash
# second timing batch (binary built from the same sources into a second target dir so that the
# first batch's binary was not replaced while it was queued)
cd /home/user/sudoku-solver-rust
H=${HBIN:-target/research-heuristics-b/release/research-heuristics}
D=third_party/tdoku/data
R=research/heuristics/results
TAG=${1:-r1}
S=tdoku_port,f_pr,f_pr2,f_pr_fail1,f_pr_w120f,f_pr2_w120f
flock /tmp/sudoku-bench.lock $H run --solvers $S --datasets puzzles6_forum_hardest_1106=$D/puzzles6_forum_hardest_1106,puzzles3_magictour_top1465=$D/puzzles3_magictour_top1465 --limits 1,2 --n 10000 --passes 7 --min-time-ms 300 --out $R/a2_$TAG.jsonl > $R/a2_$TAG.txt 2>&1
flock /tmp/sudoku-bench.lock $H run --solvers $S --datasets puzzles7_serg_benchmark=$D/puzzles7_serg_benchmark --limits 1,2 --n 10000 --passes 7 --min-time-ms 300 --out $R/a3_$TAG.jsonl > $R/a3_$TAG.txt 2>&1
flock /tmp/sudoku-bench.lock $H run --solvers $S --datasets "puzzles5_forum_hardest_1905_11+=$D/puzzles5_forum_hardest_1905_11+" --limits 1,2 --n 3000 --passes 5 --min-time-ms 300 --out $R/b3_$TAG.jsonl > $R/b3_$TAG.txt 2>&1
if [ "$TAG" = r1 ]; then
flock /tmp/sudoku-bench.lock $H run --solvers tdoku_port,f_pr,f_pr_fail1,f_pr2_w120f --datasets mixed=bench/data/mixed,puzzles1_unbiased=$D/puzzles1_unbiased --limits 2 --n 20000 --passes 5 --min-time-ms 300 --out $R/m1_$TAG.jsonl > $R/m1_$TAG.txt 2>&1
flock /tmp/sudoku-bench.lock $H run --solvers f_pr2,f_pr2_w120f,f_pr2_fail1,f_pr_r1f,f_pr_first8,f_pr_fail2,f_w2,f_w_w120f --datasets props=bench/data/props --limits 1,2 --passes 3 --min-time-ms 100 --out $R/props2.jsonl > $R/props2.txt 2>&1
fi
echo done > $R/time2_$TAG.done
