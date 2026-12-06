#!/bin/bash
# candidate matrix, one invocation: usage m3.sh <inv tag>
S=/tmp/claude-0/s/643369357025/scratchpad/r4wm
inv=$1
L=lab4
O=$S/m3.jsonl
V="$L:apex,$L:apex_cheap,$L:apex_w140,$L:apex_w150,$L:apex_w140_cv1,$L:apex_w150_cv1,$L:apex_rw120_cv1,$L:apex_fn4_cv1,$L:tdoku_port"
$S/hold.sh $O $inv mt:1:21,mt:2:21,kag:1:15,kag:2:15,k17:1:21,k17:2:21,mtp:1:15,mtp:2:15,mtm1:1:15,mtm1:2:15,k17p:1:11,k17p:2:11 "$V"
$S/hold.sh $O $inv h1106:1:13,h1106:2:13,h1106p:1:11,h1106p:2:11,h1106top:2:11,mttop:2:11,serg2k:1:11,serg2k:2:11,unb2k:1:11,unb2k:2:11,gen2k:1:11,gen2k:2:11 "$V"
$S/hold.sh $O $inv h1905:1:9,h1905:2:9,h1905p:1:7,h1905p:2:7,h1905top:2:9 "$V"
echo "done $inv" >> $O.err
