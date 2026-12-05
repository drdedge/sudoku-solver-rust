// sudogame 2.0.1 (MIT per package.json, no LICENSE file) — SAT encoding solved with logic-solver (MiniSat
// compiled to asm.js). README: "SpeedSolver ... a fast and efficient algorithm".
// API: new SpeedSolver({size: 3}).solve(grid: number[9][9], 0 = blank) -> {question, solution: number[9][9] | null}.
// One solver instance is reused for every puzzle, as in the README (the clauses are built once in the
// constructor, each solve() is a solveAssuming() call). First solution only (LazySolver enumerates all
// solutions through a generator and is not used here).
import { SpeedSolver } from '../dist/vendor/sudogame/index.js';
import { makeCompetitor, toRows, rowsToString, first } from './_competitor.js';
let solver = null;
export default makeCompetitor({
  id: 'sudogame', label: 'sudogame (SpeedSolver, SAT)', version: '2.0.1', licence: 'MIT (package.json only)', kind: 'js', supportsCount: false,
  init: async () => { solver = new SpeedSolver({ size: 3 }); },
  prepare: (p) => toRows(p, 0),
  run: (grid) => solver.solve(grid),
  finish: (r) => first(r && r.solution ? rowsToString(r.solution) : null),
});
