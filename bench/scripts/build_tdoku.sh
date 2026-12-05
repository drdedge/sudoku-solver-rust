#!/usr/bin/env bash
# Reproducibly build tdoku's run_benchmark with every comparison solver, three ways, plus the
# linkable static libraries of all solvers. Idempotent: safe to re-run.
#
#   bench/scripts/build_tdoku.sh
#
# Produces (all under third_party/, which is git-ignored):
#   tdoku/build_gcc/       gcc,   -O3 -march=native       ("tuned")
#   tdoku/build_clang/     clang, -O3 -march=native       ("tuned")
#   tdoku/build_clang_v3/  clang, -O3 -march=x86-64-v3    ("portable": AVX2, no AVX-512)
#   build/libcompsolvers_native.a + build/native/libsudoku.so   (from build_clang)
#   build/libcompsolvers_v3.a     + build/v3/libsudoku.so       (from build_clang_v3)
#
# Environment overrides:
#   THIRD_PARTY_DIR  where tdoku/ and build/ live      (default <repo>/third_party)
#   BUILD_CPUS       cores used for building           (default 0-2; core 3 is the timing core)
#   JOBS             parallel make jobs                (default 3)
#
# Requirements: git, cmake, make, gcc/g++, clang/clang++, cargo/rustc, curl, unzip, patch,
# and MiniSat headers+library (Ubuntu: `apt-get install minisat`; installed here if missing
# and we are root, otherwise the minisat solvers are left out).
#
# Do not run this while a benchmark is running from these build directories: tdoku's CMake
# writes src/build_info.h into the *source* tree, so configuring one build directory makes
# run_benchmark relink in the others.
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
SCRIPTS=$ROOT/bench/scripts
TP=${THIRD_PARTY_DIR:-$ROOT/third_party}
TDOKU=$TP/tdoku
OUT=$TP/build
BUILD_CPUS=${BUILD_CPUS:-0-2}
JOBS=${JOBS:-3}
T="taskset -c $BUILD_CPUS"

TDOKU_URL=https://github.com/t-dillon/tdoku
TDOKU_COMMIT=af426180dc53aef89b82868e7b3fdfcf42165654
JCZ_ZIP_SHA=ee8912a019625930de585666f93720e51325910e0d339f91f324eaeceb0bbdd3
JCZ_C_PATCHED_SHA=64d28a6528046713417ed954a77dce5a25dcc2aef747aa41ecaf61b5bbc97ffb
JCZ_H_SHA=7505ff7ceae6a603ff56f67bde95bb63e79a22e4640801a806c5aa24fa2c1065

log() { echo "[build_tdoku] $*"; }
sha() { sha256sum "$1" | cut -d' ' -f1; }

# ---------------------------------------------------------------------------- 1. sources
mkdir -p "$TP"
if [ ! -d "$TDOKU/.git" ]; then
    log "cloning $TDOKU_URL @ $TDOKU_COMMIT"
    $T git clone "$TDOKU_URL" "$TDOKU"
    git -C "$TDOKU" checkout --detach "$TDOKU_COMMIT"
fi
head=$(git -C "$TDOKU" rev-parse HEAD)
[ "$head" = "$TDOKU_COMMIT" ] || { echo "tdoku is at $head, expected $TDOKU_COMMIT" >&2; exit 1; }
cd "$TDOKU"
[ -f data/puzzles0_kaggle ] || { log "unpacking data.zip"; unzip -oq data.zip; }
$T git submodule update --init --recursive

# JCZSolve is not in the tree ("copyright unspecified"); tdoku's script downloads the forum
# attachment JCZSolve10.zip over plain HTTP and patches in a guess counter. Verify checksums.
if [ ! -f other/jczsolve/JCZSolve.c ] || [ "$(sha other/jczsolve/JCZSolve.c)" != "$JCZ_C_PATCHED_SHA" ]; then
    log "running other/setup_jczsolve.sh"
    $T bash other/setup_jczsolve.sh
