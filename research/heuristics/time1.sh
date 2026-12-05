#!/bin/bash
cd /home/user/sudoku-solver-rust
H=target/research-heuristics/release/research-heuristics
C=target/competitors-tuned/release/competitors
D=third_party/tdoku/data
R=research/heuristics/results
S=tdoku_port,f_pr,f_pr_fail1,f_pr_r1f,f_pr_w120f,f_w,f_w_fail1
flock /tmp/sudoku-bench.lock $H run --solvers $S --datasets puzzles6_forum_hardest_1106=$D/puzzles6_forum_hardest_1106,puzzles7_serg_benchmark=$D/puzzles7_serg_benchmark,puzzles3_magictour_top1465=$D/puzzles3_magictour_top1465 --limits 2 --n 10000 --passes 7 --min-time-ms 300 --out $R/a_l2.jsonl > $R/a_l2.txt 2>&1
flock /tmp/sudoku-bench.lock $H run --solvers $S --datasets "puzzles5_forum_hardest_1905_11+=$D/puzzles5_forum_hardest_1905_11+" --limits 2 --n 3000 --passes 5 --min-time-ms 300 --out $R/b1_l2.jsonl > $R/b1_l2.txt 2>&1
flock /tmp/sudoku-bench.lock $H run --solvers $S --datasets puzzles2_17_clue=$D/puzzles2_17_clue,puzzles8_gen_puzzles=$D/puzzles8_gen_puzzles,puzzles0_kaggle=$D/puzzles0_kaggle --limits 2 --n 50000 --passes 5 --min-time-ms 300 --out $R/b2_l2.jsonl > $R/b2_l2.txt 2>&1
flock /tmp/sudoku-bench.lock $C run --solvers tdoku_port,tdoku_cc,tdoku_pr14 --datasets puzzles2_17_clue=$D/puzzles2_17_clue,puzzles8_gen_puzzles=$D/puzzles8_gen_puzzles,puzzles0_kaggle=$D/puzzles0_kaggle --limits 1,2 --n 50000 --passes 5 --min-time-ms 300 --out $R/c2.jsonl > $R/c2.txt 2>&1
flock /tmp/sudoku-bench.lock $H run --solvers $S --datasets puzzles6_forum_hardest_1106=$D/puzzles6_forum_hardest_1106,puzzles7_serg_benchmark=$D/puzzles7_serg_benchmark,puzzles3_magictour_top1465=$D/puzzles3_magictour_top1465 --limits 1 --n 10000 --passes 7 --min-time-ms 300 --out $R/a_l1.jsonl > $R/a_l1.txt 2>&1
flock /tmp/sudoku-bench.lock $H run --solvers $S --datasets puzzles8_gen_puzzles=$D/puzzles8_gen_puzzles --limits 1 --n 50000 --passes 5 --min-time-ms 300 --out $R/b2_l1.jsonl > $R/b2_l1.txt 2>&1
flock /tmp/sudoku-bench.lock $H run --solvers tdoku_port,f_pr,f_pr_fail1,f_pr_w120f,f_w,f_w_fail1 --datasets props=bench/data/props --limits 1,2 --passes 3 --min-time-ms 100 --out $R/props.jsonl > $R/props.txt 2>&1
echo done > $R/time1.done
