// sudokublitz 1.0.0 (MIT) — "high-performance", bitmask backtracking with MRV.
// API: solve(new Board(str81), {stopAtFirst, maxSolutions}) -> {count, solution: string | null}.
import { Board, solve } from '../dist/vendor/sudokublitz/index.js';
import { makeCompetitor } from './_competitor.js';
export default makeCompetitor({
  id: 'sudokublitz', label: 'sudokublitz', version: '1.0.0', licence: 'MIT', kind: 'js', supportsCount: true,
  run: (p, limit) => {
    const r = limit === 1 ? solve(new Board(p)) : solve(new Board(p), { stopAtFirst: false, maxSolutions: limit });
    return { solution: r.solution, count: r.count };
  },
});
