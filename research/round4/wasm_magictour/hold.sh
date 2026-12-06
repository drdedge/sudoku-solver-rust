#!/bin/bash
# usage: hold.sh <out.jsonl> <inv tag> <jobs> <solvers> [extra wb.mjs args]
# one flock hold (keep it under about 60 s), timed on core 3
S=/tmp/claude-0/s/643369357025/scratchpad/r4wm
out=$1; inv=$2; jobs=$3; sol=$4; shift 4
flock /tmp/sudoku-bench.lock taskset -c 3 node $S/wb.mjs --inv "$inv" --jobs "$jobs" --solvers "$sol" "$@" >> "$out" 2>> "$out.err"
