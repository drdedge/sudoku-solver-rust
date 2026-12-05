// @lulek1410/sudokudlx 1.0.9 (MIT) — fork of dlxlib (Knuth's Algorithm X with dancing links) plus Sudoku
// helpers. API (README): m = SudokuToOptionsMatrixConverter.createOptionsMatrix(grid: number[9][9], 0 = blank);
// sols = new Dlx().solve(m, numSolutions); convertSolutionToSudoku(m, sols[0]) -> number[9][9].
// The three calls together are the package's solve API and are all inside the timed region.
import { Dlx, SudokuToOptionsMatrixConverter, convertSolutionToSudoku } from '../dist/vendor/lulek1410-sudokudlx/index.js';
import { makeCompetitor, toRows, rowsToString } from './_competitor.js';
export default makeCompetitor({
  id: 'lulek1410-sudokudlx', label: '@lulek1410/sudokudlx', version: '1.0.9', licence: 'MIT', kind: 'js', supportsCount: true,
  prepare: (p) => toRows(p, 0),
  run: (grid, limit) => {
    const m = SudokuToOptionsMatrixConverter.createOptionsMatrix(grid);
    const sols = new Dlx().solve(m, limit);
    return sols && sols.length ? { n: sols.length, grid: convertSolutionToSudoku(m, sols[0]) } : null;
  },
  finish: (r, p, limit) => (r ? { solution: rowsToString(r.grid), count: Math.min(r.n, limit) } : { solution: null, count: 0 }),
});
