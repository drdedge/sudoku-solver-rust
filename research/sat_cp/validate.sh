#!/bin/bash
# Validate every prototype engine on the property corpus at both limits (status must be "ok").
# Not a timing run: pinned to core 2, one pass. Usage: ./validate.sh [engine ...]
cd /home/user/sudoku-solver-rust
B=target/research-sat_cp/release/sat_cp
ENG="$@"
[ -z "$ENG" ] && ENG=$($B solvers | sed -n '/^sc_plain$/,/^hall_gac_pr2$/p')
for s in $ENG; do
  for l in 1 2; do
    taskset -c 0-2 $B worker --solver $s --dataset bench/data/props --name props --golden bench/golden/full/props.sol \
      --limit $l --cpu 2 --passes 1 --min-time-ms 1 --warmup 0 --warmup-ms 0 --max-passes 1 --timeout-ms 60000 --n 0 2>&1 \
      | sed -E 's/.*"status":"([^"]*)".*"solver":"([^"]*)".*/\2 \1/' | cut -c1-200 | sed "s/^/limit=$l /"
  done
done
