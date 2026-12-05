// @mattflow/sudoku-solver 2.2.0 (MIT) — plain cell-by-cell backtracking. API: solve(puzzle: string|array,
// options) -> 81-char string. First solution only.
//
// PACKAGE BUG, relevant to how it is called here: the package counts search steps in a module-global
// variable (`var iterations = 0`) that is never reset, and throws 'Max iterations reached. No solution
// found.' once that counter passes `maxIterations` (default 1 << 20). With default options the package
// therefore starts throwing on EVERY puzzle after about a million search steps in total since it was
// loaded (seen in all three browsers on puzzles0_kaggle within the first few hundred solves). The README
// documents `maxIterations: 0` as "disable"; that is used here so the package can be measured at all.
// Without the cap a hard puzzle simply runs until the watchdog stops it (DNF).
import solve from '../dist/vendor/mattflow-sudoku-solver/index.js';
import { makeCompetitor, first } from './_competitor.js';
const OPTS = { emptyValue: '.', maxIterations: 0 };
export default makeCompetitor({
  id: 'mattflow-sudoku-solver', label: '@mattflow/sudoku-solver (maxIterations: 0)', version: '2.2.0', licence: 'MIT', kind: 'js', supportsCount: false,
  notes: 'called with {maxIterations: 0}: with the default cap the package throws on every call after 2^20 cumulative search steps (module-global counter never reset)',
  run: (p) => first(solve(p, OPTS)),
});
