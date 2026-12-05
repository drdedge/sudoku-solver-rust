#!/bin/bash
# Instruction-count matrix: Rust port vs C++ (clang, gcc), x86-64-v3 build, both modes.
B=${1:-/home/user/sudoku-solver-rust/target/research-lang_os/v3/release/lang_os}
SOLVERS=${2:-"tdoku_port tdoku_clang_fs tdoku_gcc_fs tdoku_clang tdoku_gcc"}
D=/home/user/sudoku-solver-rust/third_party/tdoku/data
here=$(dirname "$0")
for spec in puzzles0_kaggle:5000 puzzles1_unbiased:5000 puzzles2_17_clue:5000 puzzles3_magictour_top1465:1465 \
            puzzles5_forum_hardest_1905_11+:2000 puzzles6_forum_hardest_1106:375 puzzles7_serg_benchmark:5000 puzzles8_gen_puzzles:5000; do
  ds=${spec%%:*}; n=${spec##*:}
  for l in 1 2; do for s in $SOLVERS; do "$here/ir.sh" "$B" "$s" "$D/$ds" "$l" "$n"; done; done
done
