#!/usr/bin/env node
// Does load on another core slow down the timing core? (shared physical core / SMT sibling, shared cache, ...)
// Run it like any timing job:   flock /tmp/sudoku-bench.lock taskset -c 3 node bench/scripts/probe_core_interference.mjs
// It measures the speed of a fixed integer loop on the core it is pinned to, in windows of 0.4 s, alternately
// with and without a busy loop pinned to one other core (each other core in turn, 3 on/off cycles each).
// Output: the mean loop rate with the other core idle and busy, and the slowdown. About 12 s in total.
// Other jobs that happen to run on the other cores during the probe add noise to the "idle" windows; the
// on/off alternation is there so that a consistent step stands out anyway.
import { spawn, execFileSync } from 'node:child_process';
import os from 'node:os';

const allowed = execFileSync('grep', ['Cpus_allowed_list', '/proc/self/status']).toString().split(':')[1].trim();
const me = Number(allowed);
if (!Number.isInteger(me)) { console.error(`pin this probe to ONE core (taskset -c 3 ...); it is allowed on "${allowed}"`); process.exit(1); }
const others = os.cpus().map((_, i) => i).filter((i) => i !== me);

function work(ms) {            // fixed integer work, returns million iterations per second
  const t0 = performance.now(); let n = 0, x = 1;
  while (performance.now() - t0 < ms) { for (let i = 0; i < 200000; i++) x = (Math.imul(x, 1664525) + 1013904223) | 0; n += 200000; }
  return n / (performance.now() - t0) / 1000;
}
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
work(500);                     // warm up the JIT
const out = { core: me, loadavg: os.loadavg().map((v) => +v.toFixed(2)), windowsMs: 400, results: [] };
for (const c of others) {
  const idle = [], busy = [];
  for (let k = 0; k < 3; k++) {
    idle.push(work(400));
    const child = spawn('taskset', ['-c', String(c), process.execPath, '-e', 'for(;;){}'], { stdio: 'ignore' });
    await sleep(150);          // let it start
    busy.push(work(400));
    child.kill('SIGKILL');
    await sleep(100);
  }
  const mean = (a) => a.reduce((s, v) => s + v, 0) / a.length;
  out.results.push({ otherCore: c, idleMitPerS: idle.map((v) => Math.round(v)), busyMitPerS: busy.map((v) => Math.round(v)), slowdown: +(mean(idle) / mean(busy)).toFixed(2) });
}
console.log(JSON.stringify(out, null, 1));
