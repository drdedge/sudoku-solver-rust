#!/bin/bash
# two more invocations (d, e) of the 17_clue / kaggle page of fb4.sh in both browsers: usage fb5.sh <inv tag>
S=/tmp/claude-0/s/643369357025/scratchpad/r4wm
inv=$1
cd $S
for b in firefox chromium; do
  flock /tmp/sudoku-bench.lock taskset -c 3 node bw.mjs --browser $b --warmms 5000 --inv $inv --jobs k17:1:25,k17:2:25,kag:1:15,kag:2:15,k17p:1:25,k17p:2:25 --solvers "ship0:apex,new1:apex" >> $S/fb3.jsonl 2>> $S/fb3.jsonl.err
done
echo "done5 $inv" >> $S/fb3.jsonl.err
