#!/bin/bash
# Ir per puzzle of one solver on three datasets (limit 2 and limit 1 on 1106), for flag studies.
B=$1; S=${2:-tdoku_port}; D=/home/user/sudoku-solver-rust/third_party/tdoku/data; here=$(dirname "$0")
"$here/ir.sh" "$B" $S $D/puzzles0_kaggle 2 5000
"$here/ir.sh" "$B" $S $D/puzzles2_17_clue 2 5000
"$here/ir.sh" "$B" $S $D/puzzles6_forum_hardest_1106 2 375
