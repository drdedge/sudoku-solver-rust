// openzeloku 0.1.0 (MIT) — "fast, dependency-free". API: solve(grid: number[81], size 9) -> number[81] | null;
// countSolutions(grid, size, limit) -> {solved, unique, solution, solutionCount}.
import { solve, countSolutions } from '../dist/vendor/openzeloku/index.js';
import { makeCompetitor, toFlat, flatToString, first } from './_competitor.js';
export default makeCompetitor({
  id: 'openzeloku', label: 'openzeloku', version: '0.1.0', licence: 'MIT', kind: 'js', supportsCount: true,
  prepare: (p) => toFlat(p, 0),
  run: (grid, limit) => (limit === 1 ? solve(grid, 9) : countSolutions(grid, 9, limit)),
  finish: (r, p, limit) => (limit === 1 ? first(r ? flatToString(r) : null) : { solution: r.solution ? flatToString(r.solution) : null, count: Math.min(r.solutionCount, limit) }),
});
