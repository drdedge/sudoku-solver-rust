// your-own-sudoku-engine 1.0.1 (ISC) — "highly optimized" backtracking.
// API: solve(board: number[81], 0 = blank) -> {board: number[81], success}. First solution only.
import { solve } from '../dist/vendor/your-own-sudoku-engine/index.js';
import { makeCompetitor, toFlat, flatToString, first } from './_competitor.js';
export default makeCompetitor({
  id: 'your-own-sudoku-engine', label: 'your-own-sudoku-engine', version: '1.0.1', licence: 'ISC', kind: 'js', supportsCount: false,
  prepare: (p) => toFlat(p, 0),
  run: (board) => solve(board),
  finish: (r) => first(r && r.success ? flatToString(r.board) : null),
});
