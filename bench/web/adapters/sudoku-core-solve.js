// sudoku-core 4.1.1 (MIT) — the package's headline solve(board): human-logic techniques only, returns
// {solved, board, steps, analysis, errorCode}. It does not guess, so it reports NEEDS_GUESSING on
// puzzles its 31 techniques cannot crack; that shows up here as a failed dataset.
import { solve } from '../dist/vendor/sudoku-core/index.js';
import { makeCompetitor, toFlat, flatToString } from './_competitor.js';
export default makeCompetitor({
  id: 'sudoku-core-solve', label: 'sudoku-core solve() (human logic, no guessing)', version: '4.1.1', licence: 'MIT', kind: 'js', supportsCount: false,
  prepare: (p) => toFlat(p, null),
  run: (board) => solve(board),
  finish: (r) => (r && r.solved ? { solution: flatToString(r.board), count: 1 } : { solution: 'errorCode=' + (r && r.errorCode), count: 0 }),
});
