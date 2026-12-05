# Toolchain of the browser benchmark

Everything below is reproduced by `bench/scripts/setup_web.sh` (idempotent). Versions were recorded on
2026-12-05 on the benchmark machine; every result file under `bench/results/raw/` repeats the versions
that were actually used for that run (browser binary path + sha256, user agent, build ids, emcc, tdoku
commit, sha256 of every wasm file and of every harness file).

## Machine

| | |
|---|---|
| CPU | 4 vCPUs, Intel Xeon @ 2.30 GHz (virtualised; `lscpu` model string is stored in each result file) |
| OS | Ubuntu 24.04.5 LTS, Linux 6.18.44 |
| Node (driver, bundler, `run_node.mjs`) | v22.23.5 (`NODE_OPTIONS=--use-openssl-ca --max-old-space-size=8192` set by the image) |
| native compiler for the reference files | Ubuntu clang 18.1.3 (`clang++ -O3 -march=native`) |

CPU rule of the project: builds/installs run under `taskset -c 0-2`; every timing run is
`flock /tmp/sudoku-bench.lock taskset -c 3 <cmd>`, and a hold of that lock must stay short (about a minute)
because many jobs share it. `bench/web/run_matrix.mjs` therefore runs the matrix as many short holds: one
browser launch per hold, as many (solver, dataset, mode) units as fit into the hold budget (default 80 s),
then the lock is released; finished units are recorded in the result file and never repeated. Every hold
is listed in `bench/results/raw/web_<browser>.holds.log` with the time it waited and the time it held.
The whole browser process tree inherits the pin, so the browser's own helper threads (GC, JIT compiler,
compositor, network) share the single core with the solver. `run.mjs` prints a warning and records
`cpusAllowedList` when it is not pinned to core 3. A consequence of the short holds: every hold is a
freshly started browser, and every cell a fresh Worker, so nothing is ever measured in a long-lived,
fully warmed-up browser process; the adaptive warm-up inside each cell is all the warm-up there is.

Measurement noise on this machine is large and comes in phases of many seconds (the other three cores run
builds and other jobs; core 3 is only protected against other *timing* jobs): the same cell can come out
1.5x slower in one session than in another, with a small spread inside the cell. For that reason the
solvers that are compared directly are measured in several rounds (`run_matrix.mjs --part h2h`, default
`--rounds 3`): every round measures all of them for one dataset and mode inside one browser session, with a
different solver order per round; all rounds are kept in the result file (`round` field) and the report
gives the ratios round by round.

## 1. Emscripten (via emsdk, not the apt package)

| | |
|---|---|
| emsdk | `https://github.com/emscripten-core/emsdk`, tag `7.0.3`, commit `6f5f24bb9f054458008a460357f4c012f5808513`, cloned into `third_party/emsdk` |
| install | `./emsdk install 7.0.3 && ./emsdk activate 7.0.3` |
| emcc | `emcc (Emscripten gcc/clang-like replacement + linker emulating GNU ld) 7.0.3 (6503d1c639b451875dddf2391902505bc7a1f3ce)` |
| clang | `clang version 24.0.0git` (llvm-project `3a13d53cbb69e6ed4b1c6ddc1eb0d335f6c9add4`) |
| release build | `releases-2762556ab2453559dda8ae47fd0649e65afcf424-64bit` (`wasm-binaries.tar.xz`, 307155708 bytes, from `storage.googleapis.com/webassembly/emscripten-releases-builds/linux/2762556ab2453559dda8ae47fd0649e65afcf424/`) |
| bundled node | 24.19.0 (used by emsdk only) |

emsdk deletes the archives it downloads, so no tarball checksum was kept. sha256 of the installed tools
instead:

```
5e857f50009be22a925206a870e45b84f5328e4f790750bbd4cf363d831a7720  third_party/emsdk/upstream/bin/clang
4a11715371fb13f3aa894587d67e6f2019a8b8b5d9f02937f8f0f7b3d0dc00c4  third_party/emsdk/upstream/bin/wasm-ld
7bdace55dda974ef3238c55031fc28e8a21cbec7d12cb91001a3b02648b8e258  third_party/emsdk/upstream/bin/wasm-opt
```

