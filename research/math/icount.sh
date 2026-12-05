#!/bin/bash
# Instructions per puzzle under callgrind (x86-64-v3 build; deterministic, no lock).
# Harness start-up is cancelled by differencing --reps 3 against --reps 1.
# Usage: icount.sh <limit> <engine,engine,...> <dataset-file> <n>
cd /home/user/sudoku-solver-rust
B=target/research-math/v3/release/research-math
L=$1; ENG=${2//,/ }; F=$3; N=$4
S=/tmp/claude-0/s/643369357025/scratchpad
mkdir -p $S
for s in $ENG; do
  for r in 1 3; do
    taskset -c 0-2 valgrind --tool=callgrind --callgrind-out-file=$S/cgm.$$.out $B solve --solver $s --dataset "$F" --limit $L --quiet --n $N --reps $r 2> $S/cgm.$$.err
    eval "i$r=$(grep -E 'Collected' $S/cgm.$$.err | awk '{print $4}')"
  done
  n=$N; [ "$n" = 0 ] && n=$(grep -cE "^[0-9.]{81}" "$F")
  python3 -I -c "print('$(basename "$F") limit=$L $s instr/puzzle = %.0f  (n=%d)' % (($i3-$i1)/2/$n, $n))"
done
rm -f $S/cgm.$$.out $S/cgm.$$.err
