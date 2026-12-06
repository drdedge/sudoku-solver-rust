#!/bin/bash
# final confirmation on shipping builds (no lab feature), one invocation: usage f.sh <inv tag>
# ship0 = module built from HEAD (1419a9f), new1 = module built with the wasm-only default (tdoku's rule).
S=/tmp/claude-0/s/643369357025/scratchpad/r4wm
inv=$1
O=$S/f.jsonl
V="ship0:apex,new1:apex,ship0:tdoku_port"
$S/hold.sh $O $inv mt:1:21,mt:2:21,kag:1:15,kag:2:15,k17:1:21,k17:2:21,mtp:1:15,mtp:2:15,mtm1:1:15,mtm1:2:15,k17p:1:15,k17p:2:15 "$V"
$S/hold.sh $O $inv h1106:1:15,h1106:2:15,h1106p:1:11,h1106p:2:11,serg2k:1:15,serg2k:2:15,unb2k:1:15,unb2k:2:15,gen2k:1:15,gen2k:2:15 "$V"
$S/hold.sh $O $inv h1905:1:11,h1905:2:11,h1905p:1:9,h1905p:2:9 "$V"
echo "done $inv" >> $O.err
