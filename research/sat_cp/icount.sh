#!/bin/bash
# Instructions per puzzle under callgrind (x86-64-v3 build; deterministic, no lock).
# Harness start-up is cancelled by differencing --reps 3 against --reps 1.
# Usage: icount.sh <limit> <engine,engine,...> <dataset-file> <n>
cd /home/user/sudoku-solver-rust
B=target/research-sat_cp/v3/release/sat_cp
L=$1; ENG=${2//,/ }; F=$3; N=$4
S=/tmp/claude-0/s/643369357025/scratchpad
for s in $ENG; do
  for r in 1 3; do
    taskset -c 0-2 valgrind --tool=callgrind --callgrind-out-file=$S/cg.$$.out $B solve --solver $s --dataset "$F" --limit $L --quiet --n $N --reps $r 2> $S/cg.$$.err
    eval "i$r=$(grep -E 'Collected' $S/cg.$$.err | awk '{print $4}')"
  done
  np=$(grep -o 'solutions counted: [0-9]*' $S/cg.$$.err | awk '{print $3}')
  n=$N; [ "$n" = 0 ] && n=$(grep -c . "$F")
  python3 -I -c "print('$(basename "$F") limit=$L $s instr/puzzle = %.0f  (n=%d)' % (($i3-$i1)/2/$n, $n))"
done
rm -f $S/cg.$$.out $S/cg.$$.err
