// @algorithm.ts/sudoku 4.0.4 (MIT) — dancing links. API: new SudokuSolver({childMatrixWidth: 3})
// .solve(puzzle: number[81] with 0..8 and -1 for blanks, solution: number[81]) -> boolean. First solution only.
import { SudokuSolver } from '../dist/vendor/algorithm-ts-sudoku/index.js';
import { makeCompetitor, toFlat, flatToString, first } from './_competitor.js';
let solver;
export default makeCompetitor({
  id: 'algorithm-ts-sudoku', label: '@algorithm.ts/sudoku', version: '4.0.4', licence: 'MIT', kind: 'js', supportsCount: false,
  init: async () => { solver = new SudokuSolver({ childMatrixWidth: 3 }); },
  prepare: (p) => toFlat(p, -1, -1),
  run: (board) => { const sol = new Array(81); return solver.solve(board, sol) ? sol : null; },
  finish: (sol) => first(sol ? flatToString(sol, 1) : null),
});
