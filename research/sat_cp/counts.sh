#!/bin/bash
# Deterministic node / propagation counts (no lock needed).
# Usage: counts.sh <limit> <engine,engine,...> [dataset-key ...]   keys: 1106 1905 magic 17 serg kaggle
cd /home/user/sudoku-solver-rust
B=target/research-sat_cp/release/sat_cp
D=third_party/tdoku/data
L=$1; ENG=${2//,/ }; shift 2
KEYS="$@"; [ -z "$KEYS" ] && KEYS="1106 1905 magic 17 serg"
for k in $KEYS; do
  case $k in
    1106) f=$D/puzzles6_forum_hardest_1106; n=0;;
    1905) f="$D/puzzles5_forum_hardest_1905_11+"; n=3000;;
    magic) f=$D/puzzles3_magictour_top1465; n=0;;
    17) f=$D/puzzles2_17_clue; n=5000;;
    serg) f=$D/puzzles7_serg_benchmark; n=0;;
    kaggle) f=$D/puzzles0_kaggle; n=5000;;
  esac
  for s in $ENG; do
    out=$(SC_STATS=1 taskset -c 0-2 $B solve --solver $s --dataset "$f" --limit $L --quiet --n $n 2>&1)
    g=$(echo "$out" | sed -n 's/.*guesses (\([0-9]*\), \([0-9]*\)).*/\1 \2/p')
    x=$(echo "$out" | grep '^\[' | sed -E 's/ [a-z_]+=0\b//g')
    echo "$k limit=$L $s nodes_props= $g $x"
  done
done
