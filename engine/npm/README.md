# sudoku-engine-wasm

Sudoku solver compiled from Rust to WebAssembly, with a simd128 build and a scalar
fallback, selected by feature detection. Drop-in for the app's `engine.js` `solve()`.

```js
import { init, solve, solveBatch, simdSupported, engines, setEngine } from './index.mjs';

await init();                                  // once: loads and compiles the module
const r = solve(puzzle81, { limit: 2 });       // -> { solution, count, nodes, guesses }
```

| | |
|---|---|
| `puzzle81` | 81 characters; `'1'..'9'` are clues, anything else is a blank |
| `limit` | stop after this many solutions; default 2 (uniqueness proof, as in `engine.js`); 1 = first solution |
| `solution` | the first solution found, 81 characters, or `null` when `count` is 0 |
| `count` | number of solutions found, up to `limit` |
| `nodes` | search nodes at which the solver branched (tdoku's definition of a guess) |
| `guesses` | branch alternatives explored (`engine.js`'s definition of a guess) |

- `init({ simd, engine, bytes })`: force the SIMD or scalar build, pick an engine, or pass
  the module bytes yourself. Returns `{ simd, engines }`.
- The simd128 module contains `apex` (default), `tdoku_volume`, `tdoku_port` and `faithful`;
  the scalar module contains `tdoku_port` (default) and `faithful`. In WebAssembly `apex`
  branches by tdoku's rule (natively by a gated branch-volume rule), so its `nodes` differ
  from the native engine's on the same puzzle; counts and unique solutions do not.
- `solveBatch(bytes, n, limit, outSolutions)`: `n` puzzles as `n * 81` ASCII bytes in, `n * 81`
  solution bytes out, one call into WebAssembly; returns the sum of the counts.
- No dependencies, no `wasm-bindgen`; works in browsers, workers and Node (ES module).
- `solve` is synchronous after `init()`. It keeps no state between calls.

Test: `node test.mjs` solves the golden corpora (`bench/data`, `bench/golden`) with every
engine of both builds in both modes and checks every answer.

Measured browser results: `RESULTS.md` section 5 at the repository root.

Licence: MIT (`LICENSE`) for our own code. The tdoku-derived parts are BSD-2-Clause (`LICENSE-tdoku` must ship with the
`.wasm` files). The SIMD module also contains the band-word search of `engine/src/apex/jcz.rs`,
a port from hydrosudoku (BSD-2-Clause): `LICENSE-hydrosudoku` must ship with it too. Its
template kernel (`engine/src/tdoku/template.rs`, module `simd128`) re-implements the per-digit
filter of Sudoku Race (MIT + BSD-2-Clause): `LICENSE-sudoku-race` must ship with it as well.
See `engine/README.md`.
