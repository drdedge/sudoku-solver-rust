#!/bin/bash
# Code-generation experiments on the copied port (engine name tdoku_var), x86-64-v3, Ir via callgrind.
here=$(cd "$(dirname "$0")" && pwd); cd "$here"
D=/home/user/sudoku-solver-rust/third_party/tdoku/data
for f in "" v_init v_split v_unchecked v_copy "v_init,v_split,v_unchecked,v_copy"; do
  name=code-$(echo "${f:-none}" | tr ',' '+')
  b=$(FEATURES="$f" ./build_variant.sh "$name" x86-64-v3 release) || { echo "VARIANT $name BUILD FAILED"; continue; }
  echo "VARIANT $name features='$f' check: $($b solve --solver tdoku_var --dataset /home/user/sudoku-solver-rust/bench/data/props --limit 2 --quiet 2>&1)"
  ./ir3.sh "$b" tdoku_var
  ./ir.sh "$b" tdoku_var $D/puzzles8_gen_puzzles 2 5000
done
