// sudoku-core 4.1.1 (MIT). Its headline solve() is a human-logic solver that refuses to guess; the
// package's brute-force entry point is getUniqueSolution(board) (returns the grid only if the puzzle has
// exactly one solution), with hasAnySolution(board) to tell 0 from 2+. Board = (number|null)[81].
// This adapter uses getUniqueSolution for both modes (it is the only API that returns a solution for
// arbitrary valid puzzles). See sudoku-core-solve.js for the human-logic solve().
import { getUniqueSolution, hasAnySolution } from '../dist/vendor/sudoku-core/index.js';
import { makeCompetitor, toFlat, flatToString } from './_competitor.js';
export default makeCompetitor({
  id: 'sudoku-core', label: 'sudoku-core getUniqueSolution()', version: '4.1.1', licence: 'MIT', kind: 'js', supportsCount: true,
  prepare: (p) => toFlat(p, null),
  run: (board) => { const s = getUniqueSolution(board); return s || (hasAnySolution(board) ? 2 : 0); },
  finish: (raw, p, limit) => (typeof raw === 'number' ? { solution: null, count: Math.min(raw, limit) } : { solution: flatToString(raw), count: 1 }),
});
