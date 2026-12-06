#!/bin/bash
# verification matrix, one invocation: usage m2.sh <inv tag> [module stem, default lab2]
S=/tmp/claude-0/s/643369357025/scratchpad/r4wm
inv=$1
L=${2:-lab2}
O=$S/m2.jsonl
$S/hold.sh $O $inv mt:1:21,mt:2:21,kag:1:21,kag:2:21,k17:1:21,k17:2:21 "$L:apex,ship0:apex,lab1:apex,$L:apex_cheap,$L:tdoku_port,ship0:tdoku_port,$L:tdoku_volume,$L:search_cheap,$L:search_rw120,$L:apex_rw120_cv1,$L:apex_cheap_nob,$L:apex_rw120_nob,$L:apex_rw120_te999,$L:apex_cheap_te999,$L:apex_rw120_rp,$L:apex_cheap_rp,$L:apex_vn8,$L:apex_rw160,$L:apex_rw999,$L:apex_vol,$L:apex_burn0,$L:apex_burn1,$L:apex_rw120_stop1,$L:apex_rw120_stop2,$L:apex_rw120_stop3,$L:apex_rw120_o40,$L:apex_rw120_b8"
$S/hold.sh $O $inv h1106:1:15,h1106:2:13 "$L:apex,ship0:apex,$L:apex_cheap,$L:tdoku_port,$L:tdoku_volume,$L:apex_rw120_cv1,$L:apex_vn8,$L:apex_rw160,$L:apex_rw999,$L:apex_vol,$L:apex_rw120_te999,$L:apex_cheap_te999,$L:apex_cheap_nob,$L:apex_burn0,$L:apex_burn1,$L:apex_rw120_stop3"
$S/hold.sh $O $inv h1905:1:11,h1905:2:11 "$L:apex,ship0:apex,$L:apex_cheap,$L:tdoku_port,$L:apex_rw120_cv1,$L:apex_vn8,$L:apex_rw999,$L:apex_cheap_te999,$L:apex_burn0,$L:apex_burn1,$L:apex_rw120_stop3"
$S/hold.sh $O $inv mtp:1:21,mtp:2:21,mtm1:1:21,mtm1:2:21,k17p:1:15,k17p:2:15 "$L:apex,$L:apex_cheap,$L:tdoku_port,$L:apex_rw120_cv1,$L:apex_vn8,$L:apex_rw999"
$S/hold.sh $O $inv h1106p:1:11,h1106p:2:11,serg2k:1:15,serg2k:2:15,unb2k:1:15,unb2k:2:15,gen2k:1:15,gen2k:2:15,h1905p:1:9,h1905p:2:9 "$L:apex,$L:apex_cheap,$L:tdoku_port,$L:apex_rw120_cv1"
echo "done $inv" >> $O.err
