// fast-sudoku-solver 4.0.0 (MIT). API: solveSudoku(sudoku: number[9][9], -1 = unknown) ->
// [solvable: boolean, solution: number[9][9]]. First solution only.
import { solveSudoku } from '../dist/vendor/fast-sudoku-solver/index.js';
import { makeCompetitor, toRows, rowsToString, first } from './_competitor.js';
export default makeCompetitor({
  id: 'fast-sudoku-solver', label: 'fast-sudoku-solver', version: '4.0.0', licence: 'MIT', kind: 'js', supportsCount: false,
  prepare: (p) => toRows(p, -1),
  run: (grid) => solveSudoku(grid),
  finish: (r) => first(r && r[0] ? rowsToString(r[1]) : null),
});
