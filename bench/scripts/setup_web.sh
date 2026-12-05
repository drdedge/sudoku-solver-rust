#!/usr/bin/env bash
# Reproduces the toolchain of the open browser benchmark (bench/web). Idempotent: every step checks
# what is already there and does nothing if the pinned version is in place.
#
#   bench/scripts/setup_web.sh              # everything
#   SKIP_APT=1 bench/scripts/setup_web.sh   # no apt (no WebKitGTK); Chromium + Firefox only
#
# What it installs / builds (exact versions are documented in bench/web/TOOLCHAIN.md):
#   1. Emscripten via emsdk, pinned            -> third_party/emsdk            (NOT the apt package)
#   2. stock Mozilla Firefox release, pinned   -> third_party/firefox          (sha256 verified)
#   3. WebKitGTK MiniBrowser + Xvfb via apt    (JavaScriptCore engine; this is NOT Safari)
#   4. esbuild (build tool)                    -> bench/web/tools/node_modules     (npm ci --ignore-scripts)
#   5. the npm competitor packages             -> bench/web/vendor/node_modules    (npm ci --ignore-scripts)
#   6. tdoku -> wasm, reference solutions, browser bundles of the competitor packages
# Chromium is NOT installed here: the image ships Playwright's full Chromium under /opt/pw-browsers
# and run.mjs starts that binary directly (no Playwright, no driver). Set CHROMIUM_BIN to use another.
#
# SECURITY: the npm competitor packages are untrusted. They are installed with --ignore-scripts, never
# require()d in Node, bundled as text by esbuild and executed only inside a browser Worker.
#
# CPU rule of this project: installs and builds are pinned to cores 0-2 (core 3 is for timing runs).
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TP="$ROOT/third_party"
PIN="taskset -c 0-2"; command -v taskset >/dev/null || PIN=""

EMSDK_VERSION="7.0.3"
EMSDK_COMMIT="6f5f24bb9f054458008a460357f4c012f5808513"          # tag 7.0.3 of emscripten-core/emsdk
EMSDK_RELEASE="releases-2762556ab2453559dda8ae47fd0649e65afcf424-64bit"
FIREFOX_VERSION="161.0.1"
FIREFOX_URL="https://archive.mozilla.org/pub/firefox/releases/${FIREFOX_VERSION}/linux-x86_64/en-US/firefox-${FIREFOX_VERSION}.tar.xz"
FIREFOX_SHA256="9ea2b36e5d7e5d2b73893d632dee3a74a6d3f35216a2f609b938cb1a8f5f91e9"   # = Mozilla's SHA256SUMS entry
TDOKU_COMMIT="af426180dc53aef89b82868e7b3fdfcf42165654"

say() { printf '\n== %s\n' "$*"; }
mkdir -p "$TP"

# ---------------------------------------------------------------- 1. Emscripten (emsdk)
say "Emscripten $EMSDK_VERSION via emsdk"
if [ ! -d "$TP/emsdk/.git" ]; then
  $PIN git clone --depth 1 --branch "$EMSDK_VERSION" https://github.com/emscripten-core/emsdk "$TP/emsdk"
fi
have=$(git -C "$TP/emsdk" rev-parse HEAD)
[ "$have" = "$EMSDK_COMMIT" ] || { echo "third_party/emsdk is at $have, expected $EMSDK_COMMIT" >&2; exit 1; }
if [ "$(cat "$TP/emsdk/upstream/.emsdk_version" 2>/dev/null || true)" != "$EMSDK_RELEASE" ]; then
  (cd "$TP/emsdk" && $PIN ./emsdk install "$EMSDK_VERSION" && $PIN ./emsdk activate "$EMSDK_VERSION")
else
  echo "already installed: $EMSDK_RELEASE"
fi

# ---------------------------------------------------------------- 2. Firefox (stock Mozilla release)
say "Firefox $FIREFOX_VERSION (Mozilla release tarball)"
if ! grep -qx "Version=$FIREFOX_VERSION" "$TP/firefox/application.ini" 2>/dev/null; then
  dl="$TP/.downloads"; mkdir -p "$dl"
  tarball="$dl/firefox-$FIREFOX_VERSION.tar.xz"
  [ -f "$tarball" ] || $PIN curl --fail --location --silent --show-error -o "$tarball" "$FIREFOX_URL"
  echo "$FIREFOX_SHA256  $tarball" | sha256sum --check --strict -
  rm -rf "$TP/firefox"
  $PIN tar -xJf "$tarball" -C "$TP"          # the archive contains a single top-level directory "firefox"
  rm -f "$tarball"; rmdir "$dl" 2>/dev/null || true
else
  echo "already installed: $(grep -E '^(Version|BuildID)=' "$TP/firefox/application.ini" | tr '\n' ' ')"
fi

# ---------------------------------------------------------------- 3. WebKitGTK MiniBrowser (NOT Safari)
say "WebKitGTK MiniBrowser + Xvfb (apt)"
MINI=/usr/lib/x86_64-linux-gnu/webkit2gtk-4.1/MiniBrowser
if [ -x "$MINI" ] && command -v xvfb-run >/dev/null; then
  echo "already installed: $(dpkg-query -W -f='${Package} ${Version}; ' libwebkit2gtk-4.1-0 libjavascriptcoregtk-4.1-0 xvfb 2>/dev/null)"
elif [ "${SKIP_APT:-0}" = 1 ]; then
  echo "SKIP_APT=1: not installing; --browser webkitgtk will not be available"
