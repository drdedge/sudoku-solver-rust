// js-sudoku-solver 2.0.2 (ISC per package.json, no LICENSE file) — plain backtracking.
// API: getSudokuSolution(board: number[9][9], 0 = blank, "9x9") -> {status, solution: number[9][9]}. First solution only.
import lib from '../dist/vendor/js-sudoku-solver/index.js';
import { makeCompetitor, toRows, rowsToString, first } from './_competitor.js';
export default makeCompetitor({
  id: 'js-sudoku-solver', label: 'js-sudoku-solver', version: '2.0.2', licence: 'ISC (package.json only)', kind: 'js', supportsCount: false,
  prepare: (p) => toRows(p, 0),
  run: (grid) => lib.getSudokuSolution(grid, '9x9'),
  finish: (r) => first(r && r.status ? rowsToString(r.solution) : null),
});
