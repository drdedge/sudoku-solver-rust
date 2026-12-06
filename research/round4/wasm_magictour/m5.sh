#!/bin/bash
# tail check, one invocation: top deciles by node count, selected with either rule. usage m5.sh <inv tag>
#   *top  = top decile by nodes of apex_cheap at limit 2 (selection biased against the cheap rule)
#   *topv = top decile by nodes of apex_rw120 at limit 2 (selection biased against the volume rule)
S=/tmp/claude-0/s/643369357025/scratchpad/r4wm
inv=$1
L=lab4
O=$S/m5.jsonl
V="$L:apex_rw120,$L:apex_cheap,$L:apex_w150,$L:apex_w140,$L:apex_rw120_cv1,$L:tdoku_port"
$S/hold.sh $O $inv mttop:1:11,mttop:2:11,mttopv:1:11,mttopv:2:11,h1106top:1:11,h1106top:2:11,h1106topv:1:11,h1106topv:2:11,h1905top:1:9,h1905top:2:9,h1905topv:1:9,h1905topv:2:9 "$V"
echo "done $inv" >> $O.err
