// sudoku-vision-solver 1.0.1 (MIT) — "high-performance backtracking with MRV".
// API: getSudokuSolution(grid: number[9][9], 0 = blank) -> number[9][9] | null (non-destructive). First solution only.
import { getSudokuSolution } from '../dist/vendor/sudoku-vision-solver/index.js';
import { makeCompetitor, toRows, rowsToString, first } from './_competitor.js';
export default makeCompetitor({
  id: 'sudoku-vision-solver', label: 'sudoku-vision-solver', version: '1.0.1', licence: 'MIT', kind: 'js', supportsCount: false,
  prepare: (p) => toRows(p, 0),
  run: (grid) => getSudokuSolution(grid),
  finish: (g) => first(g ? rowsToString(g) : null),
});
