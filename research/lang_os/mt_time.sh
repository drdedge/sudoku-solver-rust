#!/bin/bash
# Multi-thread batch throughput (separate category). Uses ALL four vCPUs: cores 0-2 are shared
# with other agents' untimed work, so T>1 rows are lower bounds. Call under the bench lock.
ROOT=/home/user/sudoku-solver-rust; cd "$ROOT"; D=third_party/tdoku/data; G=bench/golden/full
M=target/research-lang_os/tuned/release/mt
date +"start %T load=$(cut -d' ' -f1-3 /proc/loadavg)" >&2
for spec in puzzles0_kaggle:0:9:1 puzzles2_17_clue:0:9:1 puzzles5_forum_hardest_1905_11+:10000:5:1 puzzles6_forum_hardest_1106:0:9:16; do
  IFS=: read ds n reps inner <<< "$spec"
  $M --solver tdoku_port --dataset $D/$ds --golden $G/$ds.sol --limit 2 --n $n --reps $reps --inner $inner --threads 1,2,3,4
done
date +"end %T load=$(cut -d' ' -f1-3 /proc/loadavg)" >&2
