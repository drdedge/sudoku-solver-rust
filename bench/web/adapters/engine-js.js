// Our own JS solver, baseline/engine.js, unmodified. The driver serves it as an ES module at
// /own/engine.mjs by appending one line (`export default SudokuEngine;`) to the file's text.
import SudokuEngine from '../own/engine.mjs';

export default {
  id: 'engine-js',
  label: 'engine.js (ours, baseline JS)',
  version: 'baseline/engine.js (sha256 in results JSON)',
  licence: 'project',
  kind: 'js',
  supportsCount: true,
  async init() {},
  // returns the engine's own result object {solution, count, guesses, nodes} untouched
  solve(puzzle, limit) { return SudokuEngine.solve(puzzle, { limit }); },
};
