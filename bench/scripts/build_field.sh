#!/bin/bash
# Build the "whole field" benchmark binary in the two reported flavours:
#   target/field-tuned/release/competitors      -C target-cpu=native     / clang -march=native
#   target/field-portable/release/competitors   -C target-cpu=x86-64-v3  / clang -march=x86-64-v3
# It contains our engines, the 2026 rivals (hydrosudoku, fastdoku, tdoku + PR #14, upstream
# C++ tdoku) and, with the comparison archives present, every solver of tdoku's own benchmark.
# Prerequisites: bench/scripts/fetch_data.sh, build_tdoku.sh, fetch_competitors.sh.
# Usage: build_field.sh [tuned|portable|all]
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"; cd "$ROOT/research/competitors"
which="${1:-all}"
feat=""; [ -f "$ROOT/third_party/build/libcompsolvers_native_sealed.a" ] && feat="--features ffi"
build() { # tag cpu ffi-flavour
  SBENCH_BUILD_TAG="$1" SBENCH_FFI_FLAVOUR="$3" RUSTFLAGS="-C target-cpu=$2" \
    taskset -c 0-2 cargo build --release --target-dir "$ROOT/target/field-$1" $feat 2>&1 | tail -1
}
case "$which" in
  tuned)    build tuned native native;;
  portable) build portable x86-64-v3 v3;;
  all)      build tuned native native; build portable x86-64-v3 v3;;
  *) echo "usage: $0 [tuned|portable|all]"; exit 2;;
esac
