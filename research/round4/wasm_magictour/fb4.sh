#!/bin/bash
# candidates in the two browsers (lab module), plus a longer look at 17_clue and kaggle on the shipping
# builds; one invocation per browser: usage fb4.sh <inv tag>
S=/tmp/claude-0/s/643369357025/scratchpad/r4wm
inv=$1
V="lab4:apex_rw120,lab4:apex_cheap,lab4:apex_w140,lab4:apex_w150,lab4:apex_rw120_cv1,lab4:tdoku_port"
cd $S
for b in chromium firefox; do
  flock /tmp/sudoku-bench.lock taskset -c 3 node bw.mjs --browser $b --warmms 5000 --inv $inv --jobs mt:1:15,mt:2:15,k17:1:15,k17:2:15 --solvers "$V" >> $S/fb4.jsonl 2>> $S/fb4.jsonl.err
  flock /tmp/sudoku-bench.lock taskset -c 3 node bw.mjs --browser $b --warmms 5000 --inv $inv --jobs h1106:1:11,h1106:2:11,h1905:1:9,h1905:2:9 --solvers "$V" >> $S/fb4.jsonl 2>> $S/fb4.jsonl.err
  flock /tmp/sudoku-bench.lock taskset -c 3 node bw.mjs --browser $b --warmms 5000 --inv $inv --jobs k17:1:25,k17:2:25,kag:1:15,kag:2:15,k17p:1:25,k17p:2:25 --solvers "ship0:apex,new1:apex" >> $S/fb3.jsonl 2>> $S/fb3.jsonl.err
done
echo "done $inv" >> $S/fb4.jsonl.err
