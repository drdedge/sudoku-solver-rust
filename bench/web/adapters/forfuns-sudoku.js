// @forfuns/sudoku 1.3.0 (Apache-2.0). API: new Sudoku(puzzle: number[81], -1 = blank, strict = false)
// .getSolution() -> number[81]. strict=true throws Error('puzzle is not one-solution sudoku') when the
// puzzle has more than one solution, which is used here for limit=2. Throws when there is no solution.
import { Sudoku } from '../dist/vendor/forfuns-sudoku/index.js';
import { makeCompetitor, toFlat, flatToString } from './_competitor.js';
export default makeCompetitor({
  id: 'forfuns-sudoku', label: '@forfuns/sudoku', version: '1.3.0', licence: 'Apache-2.0', kind: 'js', supportsCount: true,
  prepare: (p) => toFlat(p, -1),
  run: (board, limit) => {
    try { return new Sudoku(board, limit > 1).getSolution(); } catch (e) {
      const m = String(e && e.message);
      if (m.includes('not one-solution')) return 2;
      if (m.includes('not found the solution')) return 0;
      throw e;
    }
  },
  finish: (raw, p, limit) => (typeof raw === 'number' ? { solution: null, count: Math.min(raw, limit) } : { solution: flatToString(raw), count: 1 }),
});
