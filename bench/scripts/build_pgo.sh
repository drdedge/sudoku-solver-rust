#!/bin/bash
# Profile-guided build of sbench (tuned or portable flavour).
#   build_pgo.sh <tuned|portable> [engines, default: all built-in] [extra cargo args]
# Output: target/pgo-<flavour>/release/sbench, build tag "<flavour>+pgo".
# Training data is bench/data/props only (10,502 generated puzzles: unique, multi-solution,
# unsolvable). No benchmark dataset is used for training, so the reported tables are not
# measured on the profile's own training input.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"; cd "$ROOT"
flavour="${1:?tuned|portable}"; engines="${2:-}"; shift $(( $# < 2 ? $# : 2 ))
case "$flavour" in tuned) cpu=native;; portable) cpu=x86-64-v3;; *) echo "tuned|portable" >&2; exit 2;; esac
PROFDATA="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/llvm-profdata"
[ -x "$PROFDATA" ] || { echo "run: rustup component add llvm-tools" >&2; exit 1; }
RAW="$ROOT/target/pgo-$flavour/raw"; rm -rf "$RAW"; mkdir -p "$RAW"
SBENCH_BUILD_TAG="$flavour+pgo-gen" RUSTFLAGS="-C target-cpu=$cpu -C profile-generate=$RAW" \
  taskset -c 0-2 cargo build --release --target-dir "target/pgo-$flavour/gen" -p sbench "$@" 2>&1 | tail -1
GEN="target/pgo-$flavour/gen/release/sbench"
[ -n "$engines" ] || engines="$("$GEN" solvers | grep -v '^faithful$' | paste -sd, -)"
for e in ${engines//,/ }; do
  for limit in 1 2; do
    LLVM_PROFILE_FILE="$RAW/$e-$limit-%p.profraw" taskset -c 0-2 "$GEN" solve --solver "$e" --dataset bench/data/props --limit "$limit" --quiet --reps 20 2>/dev/null
  done
done
"$PROFDATA" merge -o "target/pgo-$flavour/merged.profdata" "$RAW"
SBENCH_BUILD_TAG="$flavour+pgo" RUSTFLAGS="-C target-cpu=$cpu -C profile-use=$ROOT/target/pgo-$flavour/merged.profdata" \
  taskset -c 0-2 cargo build --release --target-dir "target/pgo-$flavour" -p sbench "$@" 2>&1 | tail -1
ls -l "target/pgo-$flavour/release/sbench"
