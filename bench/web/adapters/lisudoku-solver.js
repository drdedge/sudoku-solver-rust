// lisudoku-solver 0.1.40 (AGPL-3.0, Rust -> wasm via wasm-bindgen). API: bruteSolve(constraints) ->
// {solutionCount, solution?: number[][]}. Constraints are an object: {gridSize, fixedNumbers:[{position:{row,col},value}], regions}.
import * as glue from '../dist/vendor/lisudoku-solver/index.js';
import { makeCompetitor, rowsToString, instantiateBindgen } from './_competitor.js';
const REGIONS = [];
for (let b = 0; b < 9; b++) { const cells = []; for (let k = 0; k < 9; k++) cells.push({ row: 3 * Math.floor(b / 3) + Math.floor(k / 3), col: 3 * (b % 3) + (k % 3) }); REGIONS.push(cells); }
export default makeCompetitor({
  id: 'lisudoku-solver', label: 'lisudoku-solver (Rust wasm)', version: '0.1.40', licence: 'AGPL-3.0', kind: 'wasm', supportsCount: true,
  init: async () => { await instantiateBindgen('lisudoku-solver', 'lisudoku_solver_bg.wasm', glue, ['./lisudoku_solver_bg.js']); },
  prepare: (p) => {
    const fixedNumbers = [];
    for (let i = 0; i < 81; i++) { const d = p.charCodeAt(i) - 48; if (d >= 1 && d <= 9) fixedNumbers.push({ position: { row: (i / 9) | 0, col: i % 9 }, value: d }); }
    return { gridSize: 9, fixedNumbers, regions: REGIONS };
  },
  run: (constraints) => glue.bruteSolve(constraints),
  finish: (r, p, limit) => ({ solution: r.solution ? rowsToString(r.solution) : null, count: Math.min(r.solutionCount, limit) }),
});
