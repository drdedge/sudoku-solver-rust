// rustoku-wasm 0.16.0 (MIT, Rust -> wasm via wasm-bindgen). API: solve(board: string) -> string,
// count_solutions(board: string, until?: number) -> number. limit=1 uses solve(); limit=2 uses
// count_solutions(board, 2), which returns the count only (no solution), like upstream tdoku.
import * as glue from '../dist/vendor/rustoku-wasm/index.js';
import { makeCompetitor, instantiateBindgen } from './_competitor.js';
export default makeCompetitor({
  id: 'rustoku-wasm', label: 'rustoku-wasm (Rust wasm)', version: '0.16.0', licence: 'MIT', kind: 'wasm', supportsCount: true,
  init: async () => { await instantiateBindgen('rustoku-wasm', 'rustoku_wasm_bg.wasm', glue, ['./rustoku_wasm_bg.js']); },
  run: (p, limit) => {
    if (limit === 1) { const s = glue.solve(p); return { solution: s || null, count: s ? 1 : 0 }; }
    return { solution: null, count: glue.count_solutions(p, limit) };
  },
});
