#!/bin/bash
# first matrix, one invocation: usage m1.sh <inv tag>
S=/tmp/claude-0/s/643369357025/scratchpad/r4wm
inv=$1
L=lab1
ALL="$L:apex,$L:tdoku_port,$L:tdoku_volume,$L:search_cheap,$L:search_rw120,$L:apex_cheap,$L:apex_rw140,$L:apex_rw160,$L:apex_rw200,$L:apex_rw999,$L:apex_vol,$L:apex_rw120_nob,$L:apex_cheap_nob,$L:apex_rw120_te999,$L:apex_rw120_rp,$L:apex_rw120_cv1,$L:apex_vf2,$L:apex_vf3,$L:apex_vn4,$L:apex_vn8,$L:apex_rw160_cv1,$L:apex_rw120_o40,$L:apex_rw120_b8,$L:apex_burn0,$L:apex_burn1"
$S/hold.sh $S/m1.jsonl $inv mt:1:21,mt:2:21,kag:1:21,kag:2:21,k17:1:15,k17:2:15 "$ALL"
$S/hold.sh $S/m1.jsonl $inv h1106:1:11,h1106:2:9 "$L:apex,$L:tdoku_port,$L:tdoku_volume,$L:apex_cheap,$L:apex_rw140,$L:apex_rw160,$L:apex_rw200,$L:apex_rw999,$L:apex_vol,$L:apex_rw120_te999,$L:apex_rw120_cv1,$L:apex_vf2,$L:apex_vn4,$L:apex_rw160_cv1,$L:apex_burn0,$L:apex_burn1"
$S/hold.sh $S/m1.jsonl $inv h1905:1:9 "$L:apex,$L:tdoku_port,$L:apex_cheap,$L:apex_rw160,$L:apex_rw999,$L:apex_rw120_cv1,$L:apex_vf2,$L:apex_vn4,$L:apex_burn0,$L:apex_burn1"
$S/hold.sh $S/m1.jsonl $inv h1905:2:9 "$L:apex,$L:tdoku_port,$L:apex_cheap,$L:apex_rw160,$L:apex_rw120_cv1,$L:apex_vf2"
echo "done $inv" >> $S/m1.jsonl.err
