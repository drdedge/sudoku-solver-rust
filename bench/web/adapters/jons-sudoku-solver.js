// jons-sudoku-solver 1.0.9 (MIT per package.json, no LICENSE file) — human strategies (naked singles/pairs,
// pointing pairs, ...) with a backtracking fallback. API: SudokuSolver.solve(grid: number[9][9], 0 = blank)
// -> number[9][9]. Default options. First solution only.
import lib from '../dist/vendor/jons-sudoku-solver/index.js';
import { makeCompetitor, toRows, rowsToString, first } from './_competitor.js';
export default makeCompetitor({
  id: 'jons-sudoku-solver', label: 'jons-sudoku-solver', version: '1.0.9', licence: 'MIT (package.json only)', kind: 'js', supportsCount: false,
  prepare: (p) => toRows(p, 0),
  run: (grid) => lib.SudokuSolver.solve(grid),
  finish: (g) => first(g ? rowsToString(g) : null),
});
