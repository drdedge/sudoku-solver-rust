#!/bin/bash
# Run-to-run spread of ONE fixed binary under different OS-level launch conditions.
# Conditions are interleaved inside one lock hold so drift hits all of them equally.
# usage: noise.sh <reps> <cond,cond,...>     (call under: flock /tmp/sudoku-bench.lock)
set -u
ROOT=/home/user/sudoku-solver-rust; cd "$ROOT"
BIN=${BIN:-$ROOT/target/research-lang_os/tuned/release/lang_os}
SOLVER=${SOLVER:-tdoku_port}
D=third_party/tdoku/data; O=research/lang_os/out/noise${TAG:-}; mkdir -p "$O"
DS=${DS:-"puzzles0_kaggle:20000 puzzles2_17_clue:10000 puzzles6_forum_hardest_1106:375"}
reps=$1; conds=${2//,/ }
SHIM=$ROOT/target/research-lang_os/mlock_shim.so
steal() { awk '/^cpu3 /{print $9}' /proc/stat; }
for r in $(seq "$reps"); do for c in $conds; do
  for spec in $DS; do ds=${spec%%:*}; n=${spec##*:}
    args="run --solvers $SOLVER --datasets $ds=$D/$ds --golden-dir bench/golden/full --limits ${LIMIT:-2} --n $n --passes 9 --min-time-ms 150 --warmup 2 --warmup-ms 50 --out $O/$c.jsonl"
    s0=$(steal)
    case $c in
      base)    "$BIN" $args ;;
      noaslr)  setarch -R "$BIN" $args ;;
      rt)      chrt -f 50 "$BIN" $args ;;
      nice)    nice -n -20 "$BIN" $args ;;
      mlock)   LD_PRELOAD=$SHIM "$BIN" $args ;;
      thpheap) GLIBC_TUNABLES=glibc.malloc.hugetlb=1 "$BIN" $args ;;
      all)     LD_PRELOAD=$SHIM setarch -R chrt -f 50 "$BIN" $args ;;
      env*)    PADDING=$(head -c "${c#env}" /dev/zero | tr '\0' x) "$BIN" $args ;;
      *) echo "unknown condition $c"; exit 2 ;;
    esac 2>/dev/null
    echo "$c $ds steal_ticks=$(( $(steal) - s0 ))" >> "$O/steal.txt"
  done
done; done
