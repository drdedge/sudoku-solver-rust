#!/bin/bash
# hydrosudoku and fastdoku compiled to wasm32 for the browser tables (neither project ships a
# WebAssembly build; see research/competitors/wasm/Cargo.toml). Same target features as our
# own simd build (engine/build_wasm.sh). Output: bench/web/wasm/rivals.wasm (not committed:
# built from third_party/ sources fetched by bench/scripts/fetch_competitors.sh).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"; cd "$ROOT"
RUSTFLAGS="-C target-feature=+simd128,+bulk-memory,+sign-ext,+nontrapping-fptoint" \
  taskset -c 0-2 cargo build --release --target wasm32-unknown-unknown \
  --manifest-path research/competitors/wasm/Cargo.toml --target-dir target/rivals-wasm 2>&1 | tail -1
cp target/rivals-wasm/wasm32-unknown-unknown/release/rivals_wasm.wasm bench/web/wasm/rivals.wasm
sha256sum bench/web/wasm/rivals.wasm
