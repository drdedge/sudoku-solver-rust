// sudoku-multi-solver 2.0.7 (MIT) — graph colouring with MRV. API (async): new SudokuSolver({board:
// number[9][9], -1 = empty}).solve() -> Promise<number[9][9]>; fills the given board in place; rejects if
// there is no solution. First solution only. Each call is awaited inside the timed region.
import SudokuSolver from '../dist/vendor/sudoku-multi-solver/index.js';
import { makeCompetitor, toRows, rowsToString, first } from './_competitor.js';
export default makeCompetitor({
  id: 'sudoku-multi-solver', label: 'sudoku-multi-solver', version: '2.0.7', licence: 'MIT', kind: 'js', supportsCount: false, async: true,
  prepare: (p) => toRows(p, -1),
  run: (board) => new SudokuSolver({ board }).solve(),
  finish: (grid) => first(rowsToString(grid)),
});
