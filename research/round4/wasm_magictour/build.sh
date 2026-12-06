#!/bin/bash
# usage: build.sh lab|ship <out stem>   (untimed; cores 0-2). Builds the wasm module of the worktree
# with the shipped flags; `lab` adds the experiment-only export make_engine.
set -euo pipefail
WT=/home/user/sudoku-solver-rust/.claude/worktrees/agent-a7660ecf91125bc68
S=/tmp/claude-0/s/643369357025/scratchpad/r4wm
cd $WT
F="-C target-feature=+simd128,+bulk-memory,+sign-ext,+nontrapping-fptoint"
if [ "$1" = lab ]; then
  RUSTFLAGS="$F" taskset -c 0-2 cargo build --release --target wasm32-unknown-unknown -p sudoku-engine-wasm --features lab --target-dir target/wasm-lab 2>&1 | grep -E '^error|^warning: unused|Finished|panicked' || true
  cp target/wasm-lab/wasm32-unknown-unknown/release/sudoku_engine_wasm.wasm $S/$2.wasm
else
  RUSTFLAGS="$F" taskset -c 0-2 cargo build --release --target wasm32-unknown-unknown -p sudoku-engine-wasm --target-dir target/wasm-simd 2>&1 | grep -E '^error|Finished|panicked' || true
  cp target/wasm-simd/wasm32-unknown-unknown/release/sudoku_engine_wasm.wasm $S/$2.wasm
fi
ls -l $S/$2.wasm
