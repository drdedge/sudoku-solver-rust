// Differential test of the shipped WebAssembly package (engine/npm) in Node: every puzzle of
// every dataset, both modes, through the public JS API, against the golden answers.
//
//   node bench/scripts/differential_wasm.mjs <simd|nosimd> <engine> [dataset names...]  >> out.jsonl
//
// Per puzzle: count == golden count clamped to the limit; no solution when the count is 0;
// the golden grid when the puzzle has exactly one solution; otherwise a grid that passes the
// referee below (each row, column and box a permutation, clues respected).
// One JSON line per (build, engine, dataset, limit). Exit code 1 if any line is not ok.
// Not a timing run: keep it off the timing core (taskset -c 0-2).
import { readFileSync, readdirSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { init, solve, setEngine } from '../../engine/npm/index.mjs';

const root = new URL('../../', import.meta.url);
const [build, engine, ...only] = process.argv.slice(2);
if (!['simd', 'nosimd'].includes(build) || !engine) {
  console.error('usage: differential_wasm.mjs <simd|nosimd> <engine> [datasets...]');
  process.exit(2);
}
const wasmFile = `engine/npm/sudoku_engine.${build}.wasm`;
const sha = createHash('sha256').update(readFileSync(new URL(wasmFile, root))).digest('hex');
await init({ simd: build === 'simd', engine });
setEngine(engine);

const lines = (path, min) => readFileSync(new URL(path, root), 'latin1').split('\n').filter((l) => l.length >= min && l[0] !== '#');
const seen = new Uint16Array(27);
function referee(p, s) {
  if (s === null || s.length !== 81) return false;
  seen.fill(0);
  for (let i = 0; i < 81; i++) {
    const d = s.charCodeAt(i) - 48;
    if (d < 1 || d > 9) return false;
    const c = p.charCodeAt(i) - 48;
    if (c >= 1 && c <= 9 && c !== d) return false;
    const r = (i / 9) | 0, col = i % 9, b = ((r / 3) | 0) * 3 + ((col / 3) | 0), bit = 1 << d;
    if ((seen[r] & bit) || (seen[9 + col] & bit) || (seen[18 + b] & bit)) return false;
    seen[r] |= bit; seen[9 + col] |= bit; seen[18 + b] |= bit;
  }
  return true;
}

const datasets = [
  ...readdirSync(new URL('third_party/tdoku/data/', root)).filter((f) => f.startsWith('puzzles')).sort().map((f) => [f, `third_party/tdoku/data/${f}`]),
  ['mixed', 'bench/data/mixed'], ['props', 'bench/data/props'],
].filter(([name]) => only.length === 0 || only.includes(name));

let bad = 0;
for (const [name, path] of datasets) {
  const ps = lines(path, 81), gs = lines(`bench/golden/full/${name}.sol`, 83);
  for (const limit of [1, 2]) {
    const row = { solver: engine, wasm: wasmFile, wasm_sha256: sha, build, dataset: name, limit, n: ps.length, node: process.version, status: 'ok' };
    if (ps.length !== gs.length) { row.status = 'wrong'; row.detail = `puzzles ${ps.length} != golden ${gs.length}`; }
    let nodes = 0;
    for (let i = 0; i < ps.length && row.status === 'ok'; i++) {
      const p = ps[i].slice(0, 81), g = gs[i], gcount = g.charCodeAt(82) - 48, want = Math.min(gcount, limit);
      const r = solve(p, { limit });
      nodes += r.nodes;
      let ok = r.count === want;
      if (ok) ok = want === 0 ? r.solution === null : gcount === 1 ? r.solution === g.slice(0, 81) : referee(p, r.solution);
      if (!ok) { row.status = 'wrong'; row.detail = `puzzle index ${i} (${p}): count ${r.count}, expected ${want}, solution ${r.solution}`; }
    }
    row.branch_nodes = nodes;
    if (row.status !== 'ok') bad++;
    console.log(JSON.stringify(row));
  }
}
process.exit(bad ? 1 : 0);
