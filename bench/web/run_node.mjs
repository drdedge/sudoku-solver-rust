#!/usr/bin/env node
// Node runner for OUR OWN JavaScript solver only (baseline/engine.js). Same pass logic as the browser
// (lib/passes.js), same datasets, same reference files, same validation. It never loads a competitor
// package: those are untrusted and only ever run inside a browser Worker.
//
//   node bench/web/run_matrix.mjs --node      (one short lock hold per dataset), or directly:
//   flock /tmp/sudoku-bench.lock taskset -c 3 node bench/web/run_node.mjs --datasets <one dataset>
//
// Options: --datasets a,b  --n 10000,1000,100 (every n is run)  --warmup 10 --passes 20  --limits 1,2
//          --min-pass-ms 50 --min-warmup-ms 2000 --max-warmup-ms 15000 --cell-budget-ms 60000
//          --out bench/results/raw/node.json  --merge (add to an existing file; used by run_matrix.mjs --node,
//          which runs one dataset per short hold of the lock)
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import { runCell, timerResolutionMs } from './lib/passes.js';
import { loadPuzzles, loadRef, hostInfo, projectInfo, DEFAULT_DATASETS } from './run.mjs';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, '../..');
const require = createRequire(import.meta.url);
const SudokuEngine = require(path.join(ROOT, 'baseline/engine.js')); // our own code

const args = {};
for (let i = 2; i < process.argv.length; i++) {
  const k = process.argv[i].replace(/^--/, '');
  args[k] = process.argv[i + 1] && !process.argv[i + 1].startsWith('--') ? process.argv[++i] : true;
}
const list = (s) => String(s).split(',').map((x) => x.trim()).filter(Boolean);
const cfg = {
  datasets: args.datasets ? list(args.datasets) : DEFAULT_DATASETS,
  nList: list(args.n || '10000,1000,100').map(Number),
  limits: list(args.limits || '1,2').map(Number),
  warmup: Number(args.warmup ?? 10), passes: Number(args.passes ?? 20),
  minPassMs: Number(args['min-pass-ms'] ?? 50), minWarmupMs: Number(args['min-warmup-ms'] ?? 2000), maxWarmupMs: Number(args['max-warmup-ms'] ?? 15000),
  passBudgetMs: Number(args['pass-budget-ms'] ?? 30000), cellBudgetMs: Number(args['cell-budget-ms'] ?? 60000), probeMs: 250, pauseMs: 5,
};
const outFile = path.resolve(args.out || path.join(ROOT, 'bench/results/raw/node.json'));

const adapter = {
  id: 'engine-js', label: 'engine.js (ours, baseline JS)', version: 'baseline/engine.js', licence: 'project', kind: 'js', supportsCount: true,
  async init() {},
  solve(puzzle, limit) { return SudokuEngine.solve(puzzle, { limit }); },
};

const host = hostInfo();
if (host.cpusAllowedList !== '3') console.error(`WARNING: CPU affinity is "${host.cpusAllowedList}", expected "3" (run under: flock /tmp/sudoku-bench.lock taskset -c 3)`);
const now = () => performance.now();
const t0 = Date.now();
const results = [];
for (const name of cfg.datasets) {
  const all = loadPuzzles(name), ref = loadRef(name);
  const ladder = [...new Set(cfg.nList.map((x) => Math.min(x, all.length)))].sort((a, b) => b - a);
  for (const limit of cfg.limits) {
    for (const n of ladder) {
      const bytes = Buffer.from(all.slice(0, n).join(''), 'latin1');
      const refSolBytes = new Uint8Array(n * 81), refCount = new Uint8Array(n);
      for (let i = 0; i < n; i++) { refSolBytes.set(Buffer.from(ref[i].slice(0, 81), 'latin1'), i * 81); refCount[i] = Number(ref[i].slice(82)); }
      // one cell at a time in this process; the JIT state carries over between cells (unlike the browser,
      // where every cell gets a fresh Worker). Cells are ordered largest n first.
      const res = await runCell(adapter, { ...cfg, bytes: new Uint8Array(bytes), refSolBytes, refCount, n, limit, boundary: 'api', now, hb: null });
      const rec = { solver: adapter.id, group: 'own', label: adapter.label, kind: 'js', dataset: name, datasetTotal: all.length, mode: 'limit' + limit, ...res, timerResolutionUs: timerResolutionMs(now) * 1000 };
      results.push(rec);
      console.error(rec.status === 'ok'
        ? `engine-js | ${name} | limit${limit} | api | n=${n} | median ${rec.medianUsPerPuzzle.toFixed(3)} us best ${rec.bestUsPerPuzzle.toFixed(3)} us (W${rec.warmup}${rec.warmupConverged === false ? '!' : ''}+N${rec.passes}, reps ${rec.repsFinal}, spread ${(rec.timedSpread * 100).toFixed(1)}%)`
        : `engine-js | ${name} | limit${limit} | api | n=${n} | ${rec.status} ${JSON.stringify(rec.failure).slice(0, 300)}`);
    }
  }
}
let doc = {
  schema: 1, kind: 'sudoku-node-bench',
  runtime: { name: 'node', version: process.version, v8: process.versions.v8, execPath: process.execPath, execArgv: process.execArgv, nodeOptions: process.env.NODE_OPTIONS || null },
  host, project: projectInfo(),
  runs: [{ startedAt: new Date(t0).toISOString(), finishedAt: new Date().toISOString(), wallSeconds: (Date.now() - t0) / 1000, argv: process.argv.slice(2), config: cfg, loadavgAtEnd: os.loadavg(),
    note: 'single process, no Worker, no watchdog; JIT state carries over between cells' }],
  results: results.map((r) => ({ ...r, run: 0, date: new Date(t0).toISOString() })),
};
if (args.merge && fs.existsSync(outFile)) {
  // --merge: add this run to an existing file (cells with the same dataset|mode|n are replaced)
  const old = JSON.parse(fs.readFileSync(outFile, 'utf8'));
  if (old.runtime.version !== doc.runtime.version) throw new Error('--merge: existing file is from a different Node version');
  const runIndex = old.runs.length, key = (r) => [r.dataset, r.mode, r.n].join('|');
  const fresh = new Map(doc.results.map((r) => [key(r), { ...r, run: runIndex }]));
  doc = { ...old, project: doc.project, runs: [...old.runs, ...doc.runs], results: old.results.filter((r) => !fresh.has(key(r))).concat([...fresh.values()]) };
}
fs.mkdirSync(path.dirname(outFile), { recursive: true });
fs.writeFileSync(outFile, JSON.stringify(doc, null, 1));
console.error(`wrote ${outFile}: ${results.length} cells`);
