#!/bin/bash
# runall.sh BIN solver
P=/tmp/claude-0/s/643369357025/scratchpad/round3/profile
while read f n; do for L in 1 2; do $P/cg.sh $1 $2 $f $L $n; done; done < $P/sets.txt