fi
[ "$(sha other/jczsolve/jczsolve.zip)" = "$JCZ_ZIP_SHA" ] || { echo "jczsolve.zip checksum mismatch" >&2; exit 1; }
[ "$(sha other/jczsolve/JCZSolve.c)" = "$JCZ_C_PATCHED_SHA" ] || { echo "JCZSolve.c checksum mismatch" >&2; exit 1; }
[ "$(sha other/jczsolve/JCZSolve.h)" = "$JCZ_H_SHA" ] || { echo "JCZSolve.h checksum mismatch" >&2; exit 1; }

# Our patches to tdoku: build fixes only, listed explicitly. Other files in patches/ (e.g.
# tdoku-first-solution.patch, which changes solver behaviour and belongs to the wasm build's
# private source copy) must NOT be applied to third_party/tdoku.
TDOKU_PATCHES=(0001-tdoku-solver_dpll_triad_scc-include-cstdint.patch)
for p in "${TDOKU_PATCHES[@]/#/$SCRIPTS/patches/}"; do
    [ -e "$p" ] || { echo "missing patch $p" >&2; exit 1; }
    if git apply --reverse --check "$p" 2>/dev/null; then
        log "patch already applied: $(basename "$p")"
    else
        log "applying $(basename "$p")"
        git apply "$p"
    fi
done

# ---------------------------------------------------------------------------- 2. rust_sudoku
# other/setup_rust_sudoku.sh is NOT used: it installs rustc 1.38/1.45/1.47, changes the
# machine-wide default toolchain (`rustup default`) and writes clang-9/10/11 directories that
# do not match our compilers. Instead build the same submodule commit with the installed
# toolchain. CMake looks the library up at other/module_rust_sudoku/$(basename $CC)/libsudoku.so,
# hence the directory names clang/, gcc/ (both = native) and clang-v3/ (x86-64-v3; selected
# with CC=bench/scripts/toolbin/clang-v3, a one-line `exec clang` wrapper).
# The crate is exported to a temporary directory first, because cargo would otherwise treat it
# as a member of our repository's root workspace. The submodule ships no Cargo.lock; ours is
# pinned in bench/scripts/patches/rust_sudoku.Cargo.lock.
RS=$TDOKU/other/module_rust_sudoku
rs_stamp="$(git -C "$RS" rev-parse HEAD) $(rustc --version) $(sha "$SCRIPTS/patches/rust_sudoku.Cargo.lock")"
build_rust() { # variant rustflags
    local dest=$RS/.build-$1 tmp
    if [ -f "$dest/libsudoku.so" ] && [ "$(cat "$dest/stamp" 2>/dev/null)" = "$rs_stamp $2" ]; then
        log "rust_sudoku ($1) up to date"
        return
    fi
    log "building rust_sudoku ($1) with RUSTFLAGS='$2'"
    tmp=$(mktemp -d)
    git -C "$RS" archive HEAD | tar -x -C "$tmp"
    cp "$SCRIPTS/patches/rust_sudoku.Cargo.lock" "$tmp/Cargo.lock"
    # RUSTFLAGS overrides the crate's .cargo/config ([build] rustflags = -C target-cpu=native).
    # --remap-path-prefix keeps the temporary path out of the binary, which makes the .so
    # bit-for-bit reproducible (verified: identical sha256 from two different directories).
    (cd "$tmp" && RUSTFLAGS="$2 --remap-path-prefix=$tmp=/rust_sudoku" CARGO_TARGET_DIR="$tmp/target" \
        $T cargo build --release --locked -j"$JOBS")
    mkdir -p "$dest"
    cp "$tmp/target/release/libsudoku.so" "$dest/libsudoku.so"
    echo "$rs_stamp $2" > "$dest/stamp"
    rm -rf "$tmp"
}
build_rust native "-C target-cpu=native"
build_rust v3 "-C target-cpu=x86-64-v3"
for d in clang gcc; do mkdir -p "$RS/$d"; cp -u "$RS/.build-native/libsudoku.so" "$RS/$d/"; done
mkdir -p "$RS/clang-v3"; cp -u "$RS/.build-v3/libsudoku.so" "$RS/clang-v3/"

