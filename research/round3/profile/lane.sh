#!/bin/bash
P=/tmp/claude-0/s/643369357025/scratchpad/round3/profile
shift 0
while [ $# -gt 0 ]; do $P/cg.sh $1 $2 $3 $4 $5; shift 5; done
