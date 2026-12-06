#!/usr/bin/env bash
# Build Schoku (github.com/Mart1nSchulz/Schoku, branch speed, pinned commit, GPL-3.0) as a
# linkable solver behind tdoku's benchmark signature. Idempotent: safe to re-run.
#
#   bench/scripts/build_schoku.sh
#
# Produces (under third_party/, which is git-ignored):
#   build/libschoku_native_sealed.a   -O3 -march=native      ("tuned")
#   build/libschoku_v3_sealed.a       -O3 -march=x86-64-v3   ("portable": AVX2, no AVX-512)
#   build/SCHOKU_BUILD.txt            commit, compilers, flags, hashes
# Each archive holds three relocatable objects, the same source built three ways:
#   OtherSolverSchoku        g++, the compiler Schoku is written for, with the distribution's defaults
#   OtherSolverSchokuClang   clang++, the compiler of the other C/C++ solvers in the field
#   OtherSolverSchokuPlain   g++ without the hardening that Ubuntu's g++ switches on by default
# Each object's only global symbol is its entry point (bench/ffi/schoku_adapter.cc, which
# includes Schoku's unmodified src/schoku.cpp).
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
#   CXX, CLANGXX     the two compilers                            (default g++ and clang++)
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
CLANGXX=${CLANGXX:-clang++}
# Ubuntu's g++ adds hardening by default (stack protector, stack clash protection, control-flow
# protection, _FORTIFY_SOURCE); clang++ here does not. The "plain" build switches it off.
PLAIN="-fno-stack-protector -fno-stack-clash-protection -fcf-protection=none -U_FORTIFY_SOURCE"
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
{
    echo "schoku $SCHOKU_COMMIT ($SCHOKU_URL, branch speed)"
    echo "adapter bench/ffi/schoku_adapter.cc sha256 $(sha256sum "$ADAPTER" | cut -d' ' -f1)"
    echo "source src/schoku.cpp sha256 $(sha256sum "$SRC/src/schoku.cpp" | cut -d' ' -f1)"
} > "$manifest"

# clang has no OpenMP header in this toolchain; Schoku includes <omp.h> and, with LIB_ONLY,
# uses nothing from it, so clang gets an empty stand-in on its include path.
STUB=$(mktemp -d)
: > "$STUB/omp.h"
trap 'rm -f "$manifest"; rm -rf "$STUB"' EXIT

mklib() { # variant march
    local variant=$1 march=$2 lib=$OUT/libschoku_$1_sealed.a tmp globals cxx entry obj
    local flags=(-std=gnu++17 -O3 ${march:+"-march=$march"} -mavx2 -mbmi -mbmi2 -mlzcnt $SCHOKU_DEFS -w)
    tmp=$(mktemp -d)
    echo "libschoku_${variant}_sealed.a: ${flags[*]}" >> "$manifest"
    # One object per compiler, "sealed" as in build_tdoku.sh: a relocatable object in which
    # only the entry point stays global, so Schoku's other names cannot collide with
    # anything else in the binary (or with the other compiler's copy).
    for triple in "$CXX:OtherSolverSchoku:" "$CLANGXX:OtherSolverSchokuClang:" "$CXX:OtherSolverSchokuPlain:$PLAIN"; do
        IFS=: read -r cxx entry extra <<< "$triple"
        obj=schoku_${variant}_$entry.o
        log "compiling ($variant, $entry): $cxx ${flags[*]} $extra"
        # shellcheck disable=SC2086
        $T "$cxx" "${flags[@]}" $extra -idirafter "$STUB" "-DSCHOKU_ENTRY=$entry" "-DSCHOKU_SRC=\"$SRC/src/schoku.cpp\"" \
            -c "$ADAPTER" -o "$tmp/adapter.o"
        # --force-group-allocation: template code sits in COMDAT groups, of which a linker keeps
        # one copy per name; both compilers' objects must keep their own.
        ld -r --force-group-allocation "$tmp/adapter.o" -o "$tmp/$obj"
        objcopy --keep-global-symbol="$entry" "$tmp/$obj"
        globals=$(nm --defined-only -g "$tmp/$obj" | awk '{print $3}' | tr '\n' ' ')
        [ "$globals" = "$entry " ] || { echo "unexpected global symbols: $globals" >&2; exit 1; }
        if nm -u "$tmp/$obj" | grep -q -e GOMP_ -e omp_; then
            echo "the object references the OpenMP runtime" >&2; exit 1
        fi
        {
            echo "  $entry: $($cxx --version | head -1)${extra:+, extra flags: $extra}"
            echo "    object sha256 $(sha256sum "$tmp/$obj" | cut -d' ' -f1)"
            echo "    undefined: $(nm -u "$tmp/$obj" | awk '{print $2}' | tr '\n' ' ')"
        } >> "$manifest"
        rm -f "$tmp/adapter.o"
    done
    rm -f "$lib"
    (cd "$tmp" && ar rcsD "$lib" $(ls | LC_ALL=C sort))
    echo "  archive sha256 $(sha256sum "$lib" | cut -d' ' -f1)" >> "$manifest"
    rm -rf "$tmp"
    log "wrote $lib"
}
for v in $VARIANTS; do mklib "${v%%:*}" "${v#*:}"; done

mv "$manifest" "$OUT/SCHOKU_BUILD.txt"
log "done; manifest in $OUT/SCHOKU_BUILD.txt"