Known oddity: every `em++` invocation prints `unexpected binaryen version: 134 (expected 133)`. That is
how the 7.0.3 release is packaged (emcc's check and the bundled binaryen disagree); builds succeed and
the resulting wasm passes validation against the native reference on all five datasets.

### tdoku -> wasm

`bench/scripts/build_tdoku_wasm.sh`; sources `third_party/tdoku` at commit
`af426180dc53aef89b82868e7b3fdfcf42165654` (BSD-2-Clause), files `src/solver_dpll_triad_simd.cc`,
`src/util.cc` plus `bench/web/native/tdoku_shim.cc` (two exported functions: `tdoku_solve`,
`tdoku_solve_batch`). No source change was needed to compile. Flags:

```
em++ -O3 -std=c++17 -DNDEBUG -msimd128 -m<level> ... --no-entry -sSTANDALONE_WASM=1 \
     -sEXPORTED_FUNCTIONS=_tdoku_solve,_tdoku_solve_batch,_malloc,_free -sALLOW_MEMORY_GROWTH=1 -sINITIAL_MEMORY=33554432
```

| variant | arch flags | `tdoku_<v>.wasm` bytes | gzip -9 | note |
|---|---|---:|---:|---|
| sse2 | `-msimd128 -msse2` | 54773 | 11362 | tdoku's `#ifdef __SSSE3__` / `__SSE4_1__` paths are off: it uses its plain-SSE2 fallbacks |
| ssse3 | `-msimd128 -mssse3` | 43935 | 10116 | `__SSSE3__` paths (pshufb) on |
| sse41 | `-msimd128 -msse4.1` | 43121 | 10031 | + `__SSE4_1__` paths |
| sse42 | `-msimd128 -msse4.2` | 43017 | 10020 | + the one `__SSE4_2__` path in `simd_vectors.h` |
| avx | `-msimd128 -mavx` | 43017 | 10020 | **byte-identical to sse42** (tdoku has no AVX-only path); registered but not run by default |
| avx2 | `-msimd128 -mavx2` | 39461 | 10225 | 256-bit code paths, emulated by Emscripten with pairs of 128-bit wasm vectors |

Each variant is built twice: pristine upstream (`tdoku_<v>.wasm`) and with
`bench/scripts/patches/tdoku-first-solution.patch` (`tdoku_<v>_firstsol.wasm`, 8 bytes smaller). The patch is
one line and only matters for limit=2: upstream tdoku copies a solution out only when the number of
solutions found equals the limit, so with limit=2 on a uniquely solvable puzzle it returns the count but
no grid. The patched build stores the first solution, so limit=2 returns grid + count. Both are reported;
they are never mixed in one row. Exact sizes, sha256 and flags of all twelve files: `bench/web/wasm/manifest.json`.

The modules are standalone reactors: the only imports are `env.emscripten_notify_memory_growth` and
`wasi_snapshot_preview1.random_get`; there is no Emscripten JS glue. `bench/web/adapters/_tdoku.js`
instantiates them with `WebAssembly.instantiateStreaming`.

## 2. Browsers

All three are started **without a driver** (no WebDriver, no CDP, no Playwright): the driver starts a local
HTTP server on 127.0.0.1, launches the browser on the page URL with a throwaway profile, the page runs
the benchmark and POSTs the result JSON back (with a random token), and the driver kills the browser.
Playwright was **not** used, not even as a fallback.

No JavaScript-engine, JIT, wasm or timer-precision flag/pref is changed in any browser. The page is
served with COOP `same-origin` + COEP `require-corp` (so `crossOriginIsolated === true`, which is recorded;
it gives `SharedArrayBuffer` for the watchdog heartbeat and unclamped `performance.now()`), and a CSP that
only allows connections to the local server. In addition each browser is configured so that no host but
127.0.0.1 is reachable (untrusted competitor code runs in the page).

### Chromium

| | |
|---|---|
| binary | `/opt/pw-browsers/chromium-1243/real/chrome-linux64/chrome` (full Chromium, not `headless_shell`) |
| version | `Google Chrome for Testing 158.0.8127.88` (Playwright 1.63.0's Chromium build 1243, pre-installed in the image) |
| sha256 | `dd4a13cb701ff6e8b8b433861e88af99fe1f92d27b5bab7d67a3a37a79d105d6` |
| launch | `chrome --headless=new --no-sandbox --user-data-dir=<tmp> --no-first-run --no-default-browser-check --disable-extensions --disable-sync --disable-default-apps --disable-background-networking --disable-component-update --disable-domain-reliability --metrics-recording-only --disable-background-timer-throttling --disable-renderer-backgrounding --disable-backgrounding-occluded-windows --no-proxy-server "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1" <url>` |

Two things to know:

* `/opt/pw-browsers/chromium` is **not** the browser but a wrapper shell script of this image that adds
  switches to every headless launch (among them a V8 flag, `--js-flags=--no-enable-lazy-source-positions`,
  and feature toggles). The benchmark starts the real ELF binary directly so that nothing is injected; the
  exact argument list is stored in each result file (`browser.launchArgs`).
* `--no-sandbox` is required because the benchmark runs as root in a container. It means the renderer
  that executes the untrusted npm packages is not sandboxed by Chromium; the mitigations are the throwaway
  profile, the blocked network and the container itself. On a normal machine drop `--no-sandbox`.

### Firefox

| | |
|---|---|
| source | stock Mozilla release: `https://archive.mozilla.org/pub/firefox/releases/161.0.1/linux-x86_64/en-US/firefox-161.0.1.tar.xz` |
| sha256 | `9ea2b36e5d7e5d2b73893d632dee3a74a6d3f35216a2f609b938cb1a8f5f91e9` (equal to the entry in Mozilla's `SHA256SUMS` for that release) |
| installed at | `third_party/firefox` |
| version | Mozilla Firefox 161.0.1, BuildID `20261130185826`, SourceStamp `7a5e357cc05ed44e67d9b67ab2b68a53af1df835` |
| launch | `MOZ_HEADLESS=1 HOME=<tmp> firefox --headless --no-remote --profile <tmp> <url>` |

The throwaway profile gets a `user.js` (the full list is `FIREFOX_PREFS` in `bench/web/run.mjs` and is
copied into the result file) that only (a) silences first-run pages, updates, telemetry, safebrowsing and
remote-settings traffic and (b) sets a manual proxy to the closed port `127.0.0.1:9` for everything except
`127.0.0.1`.

### WebKitGTK 2.52.6 (JavaScriptCore) — NOT Safari

Safari does not exist for Linux, so there are **no Safari numbers** in this project. What does run here
is the GTK port of WebKit from the Ubuntu archive:

| | |
|---|---|
| install | `apt-get install -y --no-install-recommends libwebkit2gtk-4.1-0 xvfb xauth` |
| packages | `libwebkit2gtk-4.1-0 2.52.6-0ubuntu0.24.04.2`, `libjavascriptcoregtk-4.1-0 2.52.6-0ubuntu0.24.04.2`, `xvfb 2:21.1.12-1ubuntu1.9` (apt installs the archive's current build; it is not pinned beyond what is recorded here and in the result file) |
| binary | `/usr/lib/x86_64-linux-gnu/webkit2gtk-4.1/MiniBrowser` (the test browser that ships inside the library package) |
| launch | `xvfb-run -a "--server-args=-screen 0 1280x800x24 -nolisten tcp" MiniBrowser --private --proxy=http://127.0.0.1:9 --ignore-host=127.0.0.1 <url>` |

What was tried (well inside the 30-minute budget): the library package already contains `MiniBrowser`, so
Epiphany was not needed. MiniBrowser has no headless mode, hence Xvfb. Checked before use:
`crossOriginIsolated === true`, wasm SIMD works, module Workers work, the POST-back works.

The label in every table and result file is "WebKitGTK 2.52.6 (JavaScriptCore) — NOT Safari".
JavaScriptCore is the engine family Safari uses, but this is a different port (GTK), a different build
(Ubuntu's, x86-64 Linux) and a different platform; JIT tiers and wasm tiers may be configured
differently from Apple's builds. Do not quote these numbers as Safari numbers.

## 3. npm side

| | |
|---|---|
| esbuild | 0.28.2, installed in `bench/web/tools` (`npm ci --ignore-scripts`; `package-lock.json` committed). sha256 of the `@esbuild/linux-x64` binary: `e1698a3d5c6c0798fee4fd3b5cc816651f460c63d390a7a26ea4beb0b1884100` |
| competitor packages | `bench/web/vendor/package.json` + `package-lock.json` (exact versions + sha512 integrity), `.npmrc` with `ignore-scripts=true`; installed with `npm ci --ignore-scripts` |
| bundles | `node bench/scripts/build_vendor_bundles.mjs` -> `bench/web/dist/vendor/<id>/index.js` (+ copied `.wasm`), `bench/web/dist/vendor/manifest.json` with sha256 of every bundle (generated, git-ignored) |

Security posture for the competitor packages (all of it is untrusted code):

* never `require`d or imported in Node, no package script or test is ever run;
* `esbuild` only parses and concatenates their text; `.wasm` files are copied, their import/export
  sections are read by a 20-line parser in the bundling script (no `WebAssembly.Module` in Node);
* executed only inside a dedicated Web Worker of the benchmark page, in a browser with a throwaway
  profile and no reachable host but the local server;
* one candidate (`neun-by-neun`) was removed entirely because it ships host-fingerprinting /
  exfiltration code, see `COMPETITORS.md`.

## 4. Reference solutions

`bench/scripts/make_refs.sh` compiles `bench/web/native/ref_solve.cc` + tdoku natively
(`clang++ -O3 -march=native`, Ubuntu clang 18.1.3) and writes `bench/web/ref/<dataset>.sol`
(format: `bench/web/ref/README.md`), plus `bench/web/ref/SHA256SUMS`.
