#!/bin/bash
# Build the wasm module twice: with simd128 and without. Output: engine/npm/*.wasm
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"; cd "$ROOT"
build() { # name rustflags
  RUSTFLAGS="$2" taskset -c 0-2 cargo build --release --target wasm32-unknown-unknown -p sudoku-engine-wasm --target-dir "target/wasm-$1" 2>&1 | tail -1
  cp "target/wasm-$1/wasm32-unknown-unknown/release/sudoku_engine_wasm.wasm" "engine/npm/sudoku_engine.$1.wasm"
}
build simd   "-C target-feature=+simd128,+bulk-memory,+sign-ext,+nontrapping-fptoint"
build nosimd "-C target-feature=+bulk-memory,+sign-ext,+nontrapping-fptoint"
ls -l engine/npm/*.wasm
