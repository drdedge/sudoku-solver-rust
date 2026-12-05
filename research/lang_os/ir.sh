#!/bin/bash
# Deterministic cost of one pass of <solver> over <n> puzzles of <dataset> at <limit>:
# callgrind totals of a 2-pass run minus a 1-pass run (cancels process start, file loading).
# usage: ir.sh <binary> <solver> <dataset-path> <limit> <n>   ->  "Ir Bc Bcm Bi Bim" per pass
# Not timed: runs on cores 0-2.
bin=$1; solver=$2; ds=$3; limit=$4; n=$5
one() {
  taskset -c 0-2 valgrind --tool=callgrind --branch-sim=yes --callgrind-out-file=/dev/null \
    "$bin" solve --solver "$solver" --dataset "$ds" --limit "$limit" --quiet --n "$n" --reps "$1" 2>&1 \
    | awk '/Collected/ {print $4, $5, $6, $7, $8}'
}
a=$(one 1); b=$(one 2)
echo "$a $b" | awk -v s="$solver" -v d="$(basename "$ds")" -v l="$limit" -v n="$n" \
  '{printf "%s %s limit%s n=%s Ir=%d Bc=%d Bcm=%d Bi=%d Bim=%d Ir/puzzle=%.1f\n", s, d, l, n, $6-$1, $7-$2, $8-$3, $9-$4, $10-$5, ($6-$1)/n}'
