// Node timing of wasm engine variants (round 4, wasm magictour question).
//   node wb.mjs --jobs mt:1,mt:2,kag:1 --solvers lab0:apex,lab0:tdoku_port,... [--passes 15] [--inv a]
// job = <set>:<limit>[:<passes>]; set = mt | kag | k17 | h1106 | h1905 (as the browser harness takes
// them: first 2,000 puzzles, magictour 1,465, forum_hardest_1106 375) or a file stem in this directory.
// solver spec <module stem>:<engine name>; module = <stem>.wasm next to this script. Engines not in the
// module's ENGINES list are created through the lab export `make_engine`.
// Whole passes over the puzzle list through the batch boundary, variants interleaved pass by pass
// (order rotated every pass). One JSON line per job and solver: floor and median in us per puzzle,
// nodes per puzzle, count sum. The first solver is the ratio base.
import fs from 'node:fs';
import path from 'node:path';
const K = path.dirname(new URL(import.meta.url).pathname);
const D = '/home/user/sudoku-solver-rust/third_party/tdoku/data/';
const SETS = { mt: D + 'puzzles3_magictour_top1465', kag: D + 'puzzles0_kaggle', k17: D + 'puzzles2_17_clue', h1106: D + 'puzzles6_forum_hardest_1106', h1905: D + 'puzzles5_forum_hardest_1905_11+', unb: D + 'puzzles1_unbiased', serg: D + 'puzzles7_serg_benchmark', gen: D + 'puzzles8_gen_puzzles' };
const a = {};
for (let i = 2; i < process.argv.length; i++) { const k = process.argv[i].slice(2); const v = process.argv[i + 1]; if (v !== undefined && !v.startsWith('--')) { a[k] = v; i++; } else a[k] = true; }
const warm = +(a.warm || 3), maxMs = +(a.maxms || 52000);
const mods = {};
async function mod(stem) {
  if (mods[stem]) return mods[stem];
  const { instance } = await WebAssembly.instantiate(fs.readFileSync(path.join(K, stem + '.wasm')), {});
  const ex = instance.exports, names = [];
  for (let i = 0; i < ex.engine_count(); i++) names.push(Buffer.from(new Uint8Array(ex.memory.buffer, ex.engine_name_ptr(i), ex.engine_name_len(i))).toString('latin1'));
  return (mods[stem] = { ex, names });
}
const solvers = [];
for (const spec of a.solvers.split(',')) {
  const [stem, name] = spec.split(':');
  const m = await mod(stem);
  let id = m.names.indexOf(name);
  if (id < 0) {
    if (!m.ex.make_engine) throw new Error(`${spec}: not in module and no make_engine`);
    const ip = m.ex.in_ptr();
    new Uint8Array(m.ex.memory.buffer, ip, 81).set(Buffer.from(name, 'latin1'));
    id = m.ex.make_engine(name.length);
    if (id === 0xffffffff || id < 0) throw new Error(`unknown engine ${spec}`);
    m.names[id] = name;
  }
  solvers.push({ spec, ex: m.ex, id });
}
const t00 = performance.now();
for (const job of a.jobs.split(',')) {
  const [set, lim, pp] = job.split(':');
  const limit = +lim, passes = +(pp || a.passes || 15);
  const file = SETS[set] || path.join(K, set + '.txt');
  const lines = fs.readFileSync(file, 'latin1').split('\n').filter((l) => l.length >= 81 && l[0] !== '#').map((l) => l.slice(0, 81));
  const n = Math.min(+(a.n || 2000), lines.length);
  const puz = Buffer.from(lines.slice(0, n).join(''), 'latin1');
  const run = (s) => {
    const p = s.ex.batch_reserve(n);
    new Uint8Array(s.ex.memory.buffer).set(puz, p);
    const t = performance.now();
    const sum = s.ex.solve_batch(s.id, n, limit);
    return [(performance.now() - t) * 1000 / n, sum];
  };
  for (const s of solvers) {
    s.t = [];
    for (let w = 0; w < warm; w++) s.sum = run(s)[1];
    s.nodes = undefined;
    if (s.ex.engine_nodes) { const b = s.ex.engine_nodes(s.id); run(s); s.nodes = (s.ex.engine_nodes(s.id) - b) / n; }
  }
  let done = 0;
  for (let p = 0; p < passes && (performance.now() - t00 < maxMs || p < 5); p++) {
    for (let k = 0; k < solvers.length; k++) { const s = solvers[(k + p) % solvers.length]; const [us, sum] = run(s); if (sum !== s.sum) throw new Error('unstable count'); s.t.push(us); }
    done++;
  }
  for (const s of solvers) { const v = s.t.slice().sort((x, y) => x - y); s.floor = v[0]; s.med = v[v.length >> 1]; }
  const base = solvers[0];
  for (const s of solvers) {
    console.log(JSON.stringify({ inv: a.inv || '', set, n, limit, solver: s.spec, floor: +s.floor.toFixed(4), med: +s.med.toFixed(4), rfloor: +(s.floor / base.floor).toFixed(4), rmed: +(s.med / base.med).toFixed(4), nodes: s.nodes === undefined ? null : +s.nodes.toFixed(4), sum: s.sum, passes: done }));
  }
}
console.error(`${a.inv || ''} ${a.jobs} wall ${((performance.now() - t00) / 1000).toFixed(1)} s`);
