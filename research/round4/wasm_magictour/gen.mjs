// Held-out sets for the wasm magictour question (deterministic; untimed).
//   node gen.mjs
// mtp.txt    : magictour, every puzzle transformed: digits relabelled, rows permuted within bands,
//              bands permuted, columns within stacks, stacks, optional transpose (seed 20261206)
// mtm1.txt   : magictour with one clue removed from each puzzle (all 1,465)
// mtm1s.txt  : the puzzles of mtm1 with at least two solutions
// h1106p.txt : forum_hardest_1106 transformed the same way (seed 7)
// h1905p.txt : first 2,000 of forum_hardest_1905_11+ transformed (seed 11)
// k17p.txt   : first 2,000 of 17_clue transformed (seed 13)
import fs from 'node:fs';
import path from 'node:path';
const K = path.dirname(new URL(import.meta.url).pathname);
const D = '/home/user/sudoku-solver-rust/third_party/tdoku/data/';
const read = (f, n) => fs.readFileSync(f, 'latin1').split('\n').filter((l) => l.length >= 81 && l[0] !== '#').map((l) => l.slice(0, 81)).slice(0, n);
function rng(seed) { let s = BigInt(seed) | 1n; return () => { s ^= s << 13n; s &= (1n << 64n) - 1n; s ^= s >> 7n; s ^= s << 17n; s &= (1n << 64n) - 1n; return Number(s >> 11n) / 2 ** 53; }; }
function shuffled(r, k) { const a = [...Array(k).keys()]; for (let i = k - 1; i > 0; i--) { const j = Math.floor(r() * (i + 1)); [a[i], a[j]] = [a[j], a[i]]; } return a; }
function transform(p, r) {
  const dig = shuffled(r, 9);
  const lines = () => { const bands = shuffled(r, 3); const out = []; for (const b of bands) for (const i of shuffled(r, 3)) out.push(3 * b + i); return out; };
  const rows = lines(), cols = lines(), tr = r() < 0.5;
  let o = '';
  for (let i = 0; i < 9; i++) for (let j = 0; j < 9; j++) {
    const c = tr ? p[cols[j] * 9 + rows[i]] : p[rows[i] * 9 + cols[j]];
    o += c >= '1' && c <= '9' ? String(dig[+c - 1] + 1) : '.';
  }
  return o;
}
const { instance } = await WebAssembly.instantiate(fs.readFileSync(path.join(K, 'ship0.wasm')), {});
const ex = instance.exports;
const id = 1; // tdoku_port
function count(p, limit) { const ip = ex.in_ptr(); new Uint8Array(ex.memory.buffer, ip, 81).set(Buffer.from(p, 'latin1')); return ex.solve(id, limit); }
function emit(name, list) { fs.writeFileSync(path.join(K, name + '.txt'), list.join('\n') + '\n'); console.log(name, list.length); }
const mt = read(D + 'puzzles3_magictour_top1465', 1e9);
let r = rng(20261206);
const mtp = mt.map((p) => transform(p, r));
for (const p of mtp) if (count(p, 2) !== 1) throw new Error('transformed puzzle is not unique');
emit('mtp', mtp);
r = rng(4242);
const m1 = mt.map((p) => { const cl = []; for (let i = 0; i < 81; i++) if (p[i] >= '1' && p[i] <= '9') cl.push(i); const k = cl[Math.floor(r() * cl.length)]; return p.slice(0, k) + '.' + p.slice(k + 1); });
emit('mtm1', m1);
emit('mtm1s', m1.filter((p) => count(p, 2) === 2));
r = rng(7);
emit('h1106p', read(D + 'puzzles6_forum_hardest_1106', 1e9).map((p) => transform(p, r)));
r = rng(11);
emit('h1905p', read(D + 'puzzles5_forum_hardest_1905_11+', 2000).map((p) => transform(p, r)));
r = rng(13);
emit('k17p', read(D + 'puzzles2_17_clue', 2000).map((p) => transform(p, r)));
