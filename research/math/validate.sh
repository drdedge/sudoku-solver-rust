#!/bin/bash
# Validate engines through sbench's worker (status must be "ok"). Not a timing run.
# Usage: validate.sh <engine,engine,...> [key ...]   keys: props 1106 1905 magic 17 serg gen kaggle unb
cd /home/user/sudoku-solver-rust
B=target/research-math/release/research-math
D=third_party/tdoku/data
ENG=${1//,/ }; shift
KEYS="$@"; [ -z "$KEYS" ] && KEYS="props 1106 1905 magic 17 serg gen kaggle unb"
for k in $KEYS; do
  case $k in
    props) f=props; p=bench/data/props; n=0;;
    1106) f=puzzles6_forum_hardest_1106; n=0;;
    1905) f="puzzles5_forum_hardest_1905_11+"; n=3000;;
    magic) f=puzzles3_magictour_top1465; n=0;;
    17) f=puzzles2_17_clue; n=5000;;
    serg) f=puzzles7_serg_benchmark; n=0;;
    gen) f=puzzles8_gen_puzzles; n=50000;;
    kaggle) f=puzzles0_kaggle; n=20000;;
    unb) f=puzzles1_unbiased; n=20000;;
  esac
  [ $k = props ] || p="$D/$f"
  for s in $ENG; do
    for l in 1 2; do
      taskset -c 0-2 $B worker --solver $s --dataset "$p" --name "$f" --golden "bench/golden/full/$f.sol" --limit $l --n $n \
        --cpu 2 --passes 1 --min-time-ms 1 --warmup 0 --warmup-ms 0 --max-passes 1 --timeout-ms 120000 2>&1 \
        | sed -E 's/.*"status":"([^"]*)".*"solver":"([^"]*)".*"guesses_per_puzzle":([0-9.]*).*/\2 \1 nodes\/puzzle=\3/' | cut -c1-160 | sed "s/^/$k limit=$l /"
    done
  done
done
