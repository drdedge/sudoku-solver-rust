#!/bin/bash
# the cells m2.sh left empty on the two hard sets, one invocation: usage m6.sh <inv tag>
S=/tmp/claude-0/s/643369357025/scratchpad/r4wm
inv=$1
L=lab2
O=$S/m6.jsonl
V="$L:apex,$L:tdoku_volume,$L:search_cheap,$L:search_rw120,$L:apex_rw120_nob,$L:apex_cheap_nob,$L:apex_rw120_te999,$L:apex_rw120_rp,$L:apex_cheap_rp,$L:apex_rw120_stop1,$L:apex_rw120_stop2,$L:apex_rw120_o40,$L:apex_rw120_b8"
$S/hold.sh $O $inv h1106:1:11,h1106:2:11 "$V"
$S/hold.sh $O $inv h1905:1:7,h1905:2:7 "$V"
echo "done $inv" >> $O.err
