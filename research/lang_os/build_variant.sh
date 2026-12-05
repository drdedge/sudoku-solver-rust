#!/bin/bash
# Build one flag variant of the lang_os harness (x86-64-v3 by default) into its own target dir.
# usage: build_variant.sh <name> <cpu: x86-64-v3|native> <cargo-profile> [extra RUSTFLAGS...]
# Prints the path of the binary. Untimed: cores 0-2.
set -euo pipefail
name=$1; cpu=$2; profile=$3; shift 3
here=$(cd "$(dirname "$0")" && pwd)
T=/home/user/sudoku-solver-rust/target/research-lang_os/var-$name
flav=native; [ "$cpu" = x86-64-v3 ] && flav=v3
cd "$here"
SBENCH_BUILD_TAG="lang_os-$name" SBENCH_FFI_FLAVOUR=$flav RUSTFLAGS="-C target-cpu=$cpu $*" \
  taskset -c 0-2 cargo build --profile "$profile" --features "${FEATURES:-}" --target-dir "$T" >"$here/out/build_$name.log" 2>&1 || { tail -5 "$here/out/build_$name.log" >&2; exit 1; }
echo "$T/$profile/lang_os"
