// qqwing 1.3.4 (GPL-2.0 per package.json, no LICENSE file in the tarball) — JavaScript port of QQWing
// (logic techniques + guessing). API: q = new qqwing(); q.setPuzzle(number[81], 0 = blank); q.solve() ->
// boolean; q.getSolutionString(); q.countSolutions() -> number (counts ALL solutions, never stops at 2).
// limit=1: solve() + getSolutionString(). limit=2: countSolutions() only (count, no grid), because the
// package has no call that returns both. NOTE: solve() shuffles its guess order with Math.random(), so
// its run time on puzzles that need guessing is not deterministic.
import QQWing from '../dist/vendor/qqwing/index.js';
import { makeCompetitor, toFlat } from './_competitor.js';
let q = null;
export default makeCompetitor({
  id: 'qqwing', label: 'qqwing (JS port)', version: '1.3.4', licence: 'GPL-2.0 (package.json only)', kind: 'js', supportsCount: true,
  notes: 'limit=2 returns the count only; solve() randomises guess order',
  init: async () => { q = new QQWing(); q.setPrintStyle(QQWing.PrintStyle.ONE_LINE); },
  prepare: (p) => toFlat(p, 0),
  run: (flat, limit) => {
    q.setPuzzle(flat);
    if (limit > 1) return q.countSolutions();
    return q.solve() ? q.getSolutionString() : null;
  },
  finish: (raw, p, limit) => (typeof raw === 'number' ? { solution: null, count: Math.min(raw, limit) }
    : { solution: raw ? raw.slice(0, 81) : null, count: raw ? 1 : 0 }),
});
