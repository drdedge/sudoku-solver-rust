// node engine/npm/test.mjs : every engine, simd and scalar wasm builds, both modes,
// against the frozen golden answers (property corpus + mixed corpus).
import { readFileSync } from 'node:fs';
import { init, solve, solveBatch, setEngine, engines } from './index.mjs';
const root = new URL('../../bench/', import.meta.url);
const lines = (f, min) => readFileSync(new URL(f, root), 'latin1').split('\n').filter(l => l.length >= min && l[0] !== '#');
// minimal referee: is `s` a complete valid grid agreeing with puzzle `p`?
function solves(p, s) {
  const seen = new Set();
  for (let i = 0; i < 81; i++) {
    const d = s[i]; if (!(d >= '1' && d <= '9')) return false;
    if (p[i] >= '1' && p[i] <= '9' && p[i] !== d) return false;
    const r = (i / 9) | 0, c = i % 9, b = ((r / 3) | 0) * 3 + ((c / 3) | 0);
    for (const k of [`r${r}${d}`, `c${c}${d}`, `b${b}${d}`]) { if (seen.has(k)) return false; seen.add(k); }
  }
  return true;
}
let checks = 0;
for (const simd of [true, false]) {
  const info = await init({ simd });
  for (const name of engines()) {
    setEngine(name);
    for (const [pf, gf] of [['data/props', 'golden/props.sol'], ['data/mixed', 'golden/mixed.sol']]) {
      const ps = lines(pf, 81).map(l => l.slice(0, 81)), gs = lines(gf, 83);
      for (const limit of [1, 2]) {
        let sum = 0;
        ps.forEach((p, i) => {
          const gold = gs[i].slice(0, 81), gcount = +gs[i][82], want = Math.min(gcount, limit);
          const r = solve(p, { limit });
          if (r.count !== want) throw new Error(`${name} simd=${simd} ${pf}[${i}] limit ${limit}: count ${r.count} != ${want}`);
          if (want === 0 ? r.solution !== null : gcount === 1 ? r.solution !== gold : !solves(p, r.solution))
            throw new Error(`${name} simd=${simd} ${pf}[${i}] limit ${limit}: bad solution`);
          sum += want; checks++;
        });
        const bytes = new Uint8Array(Buffer.from(ps.join(''), 'latin1')), out = new Uint8Array(ps.length * 81);
        if (solveBatch(bytes, ps.length, limit, out) !== sum) throw new Error(`${name} batch count sum`);
      }
    }
  }
  console.log(`simd=${info.simd} engines=${info.engines.join(',')} ok`);
}
console.log(`${checks} checks passed`);
