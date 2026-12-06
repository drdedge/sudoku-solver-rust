// Untimed differential check of wasm engine variants against a reference engine of the same module.
//   node check.mjs <module stem> <ref engine> <cand,cand,...> [sets...]
// Per set and limit: count per puzzle must match the reference; the solution must be a valid
// completion of the puzzle (and equal to the reference's when the puzzle is unique at limit 2).
// Prints nodes per puzzle for every engine. Exit code 1 on any mismatch.
import fs from 'node:fs';
import path from 'node:path';
const K = path.dirname(new URL(import.meta.url).pathname);
const D = '/home/user/sudoku-solver-rust/third_party/tdoku/data/';
const B = '/home/user/sudoku-solver-rust/.claude/worktrees/agent-a7660ecf91125bc68/bench/data/';
const SETS = { mt: D + 'puzzles3_magictour_top1465', kag: D + 'puzzles0_kaggle', k17: D + 'puzzles2_17_clue', h1106: D + 'puzzles6_forum_hardest_1106', h1905: D + 'puzzles5_forum_hardest_1905_11+', props: B + 'props', mixed: B + 'mixed' };
const [stem, refName, cands, ...sets0] = process.argv.slice(2);
const sets = sets0.length ? sets0 : ['mt', 'kag', 'k17', 'h1106', 'h1905', 'mtp', 'mtm1', 'h1106p', 'h1905p', 'k17p', 'serg2k', 'unb2k', 'gen2k', 'props', 'mixed'];
const { instance } = await WebAssembly.instantiate(fs.readFileSync(path.join(K, stem + '.wasm')), {});
const ex = instance.exports;
const names = [];
for (let i = 0; i < ex.engine_count(); i++) names.push(Buffer.from(new Uint8Array(ex.memory.buffer, ex.engine_name_ptr(i), ex.engine_name_len(i))).toString('latin1'));
function engine(name) {
  let id = names.indexOf(name);
  if (id < 0) {
    const ip = ex.in_ptr();
    new Uint8Array(ex.memory.buffer, ip, 81).set(Buffer.from(name, 'latin1'));
    id = ex.make_engine(name.length);
    if (id === 0xffffffff) throw new Error('unknown engine ' + name);
    names[id] = name;
  }
  return id;
}
const ref = engine(refName), cs = cands.split(',').map((n) => [n, engine(n)]);
function valid(sol, p) {
  for (let i = 0; i < 81; i++) { const c = sol[i]; if (c < 49 || c > 57) return false; const q = p[i]; if (q >= 49 && q <= 57 && q !== c) return false; }
  for (let u = 0; u < 27; u++) {
    let m = 0;
    for (let k = 0; k < 9; k++) {
      const cell = u < 9 ? u * 9 + k : u < 18 ? k * 9 + (u - 9) : (Math.floor((u - 18) / 3) * 3 + Math.floor(k / 3)) * 9 + ((u - 18) % 3) * 3 + (k % 3);
      m |= 1 << (sol[cell] - 49);
    }
    if (m !== 511) return false;
  }
  return true;
}
let bad = 0, checks = 0;
for (const set of sets) {
  const file = SETS[set] || path.join(K, set + '.txt');
  const lines = fs.readFileSync(file, 'latin1').split('\n').filter((l) => l.length >= 81 && l[0] !== '#').map((l) => l.slice(0, 81)).slice(0, +(process.env.N || 20000));
  for (const limit of [1, 2]) {
    const nodes = new Map(cs.map(([n]) => [n, 0]));
    let refNodes = 0;
    for (const l of lines) {
      const p = Buffer.from(l, 'latin1');
      const ip = ex.in_ptr(), op = ex.out_ptr();
      new Uint8Array(ex.memory.buffer, ip, 81).set(p);
      const rc = ex.solve(ref, limit);
      refNodes += ex.last_nodes();
      const rsol = Buffer.from(new Uint8Array(ex.memory.buffer, op, 81));
      // uniqueness is known from the reference only at limit 2
      for (const [n, id] of cs) {
        new Uint8Array(ex.memory.buffer, ip, 81).set(p);
        const c = ex.solve(id, limit);
        nodes.set(n, nodes.get(n) + ex.last_nodes());
        const sol = new Uint8Array(ex.memory.buffer, op, 81);
        checks++;
        if (c !== rc) { bad++; if (bad < 10) console.log(`MISMATCH count ${set} L${limit} ${n}: ${c} != ${rc} ${l}`); continue; }
        if (c >= 1 && !valid(sol, p)) { bad++; if (bad < 10) console.log(`MISMATCH invalid ${set} L${limit} ${n} ${l}`); continue; }
        if (limit === 2 && rc === 1 && Buffer.compare(Buffer.from(sol), rsol) !== 0) { bad++; if (bad < 10) console.log(`MISMATCH solution ${set} L${limit} ${n} ${l}`); }
      }
    }
    console.log(`${set} n=${lines.length} L${limit} nodes/puzzle ${refName} ${(refNodes / lines.length).toFixed(4)} ` + cs.map(([n]) => `${n} ${(nodes.get(n) / lines.length).toFixed(4)}`).join(' '));
  }
}
console.log(`${checks} checks, ${bad} mismatches`);
process.exit(bad ? 1 : 0);
