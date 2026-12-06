#!/usr/bin/env bash
# Build Schoku (github.com/Mart1nSchulz/Schoku, branch speed, pinned commit, GPL-3.0) as a
# linkable solver behind tdoku's benchmark signature. Idempotent: safe to re-run.
#
#   bench/scripts/build_schoku.sh
#
# Produces (under third_party/, which is git-ignored):
#   build/libschoku_native_sealed.a   g++ -O3 -march=native      ("tuned")
#   build/libschoku_v3_sealed.a       g++ -O3 -march=x86-64-v3   ("portable": AVX2, no AVX-512)
#   build/SCHOKU_BUILD.txt            commit, compiler, flags, hashes
# Each archive holds one relocatable object whose only global symbol is OtherSolverSchoku
# (bench/ffi/schoku_adapter.cc, which includes Schoku's unmodified src/schoku.cpp).
# Link with -lstdc++ (std::chrono clock used by Schoku's own library entry); libgcc supplies
# __cpu_model. No OpenMP runtime is needed: with Schoku's LIB_ONLY switch its main(), the only
# place with OpenMP constructs, is not compiled, and -fopenmp then changes nothing in the
# generated code (checked: identical .text), so it is left out.
#
# Schoku is GPL-3.0 and untrusted third-party code: the archives are for local benchmark
# binaries only, never distributed or committed. Build and run this only where such code may
# run (the benchmark container).
#
# Flags: those of Schoku's own Makefile target schoku_lib.o (-std=gnu++17 -O3 -DNDEBUG
# -DOPT_DGT -DLIB_ONLY -mavx2 -mbmi -mbmi2 -mlzcnt; LIB_ONLY is set by the adapter), plus
# -march and -w. The Makefile's -fopenmp -pthread are omitted, see above.
#
# Environment overrides:
#   THIRD_PARTY_DIR  where codegolf/schoku-src and build/ live   (default <repo>/third_party)
#   BUILD_CPUS       cores used for building                      (default 0-2; core 3 is the timing core)
#   CXX              compiler                                     (default g++, the one Schoku is written for)
#   SCHOKU_DEFS      preprocessor options                         (default "-DNDEBUG -DOPT_DGT")
#   OUT              output directory                             (default $THIRD_PARTY_DIR/build)
#   VARIANTS         "name:march" pairs                           (default "native:native v3:x86-64-v3";
#                    an empty march, e.g. "makefile:", passes no -march: the Makefile's flags as they are)
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
TP=${THIRD_PARTY_DIR:-$ROOT/third_party}
SRC=$TP/codegolf/schoku-src
OUT=${OUT:-$TP/build}
ADAPTER=$ROOT/bench/ffi/schoku_adapter.cc
T="taskset -c ${BUILD_CPUS:-0-2}"
CXX=${CXX:-g++}
SCHOKU_DEFS=${SCHOKU_DEFS:--DNDEBUG -DOPT_DGT}
VARIANTS=${VARIANTS:-native:native v3:x86-64-v3}

SCHOKU_URL=https://github.com/Mart1nSchulz/Schoku
SCHOKU_COMMIT=56a4baba30df830e097b8c369c4dc5d52dc08850

log() { echo "[build_schoku] $*"; }

# ---------------------------------------------------------------------------- 1. source
if [ ! -d "$SRC/.git" ]; then
    log "cloning $SCHOKU_URL (branch speed) @ $SCHOKU_COMMIT"
    mkdir -p "$(dirname "$SRC")"
    $T git clone --quiet --branch speed "$SCHOKU_URL" "$SRC"
    git -C "$SRC" checkout --quiet --detach "$SCHOKU_COMMIT"
fi
head=$(git -C "$SRC" rev-parse HEAD)
[ "$head" = "$SCHOKU_COMMIT" ] || { echo "Schoku is at $head, expected $SCHOKU_COMMIT" >&2; exit 1; }
# The adapter relies on the source being exactly the pinned one: refuse a modified checkout.
dirty=$(git -C "$SRC" status --porcelain --untracked-files=no)
[ -z "$dirty" ] || { echo "Schoku checkout has local changes:" >&2; echo "$dirty" >&2; exit 1; }

# ---------------------------------------------------------------------------- 2. archives
mkdir -p "$OUT"
manifest=$OUT/SCHOKU_BUILD.txt.tmp
trap 'rm -f "$manifest"' EXIT
{
    echo "schoku $SCHOKU_COMMIT ($SCHOKU_URL, branch speed)"
    echo "adapter bench/ffi/schoku_adapter.cc sha256 $(sha256sum "$ADAPTER" | cut -d' ' -f1)"
    echo "source src/schoku.cpp sha256 $(sha256sum "$SRC/src/schoku.cpp" | cut -d' ' -f1)"
    echo "compiler $($CXX --version | head -1)"
} > "$manifest"

mklib() { # variant march
    local variant=$1 march=$2 lib=$OUT/libschoku_$1_sealed.a tmp globals
    local flags=(-std=gnu++17 -O3 ${march:+"-march=$march"} -mavx2 -mbmi -mbmi2 -mlzcnt $SCHOKU_DEFS -w)
    tmp=$(mktemp -d)
    log "compiling ($variant): $CXX ${flags[*]}"
    $T "$CXX" "${flags[@]}" "-DSCHOKU_SRC=\"$SRC/src/schoku.cpp\"" -c "$ADAPTER" -o "$tmp/schoku_adapter.o"
    # "Sealed" as in build_tdoku.sh: one relocatable object in which only the entry point
    # stays global, so Schoku's other names cannot collide with anything else in the binary.
    ld -r "$tmp/schoku_adapter.o" -o "$tmp/schoku_$variant.o"
    objcopy --keep-global-symbol=OtherSolverSchoku "$tmp/schoku_$variant.o"
    globals=$(nm --defined-only -g "$tmp/schoku_$variant.o" | awk '{print $3}' | tr '\n' ' ')
    [ "$globals" = "OtherSolverSchoku " ] || { echo "unexpected global symbols: $globals" >&2; exit 1; }
    if nm -u "$tmp/schoku_$variant.o" | grep -q -e GOMP_ -e omp_; then
        echo "the object references the OpenMP runtime" >&2; exit 1
    fi
    rm -f "$lib"
    (cd "$tmp" && ar rcsD "$lib" "schoku_$variant.o")
    {
        echo "libschoku_${variant}_sealed.a: $CXX ${flags[*]}"
        echo "  sha256 $(sha256sum "$lib" | cut -d' ' -f1)"
        echo "  undefined: $(nm -u "$tmp/schoku_$variant.o" | awk '{print $2}' | tr '\n' ' ')"
    } >> "$manifest"
    rm -rf "$tmp"
    log "wrote $lib"
}
for v in $VARIANTS; do mklib "${v%%:*}" "${v#*:}"; done

mv "$manifest" "$OUT/SCHOKU_BUILD.txt"
log "done; manifest in $OUT/SCHOKU_BUILD.txt"
