#!/usr/bin/env bash
# Builds tdoku (third_party/tdoku, BSD-2-Clause) to WebAssembly with Emscripten, one .wasm per SSE level.
#
#   bench/scripts/build_tdoku_wasm.sh            # all variants
#   VARIANTS="sse41 avx" bench/scripts/build_tdoku_wasm.sh
#
# Inputs : third_party/tdoku/{src,include} at the pinned commit (never modified),
#          bench/web/native/tdoku_shim.cc, bench/scripts/patches/tdoku-first-solution.patch
# Outputs: bench/web/wasm/tdoku_<variant>.wasm            pristine upstream source
#          bench/web/wasm/tdoku_<variant>_firstsol.wasm   upstream + tdoku-first-solution.patch
#          bench/web/wasm/manifest.json                   flags, sizes, sha256, compiler versions
# Scratch: third_party/tdoku/build_wasm/ (the native build_gcc / build_clang dirs are not touched)
#
# CPU rule of this project: builds are pinned to cores 0-2 (core 3 is reserved for timing runs).
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TDOKU="$ROOT/third_party/tdoku"
BUILD="$TDOKU/build_wasm"
OUT="$ROOT/bench/web/wasm"
SHIM="$ROOT/bench/web/native/tdoku_shim.cc"
PATCH="$ROOT/bench/scripts/patches/tdoku-first-solution.patch"
PIN="taskset -c 0-2"
command -v taskset >/dev/null || PIN=""

# shellcheck disable=SC1091
source "$ROOT/third_party/emsdk/emsdk_env.sh" >/dev/null 2>&1
command -v em++ >/dev/null || { echo "em++ not found; run bench/scripts/setup_web.sh first" >&2; exit 1; }

mkdir -p "$BUILD" "$OUT"
# pristine copy and patched copy of exactly the files the solver needs
for flavour in pristine firstsol; do
  d="$BUILD/src_$flavour"
  rm -rf "$d"; mkdir -p "$d/src" "$d/include"
  cp "$TDOKU"/src/{solver_dpll_triad_simd.cc,util.cc,util.h,simd_vectors.h,bitutil.h} "$d/src/"
  cp "$TDOKU/include/tdoku.h" "$d/include/"
  cp "$TDOKU/LICENSE" "$d/LICENSE"
done
(cd "$BUILD/src_firstsol" && patch -p1 --quiet < "$PATCH")
# the solver sources that are compiled must be byte-identical to the pinned upstream commit
# (another build may have modified OTHER files in the working tree; those are not compiled here)
git -C "$TDOKU" diff --quiet HEAD -- src/solver_dpll_triad_simd.cc src/util.cc src/util.h src/simd_vectors.h src/bitutil.h include/tdoku.h \
  || { echo "third_party/tdoku: solver sources differ from the pinned commit" >&2; exit 1; }

# variant name -> architecture flags. -msimd128 turns on wasm SIMD; the -msse*/-mavx* flags select which
# of Emscripten's x86 intrinsics headers are available and which #ifdef paths tdoku's simd_vectors.h takes.
declare -A FLAGS=(
  [sse2]="-msimd128 -msse2"
  [ssse3]="-msimd128 -mssse3"
  [sse41]="-msimd128 -msse4.1"
  [sse42]="-msimd128 -msse4.2"
  [avx]="-msimd128 -mavx"
  [avx2]="-msimd128 -mavx2"
)
ORDER="sse2 ssse3 sse41 sse42 avx avx2"
VARIANTS="${VARIANTS:-$ORDER}"
COMMON="-O3 -std=c++17 -DNDEBUG"
LINK="--no-entry -sSTANDALONE_WASM=1 -sEXPORTED_FUNCTIONS=_tdoku_solve,_tdoku_solve_batch,_malloc,_free -sALLOW_MEMORY_GROWTH=1 -sINITIAL_MEMORY=33554432"

entries=()
for v in $VARIANTS; do
  for flavour in pristine firstsol; do
    name="tdoku_$v"; [ "$flavour" = firstsol ] && name="tdoku_${v}_firstsol"
    src="$BUILD/src_$flavour"
    log="$BUILD/$name.log"
    echo "== $name: em++ $COMMON ${FLAGS[$v]}"
    # shellcheck disable=SC2086
    if $PIN em++ $COMMON ${FLAGS[$v]} -I "$src/include" -I "$src/src" \
        "$src/src/solver_dpll_triad_simd.cc" "$src/src/util.cc" "$SHIM" \
        -o "$BUILD/$name.wasm" $LINK >"$log" 2>&1; then
      cp "$BUILD/$name.wasm" "$OUT/$name.wasm"
      size=$(stat -c %s "$OUT/$name.wasm")
      sha=$(sha256sum "$OUT/$name.wasm" | cut -d' ' -f1)
      gz=$(gzip -9 -c "$OUT/$name.wasm" | wc -c)
      echo "   ok: $size bytes ($gz gzip -9) sha256 $sha"
      entries+=("{\"file\":\"$name.wasm\",\"variant\":\"$v\",\"flavour\":\"$flavour\",\"built\":true,\"archFlags\":\"${FLAGS[$v]}\",\"bytes\":$size,\"gzipBytes\":$gz,\"sha256\":\"$sha\"}")
    else
      rm -f "$OUT/$name.wasm"
      err=$(grep -m1 -E "error" "$log" | sed 's/\\/\\\\/g; s/"/\\"/g' | cut -c1-300 || true)
      echo "   FAILED to compile (see $log): $err"
      entries+=("{\"file\":\"$name.wasm\",\"variant\":\"$v\",\"flavour\":\"$flavour\",\"built\":false,\"archFlags\":\"${FLAGS[$v]}\",\"error\":\"$err\"}")
    fi
  done
done

emver=$(em++ --version | head -1 | sed 's/"/\\"/g')
clangver=$("$EMSDK/upstream/bin/clang" --version | head -1 | sed 's/"/\\"/g')
tdoku_commit=$(git -C "$TDOKU" rev-parse HEAD)
{
  echo "{"
  echo " \"tdokuCommit\": \"$tdoku_commit\","
  echo " \"emcc\": \"$emver\","
  echo " \"clang\": \"$clangver\","
  echo " \"commonFlags\": \"$COMMON\","
  echo " \"linkFlags\": \"$LINK\","
  echo " \"shimSha256\": \"$(sha256sum "$SHIM" | cut -d' ' -f1)\","
  echo " \"patchSha256\": \"$(sha256sum "$PATCH" | cut -d' ' -f1)\","
  echo " \"builds\": ["
  for i in "${!entries[@]}"; do
    sep=","; [ "$i" -eq $((${#entries[@]} - 1)) ] && sep=""
    echo "  ${entries[$i]}$sep"
  done
  echo " ]"
  echo "}"
} > "$OUT/manifest.json"
echo "wrote $OUT/manifest.json"
