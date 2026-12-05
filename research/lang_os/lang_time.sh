#!/bin/bash
# Time the Rust port against C++ tdoku built by clang++ and g++ in ONE binary, one mode per hold.
# usage: flock /tmp/sudoku-bench.lock lang_time.sh <limit> <out.jsonl> [binary] [datasets...]
set -u
ROOT=/home/user/sudoku-solver-rust; cd "$ROOT"
limit=$1; out=$2; BIN=${3:-$ROOT/target/research-lang_os/tuned/release/lang_os}; shift 3 2>/dev/null || shift $#
D=third_party/tdoku/data
DSETS=${*:-"puzzles0_kaggle puzzles1_unbiased puzzles2_17_clue puzzles3_magictour_top1465 puzzles5_forum_hardest_1905_11+ puzzles6_forum_hardest_1106 puzzles7_serg_benchmark puzzles8_gen_puzzles"}
date +"start %T" >&2
for ds in $DSETS; do
  "$BIN" run --solvers ${SOLVERS:-tdoku_port,tdoku_clang_fs,tdoku_gcc_fs,tdoku_clang,tdoku_gcc} --datasets "$ds=$D/$ds" --golden-dir bench/golden/full \
    --limits "$limit" --n 20000 --passes 5 --min-time-ms 200 --warmup 2 --warmup-ms 60 --out "$out"
done
date +"end %T" >&2
