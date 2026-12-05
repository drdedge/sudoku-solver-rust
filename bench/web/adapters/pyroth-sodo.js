// @pyroth/sodo 0.2.1 (MIT, Rust -> wasm via wasm-bindgen, "web" target). API: solve(puzzle: string, size?) -> string.
// First solution only.
import init, { solve } from '../dist/vendor/pyroth-sodo/index.js';
import { makeCompetitor, first, DIST } from './_competitor.js';
export default makeCompetitor({
  id: 'pyroth-sodo', label: '@pyroth/sodo (Rust wasm)', version: '0.2.1', licence: 'MIT', kind: 'wasm', supportsCount: false,
  init: async () => { await init({ module_or_path: new URL('pyroth-sodo/sodo_wasm_bg.wasm', DIST) }); },
  run: (p) => first(solve(p, 9) || null),
});
