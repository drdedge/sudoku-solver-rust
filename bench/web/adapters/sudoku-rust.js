// sudoku-rust 0.1.1 (no licence field, no LICENSE file; Rust -> wasm via wasm-bindgen).
// API: solve_sudoku_js(board: number[9][9], 0 = blank) -> number[9][9]. First solution only.
import * as glue from '../dist/vendor/sudoku-rust/index.js';
import { makeCompetitor, toRows, rowsToString, first, instantiateBindgen } from './_competitor.js';
export default makeCompetitor({
  id: 'sudoku-rust', label: 'sudoku-rust (Rust wasm)', version: '0.1.1', licence: 'none declared', kind: 'wasm', supportsCount: false,
  init: async () => { await instantiateBindgen('sudoku-rust', 'sudoku_rust_bg.wasm', glue, ['./sudoku_rust_bg.js']); },
  prepare: (p) => toRows(p, 0),
  run: (grid) => glue.solve_sudoku_js(grid),
  finish: (g) => first(Array.isArray(g) ? rowsToString(g) : null),
});
