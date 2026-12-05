// rust-sudoku-solver 0.1.3 (no licence field, no LICENSE file, README is a title only; Rust -> wasm, 2018
// wasm-bindgen). API: solve_string(arg0: string) -> string. Undocumented: found by trial in the browser
// that any non-digit marks a blank ('0' is NOT a blank: with '0' it returns the puzzle unchanged), so the
// harness string with '.' is passed as is. First solution only.
import * as glue from '../dist/vendor/rust-sudoku-solver/index.js';
import { makeCompetitor, first, instantiateBindgen } from './_competitor.js';
export default makeCompetitor({
  id: 'rust-sudoku-solver', label: 'rust-sudoku-solver (Rust wasm)', version: '0.1.3', licence: 'none declared', kind: 'wasm', supportsCount: false,
  init: async () => { await instantiateBindgen('rust-sudoku-solver', 'rust_sudoku_solver_bg.wasm', glue, ['./rust_sudoku_solver']); },
  run: (p) => first(glue.solve_string(p) || null),
});
