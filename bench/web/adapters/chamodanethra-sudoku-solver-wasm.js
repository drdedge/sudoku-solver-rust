// @chamodanethra/sudoku_solver-wasm 0.1.6 (MIT, Rust -> wasm, 2019 wasm-bindgen). API: calculate(data: string)
// where data is nine lines of nine digits ('0' = blank), each line ending in '\n'; returns the same layout.
// First solution only.
import * as glue from '../dist/vendor/chamodanethra-sudoku-solver-wasm/index.js';
import { makeCompetitor, first, instantiateBindgen } from './_competitor.js';
export default makeCompetitor({
  id: 'chamodanethra-sudoku-solver-wasm', label: '@chamodanethra/sudoku_solver-wasm (Rust wasm)', version: '0.1.6', licence: 'MIT', kind: 'wasm', supportsCount: false,
  init: async () => { await instantiateBindgen('chamodanethra-sudoku-solver-wasm', 'sudoku_solver_wasm_bg.wasm', glue, ['./sudoku_solver_wasm.js']); },
  prepare: (p) => { let s = ''; for (let r = 0; r < 9; r++) { for (let c = 0; c < 9; c++) { const ch = p.charCodeAt(r * 9 + c); s += ch >= 49 && ch <= 57 ? p[r * 9 + c] : '0'; } s += '\n'; } return s; },
  run: (data) => glue.calculate(data),
  finish: (out) => first(typeof out === 'string' ? out.replace(/[^0-9]/g, '') : null),
});
