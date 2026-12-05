// @edracoon/sudoku-solver-wasm 1.6.2 (no licence field, no LICENSE file; C -> wasm via Emscripten, plain
// backtracking). API: solveFlat(grid: 81-char string, '0' = blank) -> string | null. First solution only.
// The module has a top-level await, so it is imported inside init().
import { makeCompetitor, first, withBlank } from './_competitor.js';
let solveFlat;
export default makeCompetitor({
  id: 'edracoon-sudoku-solver-wasm', label: '@edracoon/sudoku-solver-wasm (C wasm)', version: '1.6.2', licence: 'none declared', kind: 'wasm', supportsCount: false,
  init: async () => { ({ solveFlat } = await import('../dist/vendor/edracoon-sudoku-solver-wasm/index.js')); },
  prepare: (p) => withBlank(p, '0'),
  run: (s) => solveFlat(s),
  finish: (out) => first(out || null),
});
