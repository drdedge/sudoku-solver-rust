#!/bin/bash
# native control, one invocation (two short lock holds, one per build flavour): usage n.sh <inv tag>
S=/tmp/claude-0/s/643369357025/scratchpad/r4wm
inv=$1
J=mt:1:21,mt:2:21,kag:1:15,kag:2:15,k17:1:15,k17:2:15,h1106:1:15,h1106:2:15,h1905:1:11,h1905:2:11,mtm1:1:15,mtm1:2:15,gen2k:1:15,gen2k:2:15
for f in native x86-64-v3; do
  t0=$(date +%s.%N)
  flock /tmp/sudoku-bench.lock taskset -c 3 $S/nat/target-$f/release/natbench $f $inv $J apex,apex_cheap,apex_w150,tdoku_port >> $S/n.jsonl 2>> $S/n.jsonl.err
  echo "$inv $f wall $(echo "$(date +%s.%N) - $t0" | bc) s" >> $S/n.jsonl.err
done
echo "done $inv" >> $S/n.jsonl.err
