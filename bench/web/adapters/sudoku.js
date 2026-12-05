// sudoku 0.0.4 (dachev; README says GPL-3.0-or-later, package.json has no licence field, no LICENSE file).
// API: solvepuzzle(board: (number|null)[81] with digits 0..8) -> same shape, or null. First solution only.
import lib from '../dist/vendor/sudoku/index.js';
import { makeCompetitor, toFlat, flatToString, first } from './_competitor.js';
export default makeCompetitor({
  id: 'sudoku', label: 'sudoku (dachev)', version: '0.0.4', licence: 'GPL-3.0-or-later (README only)', kind: 'js', supportsCount: false,
  prepare: (p) => toFlat(p, null, -1),
  run: (board) => lib.solvepuzzle(board),
  finish: (sol) => first(sol ? flatToString(sol, 1) : null),
});
