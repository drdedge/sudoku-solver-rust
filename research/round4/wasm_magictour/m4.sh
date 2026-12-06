#!/bin/bash
# rejected-variant matrix (everything that was first screened with one invocation), one invocation:
# usage m4.sh <inv tag>
S=/tmp/claude-0/s/643369357025/scratchpad/r4wm
inv=$1
L=lab4
O=$S/m4.jsonl
V="$L:apex,$L:apex_cheap,$L:apex_rw140,$L:apex_rw160,$L:apex_rw200,$L:apex_rw999,$L:apex_vol,$L:apex_vf2,$L:apex_vf3,$L:apex_vn4,$L:apex_vn8,$L:apex_vn16,$L:apex_vn32,$L:apex_vn64,$L:apex_fn1,$L:apex_fn2,$L:apex_fn4,$L:apex_fn8,$L:apex_fn16,$L:apex_w130,$L:apex_w140,$L:apex_w150,$L:apex_w160,$L:apex_rw160_cv1"
$S/hold.sh $O $inv mt:1:15,mt:2:15,kag:1:9,kag:2:9,k17:1:11,k17:2:11 "$V"
$S/hold.sh $O $inv h1106:1:11,h1106:2:11 "$V"
$S/hold.sh $O $inv h1905:1:9,h1905:2:9 "$V"
echo "done $inv" >> $O.err
