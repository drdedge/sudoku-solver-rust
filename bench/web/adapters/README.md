# Solver adapters

One file per solver. The page's main thread never imports an adapter (it only reads the registry
`index.js`); each benchmark cell starts a fresh module Worker that imports exactly one adapter.

## The interface

```js
export default {
  id: 'my-solver',            // == the registry id, used by --solvers
  label: 'My solver (wasm)',  // column text in the tables
  version: '0.3.1 (abc1234)',
  licence: 'MIT',
  kind: 'wasm',               // 'js' | 'wasm'
  supportsCount: true,        // false: the solver can only return the first solution -> limit=1 tables only

  async init() {},            // fetch + instantiate; NOT timed

  // "api" boundary. One call per puzzle, timed including the string in and the object out.
  //   puzzle81: 81-char JS string, '1'..'9' givens, '.' blanks (never '0')
  //   limit   : 1 (first solution) or 2 (stop after the second solution)
  //   returns : { solution: 81-char string | null, count: number of solutions found, <= limit }
  // limit=1: solution is required. limit=2: count is required; solution may be null (then the table
  // says "count only"), and if it is given it must be right.
  solve(puzzle81, limit) { return { solution, count }; },

  // "batch" boundary (optional, wasm only). ONE call solves n puzzles.
  //   bytes: Uint8Array(n*81) ASCII, same alphabet as above;  out: Uint8Array(n*81) for the solutions
  //   returns the sum of the per-puzzle counts
  solveBatch(bytes, n, limit, out) { return sum; },

  // optional: let the harness put the batch buffers inside your wasm memory (zero copy). The harness
  // fills `input` once, outside the timed region, and reads `output` after each pass for validation.
  allocBatch(n) { return { input: Uint8Array, output: Uint8Array }; },
};
```

Rules the harness relies on:

* `solve` / `solveBatch` are called as plain functions (no `this`): close over your state.
* Do not validate or normalise in the adapter unless the solver's real API does; do not cache answers.
* `count` must be capped at `limit` by the solver itself (`limit=2` on a unique puzzle -> 1).
* A wrong answer, an exception or a hang gives the cell status `wrong` / `error` / `DNF` with the
  offending puzzle and **no time**.
* Optional extras: `notes` (any JSON, copied into the result file), `async: true` (then `solve` returns
  a Promise that is awaited inside the timed region), and for packages with non-string input types a
  `native: { prepare(puzzle81), solve(prepared, limit), finish(raw, puzzle81, limit) }` triple
  (`prepare`/`finish` run outside the timed region; `_competitor.js` builds it for the npm packages).

## The project's own Rust wasm: already wired up

`_rustwasm.js` + `rust-wasm-<engine>-<simd|nosimd>.js` measure the package in `engine/npm` through its
public JS API (`init`, `solve(puzzle81, {limit})`, `solveBatch`), one adapter per engine name and build:
`rust-wasm-apex-simd`, `rust-wasm-tdoku-port-simd`, `rust-wasm-tdoku-port-nosimd`, `rust-wasm-faithful-simd`,
`rust-wasm-faithful-nosimd`. Every adapter passes its engine name to `init({engine})`; the package throws
for a name the build does not contain, so a row can never silently run the package's default engine.
`adapterNotes` of every cell records `engineUsed`, the engines the build contains, the package default
(`packageDefaultEngine`) and the sha256 of the `.wasm` and of `index.mjs` that were loaded.
The driver only serves `bench/web`, so the package is copied first (`run_matrix.mjs` does it at start; by hand:
`mkdir -p bench/web/wasm/own && cp engine/npm/index.mjs engine/npm/*.wasm bench/web/wasm/own/`).

`_rivalwasm.js` + `rival-<name>-wasm.js` (registry group `rival`) are the 2026 native rivals compiled to
wasm32 by this project (`bench/scripts/build_rivals_wasm.sh` -> `bench/web/wasm/rivals.wasm`), driven through
the same JS glue as our own package.

