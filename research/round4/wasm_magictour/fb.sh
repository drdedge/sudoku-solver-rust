#!/bin/bash
# browser confirmation on shipping builds, one invocation per browser: usage fb.sh <inv tag>
# (fb.jsonl = the first series, without the 5 s warm-up: Firefox was still compiling its optimised tier
#  during the first job of each page; fb2.jsonl = this script)
S=/tmp/claude-0/s/643369357025/scratchpad/r4wm
inv=$1
O=$S/fb2.jsonl
V="ship0:apex,new1:apex,ship0:tdoku_port"
cd $S
for b in chromium firefox; do
  flock /tmp/sudoku-bench.lock taskset -c 3 node bw.mjs --browser $b --warmms 5000 --inv $inv --jobs mt:1:15,mt:2:15,kag:1:11,kag:2:11,k17:1:11,k17:2:11,mtm1:1:11,mtm1:2:11 --solvers "$V" >> $O 2>> $O.err
  flock /tmp/sudoku-bench.lock taskset -c 3 node bw.mjs --browser $b --warmms 5000 --inv $inv --jobs h1106:1:11,h1106:2:11,h1905:1:9,h1905:2:9 --solvers "$V" >> $O 2>> $O.err
done
echo "done $inv" >> $O.err
