#!/bin/bash
# Validate engines on the measured datasets through sbench's worker (status must be "ok").
# Not a timing run: core 2, one pass. Usage: validate_ds.sh <limit> <engine,...> [key ...]
cd /home/user/sudoku-solver-rust
B=target/research-sat_cp/release/sat_cp
D=third_party/tdoku/data
L=$1; ENG=${2//,/ }; shift 2
KEYS="$@"; [ -z "$KEYS" ] && KEYS="1106 1905 magic 17 serg"
for k in $KEYS; do
  case $k in
    1106) f=puzzles6_forum_hardest_1106; n=0;;
    1905) f="puzzles5_forum_hardest_1905_11+"; n=3000;;
    magic) f=puzzles3_magictour_top1465; n=0;;
    17) f=puzzles2_17_clue; n=5000;;
    serg) f=puzzles7_serg_benchmark; n=0;;
  esac
  for s in $ENG; do
    taskset -c 0-2 $B worker --solver $s --dataset "$D/$f" --name "$f" --golden "bench/golden/full/$f.sol" --limit $L --n $n \
      --cpu 2 --passes 1 --min-time-ms 1 --warmup 0 --warmup-ms 0 --max-passes 1 --timeout-ms 60000 2>&1 \
      | sed -E 's/.*"status":"([^"]*)".*"solver":"([^"]*)".*"guesses_per_puzzle":([0-9.]*).*/\2 \1 nodes\/puzzle=\3/' | cut -c1-160 | sed "s/^/$k limit=$L /"
  done
done
