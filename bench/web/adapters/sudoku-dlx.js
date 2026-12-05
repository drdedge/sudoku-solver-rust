// sudoku-dlx 2.0.1 (MIT) — dancing links. API: solveString(sudoku: 81-char string, all?: boolean) ->
// SudokuCell[][] (one {number,row,col}[] per solution). all=false: first solution; all=true: every solution
// (there is no "stop at 2", so limit=2 is run as "find all", which is the same work for unique puzzles).
import { solveString } from '../dist/vendor/sudoku-dlx/index.js';
import { makeCompetitor, flatToString } from './_competitor.js';
export default makeCompetitor({
  id: 'sudoku-dlx', label: 'sudoku-dlx', version: '2.0.1', licence: 'MIT', kind: 'js', supportsCount: true,
  run: (p, limit) => solveString(p, limit > 1),
  finish: (sols, p, limit) => {
    if (!sols || !sols.length) return { solution: null, count: 0 };
    const a = new Array(81).fill(-1);
    for (const c of sols[0]) a[c.row * 9 + c.col] = c.number;
    return { solution: flatToString(a), count: Math.min(sols.length, limit) };
  },
});