# ---------------------------------------------------------------------------- 3. minisat
if [ ! -f /usr/include/minisat/core/Solver.h ] && [ "$(id -u)" = 0 ] && command -v apt-get >/dev/null; then
    log "installing minisat (apt)"
    $T env DEBIAN_FRONTEND=noninteractive apt-get install -y minisat ||
        { $T apt-get update && $T env DEBIAN_FRONTEND=noninteractive apt-get install -y minisat; } || true
fi
# -DALL=on == MINISAT TDEV LHL ZERODOKU FAST_SOLV_9R2 KUDOKU NORVIG BB_SUDOKU FSSS JSOLVE FSSS2
#             JCZSOLVE SK_BFORCE2 RUST_SUDOKU.  GSS is not part of ALL and is added explicitly.
if [ -f /usr/include/minisat/core/Solver.h ]; then
    SOLVER_OPTS=(-DALL=on -DGSS=on)
    HAVE_MINISAT=1
else
    log "WARNING: minisat not available; building without the minisat_* solvers"
    SOLVER_OPTS=(-DTDEV=on -DLHL=on -DZERODOKU=on -DFAST_SOLV_9R2=on -DKUDOKU=on -DNORVIG=on
                 -DBB_SUDOKU=on -DFSSS=on -DJSOLVE=on -DFSSS2=on -DJCZSOLVE=on -DSK_BFORCE2=on
                 -DRUST_SUDOKU=on -DGSS=on)
    HAVE_MINISAT=0
fi

# ---------------------------------------------------------------------------- 4. three builds
# BUILD.sh hardcodes ./build, so call cmake directly. Sequential on purpose (shared
# src/build_info.h); the tuned clang build is configured last so that file ends up matching it.
build() { # dir CC CXX arch
    local dir=$1 cc=$2 cxx=$3 arch=$4
    log "configuring $dir (CC=$cc CXX=$cxx -DOPT=O3 -DARCH=$arch ${SOLVER_OPTS[*]})"
    CC=$cc CXX=$cxx $T cmake -S . -B "$dir" -DCMAKE_BUILD_TYPE= -DCMAKE_EXPORT_COMPILE_COMMANDS=ON \
        -DOPT=O3 -DARCH="$arch" "${SOLVER_OPTS[@]}" > "$dir.cmake.log" 2>&1 ||
        { cat "$dir.cmake.log"; exit 1; }
    mv "$dir.cmake.log" "$dir/cmake.log"
    $T make -C "$dir" -j"$JOBS" VERBOSE=1 run_benchmark run_tests > "$dir/make.log" 2>&1 ||
        { tail -40 "$dir/make.log"; exit 1; }
    "$dir/run_benchmark" -h | grep 'build info' > "$dir/build_info.txt"
    "$dir/run_benchmark" -h | grep -A1 '^solvers:' | tail -1 >> "$dir/build_info.txt"
    # correctness check of every solver on tdoku's test puzzles (not a timing run)
    $T "$dir/run_tests" > "$dir/run_tests.log" 2>&1 || true
    if grep -qv '^PASS: ' "$dir/run_tests.log" || ! grep -q '^PASS: tdoku$' "$dir/run_tests.log"; then
        cat "$dir/run_tests.log"; echo "run_tests failed in $dir" >&2; exit 1
    fi
    log "$dir: $(cat "$dir/build_info.txt" | head -1); $(grep -c '^PASS' "$dir/run_tests.log") solvers pass run_tests"
}
build build_gcc      gcc                           g++     native
build build_clang_v3 "$SCRIPTS/toolbin/clang-v3"   clang++ x86-64-v3
build build_clang    clang                         clang++ native

