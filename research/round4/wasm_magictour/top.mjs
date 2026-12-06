// Untimed: write the top decile of a set by node count of one engine at limit 2.
//   node top.mjs <module stem> <engine> <set> <out stem>
// (h1106top / h1905top / mttop were made the same way with engine apex_cheap: biased against that rule;
//  the *topv sets use apex_rw120, the opposite bias.)
import fs from 'node:fs';
import path from 'node:path';
const K = path.dirname(new URL(import.meta.url).pathname);
const D = '/home/user/sudoku-solver-rust/third_party/tdoku/data/';
const SETS = { mt: D + 'puzzles3_magictour_top1465', k17: D + 'puzzles2_17_clue', h1106: D + 'puzzles6_forum_hardest_1106', h1905: D + 'puzzles5_forum_hardest_1905_11+' };
const [stem, eng, set, out] = process.argv.slice(2);
const { instance } = await WebAssembly.instantiate(fs.readFileSync(path.join(K, stem + '.wasm')), {});
const ex = instance.exports;
let ip = ex.in_ptr();
new Uint8Array(ex.memory.buffer, ip, 81).set(Buffer.from(eng, 'latin1'));
const id = ex.make_engine(eng.length);
if (id === 0xffffffff) throw new Error('unknown engine');
const lines = fs.readFileSync(SETS[set], 'latin1').split('\n').filter((l) => l.length >= 81 && l[0] !== '#').map((l) => l.slice(0, 81)).slice(0, 2000);
const v = lines.map((l, i) => { ip = ex.in_ptr(); new Uint8Array(ex.memory.buffer, ip, 81).set(Buffer.from(l, 'latin1')); ex.solve(id, 2); return [ex.last_nodes(), i]; });
v.sort((a, b) => b[0] - a[0] || a[1] - b[1]);
const top = v.slice(0, Math.ceil(lines.length / 10));
fs.writeFileSync(path.join(K, out + '.txt'), top.map(([, i]) => lines[i]).join('\n') + '\n');
console.log(`${out}: ${top.length} puzzles, ${eng} nodes at limit 2 from ${top[top.length - 1][0]} to ${top[0][0]}`);
