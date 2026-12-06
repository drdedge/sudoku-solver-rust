#!/bin/bash
# Build our Code Golf entry and the two rival programs that can be run beside it under the
# protocol of bench/CODEGOLF.md (whole-process time on all_17_clue_sudokus.txt):
#   ours    engine/examples/codegolf.rs                    -> $OUT/codegolf_tuned, codegolf_portable
#   tdoku   third_party/tdoku/example/solve.c (BSD-2)      -> $OUT/tdoku_solve_native, tdoku_solve_v3
#   Schoku  github.com/Mart1nSchulz/Schoku, branch speed, pinned commit (GPL-3.0)
#                                                           -> $OUT/schoku
# Schoku is GPL-3.0: it is fetched, built and run as a black box, outside the repository
# tree's tracked files, and none of its code is read for this engine. Rival code is
# untrusted: run this only where such code may run (the benchmark container, WSL).
# Prerequisites: bench/scripts/build_tdoku.sh (fetches third_party/tdoku), clang, g++, cargo.
#   OUT=<dir>     where the binaries go (default third_party/codegolf)
#   BUILD_CPUS    cores used for building (default 0-2)
# After building it downloads the challenge input (if absent), runs every program once and
# prints whether its solutions match the published SHA-256.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"; cd "$ROOT"
OUT="${OUT:-$ROOT/third_party/codegolf}"; mkdir -p "$OUT"
T="taskset -c ${BUILD_CPUS:-0-2}"
SCHOKU_URL=https://github.com/Mart1nSchulz/Schoku
SCHOKU_COMMIT=56a4baba30df830e097b8c369c4dc5d52dc08850
INPUT_URL=https://raw.githubusercontent.com/maxbergmark/sudoku-solver/master/data-sets/all_17_clue_sudokus.txt
SHA=0bc8dda364db7b99f389b42383e37b411d9fa022204d124cb3c8959eba252f05

# ours, two builds
for b in "tuned native" "portable x86-64-v3"; do set -- $b
  RUSTFLAGS="-C target-cpu=$2" $T cargo build --release -p sudoku-engine --example codegolf --target-dir "target/codegolf-$1" 2>&1 | tail -1
  cp "target/codegolf-$1/release/examples/codegolf" "$OUT/codegolf_$1"
done

# tdoku's example, as in its answer (clang -O3), for both instruction sets
TD=third_party/tdoku
[ -f $TD/example/solve.c ] || { echo "run bench/scripts/build_tdoku.sh first" >&2; exit 1; }
for b in "native native" "v3 x86-64-v3"; do set -- $b
  W="$OUT/obj_$1"; mkdir -p "$W"
  for f in solver_dpll_triad_simd util; do
    $T clang++ -std=c++14 -O3 -march=$2 -w -c $TD/src/$f.cc -o "$W/$f.o"
  done
  $T clang -O3 -march=$2 -w -c $TD/example/solve.c -o "$W/solve.o"
  $T clang++ -O3 -o "$OUT/tdoku_solve_$1" "$W/solve.o" "$W/solver_dpll_triad_simd.o" "$W/util.o"
done

# Schoku, flags of its answer (AVX2); -include cerrno is needed by g++ 13 and later
S="$OUT/schoku-src"
[ -d "$S/.git" ] || git clone --quiet --branch speed $SCHOKU_URL "$S"
git -C "$S" checkout --quiet --detach $SCHOKU_COMMIT
[ "$(git -C "$S" rev-parse HEAD)" = $SCHOKU_COMMIT ] || { echo "Schoku: wrong commit" >&2; exit 1; }
$T g++ -std=gnu++17 -O3 -fopenmp -pthread -DNDEBUG -mavx2 -mbmi -mbmi2 -mlzcnt -w -include cerrno "$S/src/schoku.cpp" -o "$OUT/schoku"

# input and one checked run of each
IN="$OUT/all_17_clue_sudokus.txt"
[ -s "$IN" ] || curl -sSL -o "$IN" $INPUT_URL
# tdoku's example reads '.' for an empty cell and no count line (its answer adjusts the input
# with sed in the same way)
DOTS="$OUT/all_17_clue_sudokus.dots.txt"
tail -n +2 "$IN" | tr 0 . > "$DOTS"
TMP="$(mktemp -d)"
check() { # label file: compare the solution lines (count line and separators differ between programs)
  if [ "$(sha256sum < "$2" | cut -d' ' -f1)" = $SHA ]; then echo "$1: output matches the published SHA-256"; return; fi
  # tdoku prints puzzle:count:solution, Schoku prints no count line: normalise to puzzle,solution
  if { echo 49151; grep -E '^[0-9.]{81}[,:]' "$2" | sed -E 's/^([0-9.]{81})[,:]([0-9]+:)?([0-9]{81}).*/\1,\3/' | tr . 0; } | sha256sum | grep -q $SHA; then
    echo "$1: solutions match the published SHA-256 after normalising the line format"
  else echo "$1: MISMATCH"; fi
}
"$OUT/codegolf_tuned"    < "$IN" > "$TMP/a"; check codegolf_tuned "$TMP/a"
"$OUT/codegolf_portable" < "$IN" > "$TMP/b"; check codegolf_portable "$TMP/b"
"$OUT/tdoku_solve_native" 1 < "$DOTS" > "$TMP/c"; check tdoku_solve_native "$TMP/c"
"$OUT/tdoku_solve_v3"     1 < "$DOTS" > "$TMP/d"; check tdoku_solve_v3 "$TMP/d"
"$OUT/schoku" -t1 "$IN" "$TMP/e" > /dev/null; check schoku "$TMP/e"
cat <<EOF

Timing (one thread on logical CPU 3, 15 interleaved runs; see bench/CODEGOLF.md):
  python3 bench/scripts/codegolf_time.py 15 3 $IN \\
    ours_tuned="$OUT/codegolf_tuned" ours_portable="$OUT/codegolf_portable" \\
    tdoku_native="$OUT/tdoku_solve_native 1 < $DOTS" tdoku_v3="$OUT/tdoku_solve_v3 1 < $DOTS" \\
    schoku_t1="$OUT/schoku -t1 {in} {out}"
EOF