# ---------------------------------------------------------------------------- 5. static libraries
# All solver objects exactly as linked into run_benchmark, minus run_benchmark's own main().
mkdir -p "$OUT"
mklib() { # build_dir variant rust_dir
    local objdir=$1/CMakeFiles/run_benchmark.dir lib=$OUT/libcompsolvers_$2.a stage o
    stage=$(mktemp -d)
    while IFS= read -r o; do
        case $o in */src/run_benchmark.cc.o) continue ;; esac
        cp "$o" "$stage/$(echo "${o#"$objdir"/}" | tr '/' '_')"
    done < <(find "$objdir" -name '*.o' | LC_ALL=C sort)
    rm -f "$lib"
    (cd "$stage" && ar rcsD "$lib" $(ls | LC_ALL=C sort))
    rm -rf "$stage"
    # "Sealed" variant: the same objects merged into one relocatable object in which only the
    # solver entry points (OtherSolver*, Tdoku*) stay global. The plain archive exports ~225
    # generic C names (solve, Solve, verbose, matrix, p, g, set, clear, ...) that can collide
    # with other C/C++ code linked into the same binary; the sealed one cannot.
    local sealed=$OUT/libcompsolvers_$2_sealed.a tmpo
    tmpo=$(mktemp -d)
    ld -r --whole-archive "$lib" -o "$tmpo/compsolvers_$2.o"
    objcopy -w --keep-global-symbol='OtherSolver*' --keep-global-symbol='Tdoku*' "$tmpo/compsolvers_$2.o"
    rm -f "$sealed"
    (cd "$tmpo" && ar rcsD "$sealed" "compsolvers_$2.o")
    rm -rf "$tmpo"
    mkdir -p "$OUT/$2"
    cp "$RS/$3/libsudoku.so" "$OUT/$2/libsudoku.so"
    log "wrote $lib ($(ar t "$lib" | wc -l) objects), $sealed and $OUT/$2/libsudoku.so"
}
mklib build_clang    native clang
mklib build_clang_v3 v3     clang-v3

# Link + smoke test of both archives (see third_party/build/SYMBOLS.md for the link line).
MINISAT_LIBS=""; MINISAT_DEF=""
[ "$HAVE_MINISAT" = 1 ] && MINISAT_LIBS="-lminisat" || MINISAT_DEF="-DNO_MINISAT"
for v in native v3 native_sealed v3_sealed; do
    arch=${v%_sealed}
    march=native; [ "$arch" = v3 ] && march=x86-64-v3
    # shellcheck disable=SC2086
    $T clang++ -O2 -march=$march -std=gnu++14 -I"$TDOKU/src" $MINISAT_DEF \
        "$SCRIPTS/compsolvers_link_test.cc" "$OUT/libcompsolvers_$v.a" \
        "$OUT/$arch/libsudoku.so" -Wl,-rpath,"$OUT/$arch" $MINISAT_LIBS -o "$OUT/link_test_$v" \
        2> "$OUT/link_test_$v.build.log" || { cat "$OUT/link_test_$v.build.log"; exit 1; }
    $T "$OUT/link_test_$v" > "$OUT/link_test_$v.log" || { cat "$OUT/link_test_$v.log"; exit 1; }
    log "link test ($v) ok"
done

# Behaviour probe (limit handling, solution output, buffer overruns) of every solver entry.
if [ "$HAVE_MINISAT" = 1 ]; then
    DEFS=$(grep -o -- '-D[A-Za-z0-9_]*' build_clang/CMakeFiles/run_benchmark.dir/flags.make | sort -u |
           grep -v -e M32bit -e GCC_POPCNT32 | tr '\n' ' ')
    # shellcheck disable=SC2086
    $T clang++ -O2 -std=gnu++14 -I"$TDOKU/src" $DEFS "$SCRIPTS/compsolvers_probe.cc" \
        "$OUT/libcompsolvers_native.a" "$OUT/native/libsudoku.so" -Wl,-rpath,"$OUT/native" \
        $MINISAT_LIBS -o "$OUT/probe_native" 2> "$OUT/probe_native.build.log" ||
        { cat "$OUT/probe_native.build.log"; exit 1; }
    $T "$OUT/probe_native" > "$OUT/probe_native.log"
    log "probe written to $OUT/probe_native.log"
fi

{
    echo "tdoku $TDOKU_COMMIT"
    git -C "$TDOKU" submodule status --recursive
    gcc --version | head -1; clang --version | head -1; rustc --version; cmake --version | head -1
    for d in build_gcc build_clang build_clang_v3; do echo "$d: $(head -1 "$TDOKU/$d/build_info.txt")"; done
    (cd "$TP" && sha256sum tdoku/build_*/run_benchmark build/*.a build/*/libsudoku.so)
} > "$OUT/BUILD_MANIFEST.txt"
log "done; manifest in $OUT/BUILD_MANIFEST.txt"
