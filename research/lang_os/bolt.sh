#!/bin/bash
# BOLT (llvm-bolt-18, instrumentation mode: no perf counters in this VM) on the lang_os harness.
# Profile is collected on bench/data/props ONLY (both modes), never on a benchmark dataset.
# usage: bolt.sh <tag> <binary linked with -Wl,--emit-relocs>   -> target/research-lang_os/bolt/lang_os.<tag>.bolt
set -euo pipefail
ROOT=/home/user/sudoku-solver-rust; cd "$ROOT"
tag=$1; b=$2; O=target/research-lang_os/bolt; mkdir -p "$O"
RT=llvm-18/lib/libbolt_rt_instr.a   # resolved by llvm-bolt-18 relative to /usr/lib (Ubuntu packaging quirk)
taskset -c 0-2 llvm-bolt-18 "$b" -instrument -runtime-instrumentation-lib=$RT -instrumentation-file="$ROOT/$O/$tag.fdata" -o "$O/lang_os.$tag.inst" 2>&1 | tail -3
for l in 1 2; do taskset -c 0-2 "$O/lang_os.$tag.inst" solve --solver ${TRAIN_SOLVER:-tdoku_port} --dataset bench/data/props --limit $l --quiet --reps 20; done
ls -la "$O/$tag.fdata"
taskset -c 0-2 llvm-bolt-18 "$b" -data="$O/$tag.fdata" -o "$O/lang_os.$tag.bolt" \
  -reorder-blocks=ext-tsp -reorder-functions=hfsort -split-functions -split-all-cold -split-eh -icf=1 -peepholes=all -dyno-stats 2>&1 \
  | tee "research/lang_os/out/bolt_$tag.log" | grep -E "BOLT-INFO: (.*profile|.*functions|basic block|.*reorder|ICF|.*peephole)|executed (instructions|forward|backward|taken)|taken branches|total branches" | head -30
