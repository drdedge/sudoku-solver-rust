#!/bin/bash
# Interleaved A/B timing of several BINARIES (flag / BOLT / code variants), tuned builds, limit 2.
# usage: flock /tmp/sudoku-bench.lock variants_time.sh <reps> <outdir> name=binary:solver[,solver] ...
set -u
ROOT=/home/user/sudoku-solver-rust; cd "$ROOT"
reps=$1; O=$2; shift 2; mkdir -p "$O"
D=third_party/tdoku/data
DS=${DS:-"puzzles0_kaggle:20000 puzzles2_17_clue:10000 puzzles6_forum_hardest_1106:375 puzzles8_gen_puzzles:20000"}
date +"start %T" >&2
for r in $(seq "$reps"); do for v in "$@"; do
  name=${v%%=*}; rest=${v#*=}; bin=${rest%%:*}; solvers=${rest#*:}
  for spec in $DS; do ds=${spec%%:*}; n=${spec##*:}
    "$bin" run --solvers "$solvers" --datasets "$ds=$D/$ds" --golden-dir bench/golden/full --limits ${LIMIT:-2} --n "$n" \
      --passes 9 --min-time-ms 150 --warmup 2 --warmup-ms 50 --out "$O/$name.jsonl" 2>/dev/null
  done
done; done
date +"end %T" >&2
