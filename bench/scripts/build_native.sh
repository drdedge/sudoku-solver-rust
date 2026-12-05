#!/bin/bash
# Build sbench in the two reported flavours. Each lands in its own target dir so the
# binaries can coexist; the flags are compiled into the binary and written to every row.
#   tuned:    -C target-cpu=native            (this machine only)
#   portable: -C target-cpu=x86-64-v3         (AVX2/BMI2/FMA, no AVX-512; 2013+ CPUs)
# Usage: build_native.sh [tuned|portable|all] [extra cargo args, e.g. --features ffi]
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"; cd "$ROOT"
which="${1:-all}"; shift || true
build() { # tag cpu ffi-flavour
  SBENCH_BUILD_TAG="$1" SBENCH_FFI_FLAVOUR="$3" RUSTFLAGS="-C target-cpu=$2" \
    taskset -c 0-2 cargo build --release --target-dir "target/$1" -p sbench "${@:4}" 2>&1 | tail -1
}
case "$which" in
  tuned)    build tuned native native "$@";;
  portable) build portable x86-64-v3 v3 "$@";;
  all)      build tuned native native "$@"; build portable x86-64-v3 v3 "$@";;
  *) echo "usage: $0 [tuned|portable|all] [cargo args]"; exit 2;;
esac