After rebuilding `engine/npm`, measure the new build and regenerate the tables. `--part h2h` measures the
directly compared solvers (ours, the rivals, the best tdoku builds) in rounds, one browser session per
dataset and mode and round, and always measures a group again as a whole (rows of the same round and
group come from one session). `--redo` runs units again that are already in the result file; without it
finished units are skipped:

```
node bench/web/run_matrix.mjs --browser chromium --part h2h --redo   # also firefox; --rounds 3 is the default
node bench/web/run_matrix.mjs --browser chromium --part main --redo  # the full variant matrix, if wanted
node bench/web/report.mjs
```

`run_matrix.mjs` takes `/tmp/sudoku-bench.lock` itself, once per short hold (about a minute at most), pins
the browser to core 3 and resumes where it stopped; do not wrap it in `flock`.

A new engine name inside the same package is a two-line file
(`export default makeRustWasm(true, '<engine>')`) plus one registry line.

## Adding any other adapter in three steps

1. Put the build output under `bench/web/wasm/` (served as static files; `.wasm` gets
   `application/wasm`, so `instantiateStreaming` works). For example
   `bench/web/wasm/rust_simd.wasm`, or a wasm-bindgen `--target web` directory `bench/web/wasm/rust_simd/`.
2. Copy one of the two templates below to `bench/web/adapters/<id>.js`.
3. Add one line to `ADAPTERS` in `bench/web/adapters/index.js` (there is a commented example at the end):

   ```js
   { id: 'rust-wasm-simd', module: 'rust-wasm-simd.js', group: 'own', supportsCount: true, boundaries: ['api', 'batch'], default: true },
   ```

   `boundaries` lists what the adapter implements (`'api'` always; `'batch'` if it has `solveBatch`).
   `default: true` puts it into the default `--solvers` set. `limits: [2]` restricts an entry to one mode.

Check it (seconds, not a timing result; any free core):

```
node bench/web/run.mjs --browser chromium --solvers rust-wasm-simd,engine-js --datasets puzzles0_kaggle,puzzles6_forum_hardest_1106 \
     --n 375 --warmup 3 --passes 5 --min-warmup-ms 300 --out /tmp/try.json
```

Real run: add the id to `MAIN_SOLVERS` (and to `H2H_SOLVERS` if it is to be compared directly) in `bench/web/run_matrix.mjs` and run the matrix; only the
units that are not yet in the result file are run, in short holds of the benchmark lock:

```
node bench/web/run_matrix.mjs --browser chromium --part main
node bench/web/run_matrix.mjs --browser firefox --part main
node bench/web/report.mjs        # rewrites bench/web/RESULTS_PRELIM.md from bench/results/raw/web_*.json
```

For a one-off cell without the orchestrator (keep such a hold under about a minute):
`flock /tmp/sudoku-bench.lock taskset -c 3 node bench/web/run.mjs --browser chromium --solvers <id> --datasets puzzles0_kaggle --merge`

### Template A: raw exports (`#[no_mangle] extern "C"`, no wasm-bindgen) — recommended

This is the shape of the tdoku adapter (`_tdoku.js`) and gives the smallest possible call overhead.
Expected exports (rename to taste): `memory`, `alloc(len) -> ptr`,
`solve(in_ptr, limit, out_ptr) -> count` (reads 81 bytes, writes 81 bytes),
`solve_batch(in_ptr, n, limit, out_ptr) -> sum of counts`.

```js
// bench/web/adapters/rust-wasm-simd.js
const FILE = 'rust_simd.wasm';
let ex = null, u8 = null, inPtr = 0, outPtr = 0;
const td = new TextDecoder();
const refresh = () => { u8 = new Uint8Array(ex.memory.buffer); };   // call again after anything that can grow memory

export default {
  id: 'rust-wasm-simd', label: 'Rust wasm (simd128)', version: 'git <sha>', licence: 'project', kind: 'wasm', supportsCount: true,
  async init() {
    const { instance } = await WebAssembly.instantiateStreaming(fetch(new URL(`../wasm/${FILE}`, import.meta.url)), {});
    ex = instance.exports;
    inPtr = ex.alloc(81); outPtr = ex.alloc(81);
    refresh();
  },
  solve(puzzle, limit) {
    for (let i = 0; i < 81; i++) u8[inPtr + i] = puzzle.charCodeAt(i);
    const count = ex.solve(inPtr, limit, outPtr);
    return { solution: count > 0 ? td.decode(u8.subarray(outPtr, outPtr + 81)) : null, count };
  },
  allocBatch(n) {
    const a = ex.alloc(n * 81), b = ex.alloc(n * 81);
    refresh();
    return { input: u8.subarray(a, a + n * 81), output: u8.subarray(b, b + n * 81) };
  },
  solveBatch(bytes, n, limit, out) {          // bytes/out are the views handed out by allocBatch
    return ex.solve_batch(bytes.byteOffset, n, limit, out.byteOffset);
  },
};
```

