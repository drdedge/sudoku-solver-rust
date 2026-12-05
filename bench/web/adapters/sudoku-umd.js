// sudoku-umd 1.0.1 (MIT) — UMD build of robatron's sudoku.js (Norvig-style constraint propagation).
// API: sudoku.solve(board: 81-char string with '.') -> solution string | false. First solution only.
import lib from '../dist/vendor/sudoku-umd/index.js';
import { makeCompetitor, first } from './_competitor.js';
export default makeCompetitor({
  id: 'sudoku-umd', label: 'sudoku-umd (sudoku.js)', version: '1.0.1', licence: 'MIT', kind: 'js', supportsCount: false,
  run: (p) => first(lib.solve(p) || null),
});
