// @cedwards036/sudoku-solver 1.0.2 (MIT) — dancing links. API: solveClassicSudoku(grid: number[9][9],
// 0 = blank) -> array of at most 2 solutions (number[9][9] each); [] when there is none. The package
// ALWAYS looks for a second solution, so limit=1 and limit=2 are the same work here.
import lib from '../dist/vendor/cedwards036-sudoku-solver/index.js'; // CommonJS package: esbuild exposes module.exports as default
const { solveClassicSudoku } = lib;
import { makeCompetitor, toRows, rowsToString } from './_competitor.js';
export default makeCompetitor({
  id: 'cedwards036-sudoku-solver', label: '@cedwards036/sudoku-solver', version: '1.0.2', licence: 'MIT', kind: 'js', supportsCount: true,
  notes: 'always searches for a second solution (limit=1 does limit=2 work)',
  prepare: (p) => toRows(p, 0),
  run: (grid) => solveClassicSudoku(grid),
  finish: (sols, p, limit) => (sols && sols.length ? { solution: rowsToString(sols[0]), count: Math.min(sols.length, limit) } : { solution: null, count: 0 }),
});
