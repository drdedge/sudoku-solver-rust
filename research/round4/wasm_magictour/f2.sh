#!/bin/bash
# shipping builds on stride samples of the large datasets (see stride.mjs), one invocation: usage f2.sh <inv tag>
S=/tmp/claude-0/s/643369357025/scratchpad/r4wm
inv=$1
O=$S/f2.jsonl
V="ship0:apex,new1:apex,ship0:tdoku_port"
$S/hold.sh $O $inv kags:1:15,kags:2:15,unbs:1:15,unbs:2:15,k17s:1:15,k17s:2:15,sergs:1:15,sergs:2:15,gens:1:15,gens:2:15 "$V"
$S/hold.sh $O $inv h1905s:1:11,h1905s:2:11,h1905fs:1:11,h1905fs:2:11 "$V"
echo "done $inv" >> $O.err
