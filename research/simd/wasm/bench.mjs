// Node timing of the wasm front end against tdoku_port (wasm simd128) and hydrosudoku's
// scalar band engine, all in one module. Usage:
//   node bench.mjs <module.wasm> <dataset> [n=50000] [limit=2] [passes=7]
import { readFileSync } from 'node:fs';
const [, , wasmPath, dataset, nArg = '50000', limitArg = '2', passesArg = '7'] = process.argv;
const names = ['tdoku_port', 'fe_w1', 'fes_w1', 'hydro_subband'];
const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
const w = instance.exports;
const lines = readFileSync(dataset, 'latin1').split('\n').filter((l) => l.length >= 81 && !l.startsWith('#'));
const n = Math.min(+nArg, lines.length), limit = +limitArg, passes = +passesArg;
const ptr = w.batch_reserve(n);
let mem = new Uint8Array(w.memory.buffer);
for (let i = 0; i < n; i++) {
  const l = lines[Math.floor((i * lines.length) / n)];
  for (let j = 0; j < 81; j++) mem[ptr + i * 81 + j] = l.charCodeAt(j);
}
const best = names.map(() => Infinity), sums = names.map(() => 0);
let ref = null, mismatches = names.map(() => 0);
for (let p = 0; p < passes; p++) {
  for (let e = 0; e < names.length; e++) {
    const t = process.hrtime.bigint();
    sums[e] = w.solve_batch(e, n, limit);
    const ns = Number(process.hrtime.bigint() - t) / n;
    best[e] = Math.min(best[e], ns);
    if (p === 0 && e < 3) {
      // engines 0..2 return the first solution at any limit: compare the grids
      const out = new Uint8Array(w.memory.buffer, w.batch_out_ptr(), n * 81).slice();
      if (e === 0) ref = out;
      else for (let i = 0; i < n * 81; i++) if (out[i] !== ref[i]) { mismatches[e]++; }
    }
  }
}
const ds = dataset.split('/').pop();
for (let e = 0; e < names.length; e++)
  console.log(`${ds} limit ${limit} n ${n}  ${names[e].padEnd(14)} ${best[e].toFixed(1).padStart(9)} ns/puzzle  x${(best[e] / best[0]).toFixed(3)} vs tdoku_port  solutions ${sums[e]}${e > 0 && e < 3 ? `  differing solution bytes vs tdoku_port ${mismatches[e]}` : ''}`);
