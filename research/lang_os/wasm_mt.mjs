// wasm simd128 + worker threads: batch throughput vs number of workers (SEPARATE category).
// Node 22 worker_threads stand in for browser Web Workers; puzzles are shared through one
// SharedArrayBuffer (in a browser that needs cross-origin isolation, COOP+COEP headers).
// Each worker instantiates its own copy of engine/npm's wasm module and calls solveBatch on
// its slice; a batch's wall time is taken as first worker start to last worker end.
//   node wasm_mt.mjs <dataset> <golden.sol> <n> <reps> <threads,comma> [limit]
import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads';
import { readFileSync } from 'node:fs';
const API = new URL('../../engine/npm/index.mjs', import.meta.url).href;

if (!isMainThread) {
  const { sab, from, to, limit } = workerData;
  const api = await import(API);
  await api.init();
  api.setEngine('tdoku_port');
  const bytes = new Uint8Array(sab).slice(from * 81, to * 81);   // private copy of this worker's slice
  api.solveBatch(bytes, Math.min(64, to - from), limit, null);   // warm up the code
  parentPort.postMessage({ ready: true });
  parentPort.on('message', (m) => {
    if (m === 'exit') process.exit(0);
    const t0 = performance.timeOrigin + performance.now();
    const sum = api.solveBatch(bytes, to - from, limit, null);
    const t1 = performance.timeOrigin + performance.now();
    parentPort.postMessage({ t0, t1, sum });
  });
} else {
  const [dataset, golden, nArg, repsArg, threadsArg, limitArg] = process.argv.slice(2);
  const limit = Number(limitArg ?? 2), reps = Number(repsArg);
  let lines = readFileSync(dataset, 'latin1').split('\n').filter((l) => l.length >= 81 && !l.startsWith('#'));
  let gold = readFileSync(golden, 'latin1').split('\n').filter((l) => l.length >= 83).map((l) => Math.min(Number(l.split(' ')[1]), limit));
  if (lines.length !== gold.length) throw new Error('golden mismatch');
  const n = Number(nArg) > 0 ? Math.min(Number(nArg), lines.length) : lines.length;
  if (n < lines.length) { const step = lines.length / n; const idx = Array.from({ length: n }, (_, i) => Math.floor(i * step)); lines = idx.map((i) => lines[i]); gold = idx.map((i) => gold[i]); }
  const expect = gold.reduce((a, b) => a + b, 0);
  const sab = new SharedArrayBuffer(n * 81); const u8 = new Uint8Array(sab);
  lines.forEach((l, i) => { for (let j = 0; j < 81; j++) u8[i * 81 + j] = l.charCodeAt(j); });
  for (const t of threadsArg.split(',').map(Number)) {
    const workers = [];
    for (let k = 0; k < t; k++) workers.push(new Worker(new URL(import.meta.url), { workerData: { sab, from: Math.floor((k * n) / t), to: Math.floor(((k + 1) * n) / t), limit } }));
    await Promise.all(workers.map((w) => new Promise((res) => w.once('message', res))));
    const walls = [];
    for (let r = 0; r < reps; r++) {
      const out = await Promise.all(workers.map((w) => new Promise((res) => { w.once('message', res); w.postMessage('go'); })));
      const sum = out.reduce((a, o) => a + o.sum, 0);
      if (sum !== expect) throw new Error(`validation failed: solution-count sum ${sum}, golden ${expect}`);
      walls.push(Math.max(...out.map((o) => o.t1)) - Math.min(...out.map((o) => o.t0)));
    }
    walls.sort((a, b) => a - b);
    const best = walls[0], med = walls[walls.length >> 1];
    console.log(JSON.stringify({ category: 'wasm simd128 + worker threads (Node ' + process.version + ')', dataset: dataset.split('/').pop(), n, limit, workers: t, count_sum_validated: true,
      best_pps: Math.round(n / best * 1000), median_pps: Math.round(n / med * 1000), best_us_per_puzzle_wall: +(best * 1000 / n).toFixed(4) }));
    workers.forEach((w) => w.postMessage('exit'));
    await Promise.all(workers.map((w) => new Promise((res) => w.once('exit', res))));
  }
}