elif [ "$(id -u)" != 0 ]; then
  echo "not root: run 'apt-get install -y --no-install-recommends libwebkit2gtk-4.1-0 xvfb xauth' yourself; --browser webkitgtk is unavailable until then"
else
  # the distribution's current build is installed (apt cannot pin an exact historical version without a
  # snapshot mirror); the version actually used is written into every result file and TOOLCHAIN.md
  DEBIAN_FRONTEND=noninteractive $PIN apt-get install -y --no-install-recommends libwebkit2gtk-4.1-0 xvfb xauth
fi

# ---------------------------------------------------------------- 4+5. npm: build tool and competitor packages
say "npm ci --ignore-scripts (esbuild; competitor packages as inert files)"
for d in tools vendor; do
  if [ ! -d "$ROOT/bench/web/$d/node_modules" ] || [ "$ROOT/bench/web/$d/package-lock.json" -nt "$ROOT/bench/web/$d/node_modules/.package-lock.json" ]; then
    (cd "$ROOT/bench/web/$d" && $PIN npm ci --ignore-scripts --no-audit --no-fund)
  else
    echo "bench/web/$d/node_modules is up to date with its package-lock.json"
  fi
done

# ---------------------------------------------------------------- 6. tdoku checkout, wasm builds, references, bundles
say "tdoku at $TDOKU_COMMIT"
if [ ! -d "$TP/tdoku/.git" ]; then
  $PIN git clone https://github.com/t-dillon/tdoku "$TP/tdoku"
  git -C "$TP/tdoku" checkout --quiet "$TDOKU_COMMIT"
fi
have=$(git -C "$TP/tdoku" rev-parse HEAD)
[ "$have" = "$TDOKU_COMMIT" ] || { echo "third_party/tdoku is at $have, expected $TDOKU_COMMIT" >&2; exit 1; }

say "tdoku -> wasm (every SSE level)"
# up to date = every file listed in the manifest exists with the recorded sha256, and the manifest is
# newer than the build script, the shim and the patch (FORCE=1 rebuilds everything)
wasm_ok() {
  local m="$ROOT/bench/web/wasm/manifest.json"
  [ -f "$m" ] || return 1
  for f in "$ROOT/bench/scripts/build_tdoku_wasm.sh" "$ROOT/bench/web/native/tdoku_shim.cc" "$ROOT/bench/scripts/patches/tdoku-first-solution.patch"; do
    [ "$m" -nt "$f" ] || return 1
  done
  grep -q "\"tdokuCommit\": \"$TDOKU_COMMIT\"" "$m" || return 1
  node -e '
    const fs = require("fs"), path = require("path"), crypto = require("crypto");
    const dir = process.argv[1], m = JSON.parse(fs.readFileSync(path.join(dir, "manifest.json"), "utf8"));
    for (const b of m.builds) {
      if (!b.built) process.exit(1);
      const f = path.join(dir, b.file);
      if (!fs.existsSync(f) || crypto.createHash("sha256").update(fs.readFileSync(f)).digest("hex") !== b.sha256) process.exit(1);
    }' "$ROOT/bench/web/wasm"
}
if [ "${FORCE:-0}" != 1 ] && wasm_ok; then
  echo "bench/web/wasm/*.wasm match bench/web/wasm/manifest.json (FORCE=1 to rebuild)"
else
  "$ROOT/bench/scripts/build_tdoku_wasm.sh"
fi

say "reference solutions (native tdoku)"
if [ -f "$ROOT/bench/web/ref/SHA256SUMS" ] && (cd "$ROOT/bench/web/ref" && sha256sum --check --quiet SHA256SUMS); then
  echo "bench/web/ref/*.sol present and matching SHA256SUMS (delete SHA256SUMS to regenerate)"
else
  "$ROOT/bench/scripts/make_refs.sh"
fi

say "browser bundles of the competitor packages (esbuild; nothing is executed)"
BM="$ROOT/bench/web/dist/vendor/manifest.json"
if [ "${FORCE:-0}" != 1 ] && [ -f "$BM" ] && [ "$BM" -nt "$ROOT/bench/web/vendor/package-lock.json" ] \
   && [ "$BM" -nt "$ROOT/bench/scripts/build_vendor_bundles.mjs" ] && ! grep -q '"error"' "$BM"; then
  echo "bench/web/dist/vendor is newer than the lock file and the bundling script (FORCE=1 to rebuild)"
else
  $PIN node "$ROOT/bench/scripts/build_vendor_bundles.mjs"
fi

# ---------------------------------------------------------------- summary
say "versions"
# shellcheck disable=SC1091
source "$TP/emsdk/emsdk_env.sh" >/dev/null 2>&1
em++ --version 2>/dev/null | head -1
"$EMSDK/upstream/bin/clang" --version | head -1
HOME="$(mktemp -d)" "$TP/firefox/firefox" --version 2>/dev/null || true
for c in /opt/pw-browsers/chromium-*/real/chrome-linux64/chrome /opt/pw-browsers/chromium-*/chrome-linux64/chrome; do
  if [ -x "$c" ] && [ "$(head -c 4 "$c" | tail -c 3)" = "ELF" ]; then echo "$("$c" --version)  [$c]"; break; fi
done
dpkg-query -W -f='${Package} ${Version}\n' libwebkit2gtk-4.1-0 libjavascriptcoregtk-4.1-0 xvfb 2>/dev/null || true
echo "node $(node --version), esbuild $(node -e "console.log(require('$ROOT/bench/web/tools/node_modules/esbuild/package.json').version)")"
echo
echo "next: node bench/web/run_matrix.mjs --browser chromium   (takes the benchmark lock itself, in short holds); then node bench/web/report.mjs"