Notes: `TextDecoder` was the fastest 81-byte -> string conversion in Chromium 158 (about 0.2 µs);
`_tdoku.js` measures three decoders at init and keeps the fastest, copy that if you want the last
nanoseconds. If `limit=2` cannot return a grid cheaply, return `solution: null` there; the tables mark
such cells "count only" and never mix them with grid-returning rows unnoticed.

### Template B: wasm-bindgen (`wasm-pack build --target web`)

Put the generated directory at `bench/web/wasm/rust_simd/` (it contains `rust_simd.js` and
`rust_simd_bg.wasm`).

```js
// bench/web/adapters/rust-wasm-bindgen.js
import initWasm, { solve, solve_batch } from '../wasm/rust_simd/rust_simd.js';
export default {
  id: 'rust-wasm-bindgen', label: 'Rust wasm (wasm-bindgen)', version: 'git <sha>', licence: 'project', kind: 'wasm', supportsCount: true,
  async init() { await initWasm(); },
  // e.g. #[wasm_bindgen] pub fn solve(puzzle: &str, limit: u32) -> JsValue / a small struct
  solve(puzzle, limit) { const r = solve(puzzle, limit); return { solution: r.solution ?? null, count: r.count }; },
  // e.g. #[wasm_bindgen] pub fn solve_batch(puzzles: &[u8], n: usize, limit: u32, out: &mut [u8]) -> usize
  // (wasm-bindgen copies both slices in and `out` back: that copy is part of this boundary)
  solveBatch(bytes, n, limit, out) { return solve_batch(bytes, n, limit, out); },
};
```

The page is served with a CSP of `script-src 'self' 'wasm-unsafe-eval' 'unsafe-eval'` and
`connect-src 'self'`, cross-origin isolated (COOP/COEP), so threads/`SharedArrayBuffer` would work,
but every solver gets exactly one Worker and the whole browser is pinned to one core.

## What is measured, and where an adapter can cheat by accident

* A pass = `reps` loops over the first `n` puzzles, timed as one block with `performance.now()`;
  `reps` is picked so that a pass lasts at least `--min-pass-ms`. Reported: median and best pass, in
  µs/puzzle and puzzles/s, plus every single pass time.
* `api` includes: reading the JS string, the call, building the result string and object.
  `batch` includes: one call. Buffers are filled before and checked after the timed region.
* Results of every pass are validated against `bench/web/ref/*.sol` after the pass (outside the timed
  region). Returning the previous answer, the input, or a cached grid fails validation or is detected
  as input mutation.
* The same adapter file is used for every browser.

## Files here

| file | what |
|---|---|
| `index.js` | registry (`ADAPTERS`) |
| `engine-js.js` | our baseline JS solver (`baseline/engine.js`, served unmodified) |
| `_tdoku.js`, `tdoku-<variant>.js`, `tdoku-<variant>-firstsol.js` | tdoku compiled to wasm, one thin file per build |
| `_rustwasm.js`, `rust-wasm-<engine>-<simd\|nosimd>.js` | the project's own Rust wasm package (`engine/npm`), through its public JS API |
| `_rivalwasm.js`, `rival-<name>-wasm.js` | hydrosudoku / fastdoku, compiled to wasm32 by this project (not a published artefact of theirs) |
| `_competitor.js` | helpers for npm packages: conversions, `makeCompetitor`, wasm-bindgen instantiation |
| every other `*.js` | one npm competitor each; the header comment states the package version, licence and exactly which calls are used |
