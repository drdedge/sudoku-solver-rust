// Untimed: per-puzzle node-count distribution of several engines.  node tail2.mjs <module stem> <eng,eng,...> <set>...
import fs from 'node:fs';
import path from 'node:path';
const K = path.dirname(new URL(import.meta.url).pathname);
const D = '/home/user/sudoku-solver-rust/third_party/tdoku/data/';
const SETS = { mt: D + 'puzzles3_magictour_top1465', k17: D + 'puzzles2_17_clue', h1106: D + 'puzzles6_forum_hardest_1106', h1905: D + 'puzzles5_forum_hardest_1905_11+' };
const [stem, engs, ...sets] = process.argv.slice(2);
const { instance } = await WebAssembly.instantiate(fs.readFileSync(path.join(K, stem + '.wasm')), {});
const ex = instance.exports;
function engine(name) {
  for (let i = 0; i < ex.engine_count(); i++) if (Buffer.from(new Uint8Array(ex.memory.buffer, ex.engine_name_ptr(i), ex.engine_name_len(i))).toString('latin1') === name) return i;
  const ip = ex.in_ptr();
  new Uint8Array(ex.memory.buffer, ip, 81).set(Buffer.from(name, 'latin1'));
  return ex.make_engine(name.length);
}
const es = engs.split(',').map((n) => [n, engine(n)]);
const q = (v, p) => v[Math.min(v.length - 1, Math.floor(p * v.length))];
for (const set of sets) {
  const lines = fs.readFileSync(SETS[set] || path.join(K, set + '.txt'), 'latin1').split('\n').filter((l) => l.length >= 81 && l[0] !== '#').map((l) => l.slice(0, 81)).slice(0, 2000);
  for (const limit of [1, 2]) {
    for (const [n, id] of es) {
      const v = lines.map((l) => { const ip = ex.in_ptr(); new Uint8Array(ex.memory.buffer, ip, 81).set(Buffer.from(l, 'latin1')); ex.solve(id, limit); return ex.last_nodes(); }).sort((x, y) => x - y);
      console.log(`| ${set} | ${limit} | \`${n}\` | ${(v.reduce((x, y) => x + y, 0) / v.length).toFixed(2)} | ${q(v, 0.5)} | ${q(v, 0.9)} | ${q(v, 0.99)} | ${v[v.length - 1]} |`);
    }
  }
}
