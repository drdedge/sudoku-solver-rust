#!/bin/bash
# wall-clock timing (not harness-validated: no golden file) on synthetic sparse multi-solution puzzles
cd /home/user/sudoku-solver-rust
H=target/research-heuristics-b/release/research-heuristics
S=/tmp/claude-0/s/643369357025/scratchpad
for rep in 1 2 3; do
for s in tdoku_port f_pr f_pr_fail1 f_pr2_w120f; do
  for d in sparse12 hard_minus2; do
    t0=$(date +%s%N); taskset -c 3 $H solve --solver $s --dataset $S/$d --limit 2 --quiet --reps 20 2>&1 | tr '\n' ' '; t1=$(date +%s%N)
    echo "$s $d rep$rep wall_ms_per_20reps $(( (t1-t0)/1000000 ))"
  done
done
done
