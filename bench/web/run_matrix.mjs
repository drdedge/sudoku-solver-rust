#!/usr/bin/env node
// Runs the whole browser benchmark matrix as MANY SHORT HOLDS of the machine-wide benchmark lock.
//
//   node bench/web/run_matrix.mjs --browser chromium            # main + competitors + refs
//   node bench/web/run_matrix.mjs --browser firefox --part main
//   node bench/web/run_matrix.mjs --browser webkitgtk --tdoku sse41,avx2
//   node bench/web/run_matrix.mjs --node                        # engine.js in Node -> bench/results/raw/node.json
//   node bench/web/report.mjs                                   # tables -> bench/web/RESULTS_PRELIM.md
//
// Lock etiquette (project rule): every timing job is `flock /tmp/sudoku-bench.lock taskset -c 3 <cmd>`,
// the lock is shared by many jobs, and no hold may last much longer than a minute. This script therefore
// never takes the lock itself. It starts one driver (run.mjs = one browser session) per hold as
// `flock <lock> taskset -c 3 node run.mjs ... --hold-budget-s 80`; inside a hold the page runs as many
// units (solver x dataset x mode) as fit, across datasets, and reports which ones it finished; the result
// file records them (unitsDone) and the next hold continues with the rest. The script can be stopped and
// restarted at any time: finished units are never run again (--redo forces it). Every hold is logged to
// bench/results/raw/web_<browser>.holds.log with the time it waited for the lock and the time it held it.
//
// Parts (each is one plan over all datasets)
//   main        engine-js, the project's Rust wasm (engine/npm, engine "tdoku_port", simd + scalar), every
//               tdoku wasm variant (and tdoku-sse41-firstsol in limit=2); api + batch; n = 2000.
//   competitors every npm package of COMPETITORS.md at its most favourable boundary, at n = 2000 or, if a
//               pass would not fit the budget, n = 200. Time budget rule (--prune-failed): once a package
//               returned a wrong answer, threw, did not finish or was too slow at every n on one dataset
//               it is not run on the later datasets; that is recorded as 'not_run' with the reason.
//   h2h         the directly compared solvers (our apex and tdoku_port builds, the rivals compiled to wasm,
//               the best tdoku wasm builds) once more, one browser session per (dataset, mode), so that
//               every head-to-head row comes from a single session. Replaces the rows 'main' measured.
//   refs        engine-js, tdoku-sse41(-firstsol) and the Rust simd build at n = 200 on the datasets where
//               some package was timed at n = 200, so that those tables have reference rows (api only).
// n = 2000 means the first 2000 puzzles of the dataset (or all of it: magictour 1465, hardest_1106 375).
// It is deliberately smaller than run.mjs's default of 10000 so that the whole matrix fits into a few
// dozen short holds. Every table states its n; numbers are never compared across different n.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { ADAPTERS } from './adapters/index.js';
import { unitKey, unitsFor } from './lib/units.js';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, '../..');
const argv = process.argv.slice(2);
const opt = (k, d) => { const i = argv.indexOf('--' + k); return i < 0 ? d : (argv[i + 1] && !argv[i + 1].startsWith('--') ? argv[i + 1] : true); };
const list = (s) => String(s).split(',').map((x) => x.trim()).filter(Boolean);

const LOCK = opt('lock', '/tmp/sudoku-bench.lock');
const CORE = String(opt('core', '3'));
const HOLD_S = Number(opt('hold-budget-s', 80));
const TIMED = ['flock', LOCK, 'taskset', '-c', CORE];
const DATASETS = list(opt('datasets', 'puzzles0_kaggle,puzzles2_17_clue,puzzles3_magictour_top1465,puzzles5_forum_hardest_1905_11+,puzzles6_forum_hardest_1106'));
const N_MAIN = Number(opt('n', 2000));
const N_SMALL = Number(opt('n-small', 200));
const ROUNDS = Number(opt('rounds', 3));   // head-to-head rounds (part h2h)
const TDOKU = list(opt('tdoku', 'sse2,ssse3,sse41,sse42,avx2'));
const OWN_WASM = ['rust-wasm-apex-simd', 'rust-wasm-tdoku-port-simd', 'rust-wasm-tdoku-port-nosimd'];
// hydrosudoku / fastdoku compiled by us to wasm32 (adapters/_rivalwasm.js); present only after bench/scripts/build_rivals_wasm.sh
const RIVAL_WASM = fs.existsSync(path.join(HERE, 'wasm/rivals.wasm')) ? ['rival-hydrosudoku-wasm', 'rival-fastdoku-wasm'] : [];
const MAIN_SOLVERS = opt('main-solvers') ? list(opt('main-solvers')) : ['engine-js', ...OWN_WASM, ...TDOKU.map((v) => `tdoku-${v}`), 'tdoku-sse41-firstsol', ...RIVAL_WASM];
const COMPETITORS = opt('competitors') ? list(opt('competitors')) : ADAPTERS.filter((a) => a.group === 'competitor').map((a) => a.id);
const REF_SOLVERS = ['engine-js', 'tdoku-sse41', 'tdoku-sse41-firstsol', 'rust-wasm-apex-simd'];
// head to head: the solvers that are compared directly. Each (dataset, mode) group is measured in ONE
// browser session (one hold), so that rows which are within a few percent of each other saw the same
// browser process, the same minute and the same machine load. Order = priority if a hold runs out.
const H2H_SOLVERS = opt('h2h-solvers') ? list(opt('h2h-solvers'))
  : ['rust-wasm-apex-simd', 'rust-wasm-tdoku-port-simd', ...RIVAL_WASM, 'tdoku-sse41', 'tdoku-ssse3', 'tdoku-sse41-firstsol', 'rust-wasm-tdoku-port-nosimd'];
const MAIN_SCHEDULE = { warmup: 3, passes: 10, 'min-warmup-ms': 1200, 'max-warmup-ms': 3000, 'pass-budget-ms': 5000, 'cell-budget-ms': 10000 };
const COMP_SCHEDULE = { warmup: 3, passes: 10, 'min-warmup-ms': 1000, 'max-warmup-ms': 2500, 'pass-budget-ms': 3000, 'cell-budget-ms': 8000 };
const stamp = () => new Date().toISOString().replace('T', ' ').slice(0, 19) + 'Z';

function syncOwnWasm() {
  // the project's own wasm package, copied unmodified to where the driver can serve it (adapters hash what they load)
  const dst = path.join(HERE, 'wasm/own');
  fs.mkdirSync(dst, { recursive: true });
  for (const f of ['index.mjs', 'sudoku_engine.simd.wasm', 'sudoku_engine.nosimd.wasm']) {
    const src = fs.readFileSync(path.join(ROOT, 'engine/npm', f));
    const to = path.join(dst, f);
    // identical copy: leave the file alone (another matrix run may be serving it right now)
    if (!(fs.existsSync(to) && fs.readFileSync(to).equals(src))) fs.writeFileSync(to, src);
  }
}

if (opt('node')) {
  // engine.js in Node: all datasets in one short hold (10 cells of a few seconds each)
  const t0 = Date.now();
  const r = spawnSync(TIMED[0], [...TIMED.slice(1), 'node', path.join(HERE, 'run_node.mjs'), '--datasets', DATASETS.join(','), '--n', String(N_MAIN),
    '--warmup', '3', '--passes', '10', '--min-warmup-ms', '1200', '--max-warmup-ms', '3000', '--pass-budget-ms', '5000', '--cell-budget-ms', '10000'], { stdio: 'inherit', cwd: ROOT });
  console.error(`${stamp()} node: exit ${r.status}, ${((Date.now() - t0) / 1000).toFixed(0)} s including the wait for the lock`);
  process.exit(r.status || 0);
}

const browser = opt('browser');
if (!browser || browser === true) { console.error('usage: run_matrix.mjs --browser chromium|firefox|webkitgtk [--part main|h2h|competitors|refs|all] [--datasets a,b] [--tdoku sse41,avx2] [--main-solvers a,b] [--competitors a,b] [--n 2000] [--n-small 200] [--hold-budget-s 80] [--rounds 3] [--no-sync] [--redo] | --node'); process.exit(2); }
const part = opt('part', 'all');
const outFile = path.resolve(opt('out', path.join(ROOT, 'bench/results/raw', `web_${browser}.json`)));
const holdsLog = outFile.replace(/\.json$/, '') + '.holds.log';
const readDoc = () => { try { return JSON.parse(fs.readFileSync(outFile, 'utf8')); } catch { return null; } };
const redo = !!opt('redo');
let redoCleared = new Set();

// one plan = one set of driver options; its units (dataset x solver x mode) are worked off hold by hold
function runPlan(name, datasets, solvers, sched, nList, boundaries, extra = [], limits = [1, 2], force = redo, round = 0) {
  const cfg = { nList, boundaries, allNSolvers: [], round };
  if (round) extra = [...extra, '--round', String(round)];
  const all = datasets.flatMap((d) => unitsFor(ADAPTERS, solvers, limits).map((u) => ({ dataset: d, ...u })));
  const key = (u) => unitKey(cfg, u.solver, u.dataset, u.limit);
  let stalls = 0;
  const givenUp = new Set();
  if (force) {
    const doc = readDoc();
    if (doc && doc.unitsDone) {
      for (const u of all) if (force === 'always' || !redoCleared.has(key(u))) { delete doc.unitsDone[key(u)]; redoCleared.add(key(u)); }
      fs.writeFileSync(outFile, JSON.stringify(doc, null, 1));
    }
  }
  for (;;) {
    const done = (readDoc() || {}).unitsDone || {};
    const pending = all.filter((u) => !(key(u) in done) && !givenUp.has(key(u)));
    if (!pending.length) return;
    const unitsFile = path.join(os.tmpdir(), `sudoku-bench-units-${process.pid}.json`);
    fs.writeFileSync(unitsFile, JSON.stringify(pending));
    const args = ['node', path.join(HERE, 'run.mjs'), '--browser', browser, '--datasets', datasets.join(','), '--n', nList.join(','), '--boundaries', boundaries.join(','),
      '--all-n-solvers', 'none', '--units-file', unitsFile, '--hold-budget-s', String(HOLD_S), '--timeout-s', String(HOLD_S + 40), '--out', outFile, '--merge',
      ...Object.entries(sched).flatMap(([k, v]) => ['--' + k, String(v)]), ...extra];
    const t0 = Date.now();
    const r = spawnSync(TIMED[0], [...TIMED.slice(1), ...args], { stdio: 'inherit', cwd: ROOT });
    const total = (Date.now() - t0) / 1000;
    const doc = readDoc();
    const last = doc && doc.runs.length ? doc.runs[doc.runs.length - 1] : null;
    const fresh = last && Date.parse(last.finishedAt) >= t0 - 1000;
    const hold = fresh ? last.wallSeconds : null;
    const nowDone = (doc || {}).unitsDone || {};
    const progressed = pending.filter((u) => key(u) in nowDone).length;
    const line = `${stamp()} ${browser} ${name}: exit ${r.status}; ${progressed} of ${pending.length} pending units done; waited ${hold == null ? '?' : (total - hold).toFixed(0)} s for the lock, held it ${hold == null ? '?' : hold.toFixed(0)} s`;
    console.error(line);
    fs.appendFileSync(holdsLog, line + '\n');
    if (progressed === 0) {
      // nothing finished (driver timeout or browser crash): try once more, then give the first unit up
      if (++stalls >= 2) {
        const u = pending[0];
        givenUp.add(key(u));
        const l2 = `${stamp()} ${browser} ${name}: GIVING UP on ${u.solver} ${u.dataset} limit${u.limit} after two holds without a result (no record written)`;
        console.error(l2); fs.appendFileSync(holdsLog, l2 + '\n');
        stalls = 0;
      }
    } else stalls = 0;
  }
}

// --no-sync: keep the copy of engine/npm that is already in bench/web/wasm/own (so that a rebuild of engine/npm
// in the middle of a series of rounds does not change the build under test)
if (!opt('no-sync')) syncOwnWasm();
fs.mkdirSync(path.dirname(outFile), { recursive: true });
fs.appendFileSync(holdsLog, `${stamp()} ${browser} start: part ${part}, hold budget ${HOLD_S} s, n ${N_MAIN}/${N_SMALL}, argv ${argv.join(' ')}\n`);
if (part === 'all' || part === 'main') runPlan('main', DATASETS, MAIN_SOLVERS, MAIN_SCHEDULE, [N_MAIN], ['api', 'batch']);
if (part === 'all' || part === 'h2h') {
  // The machine has slow phases of many seconds (other jobs on the other cores), so one session is not enough to
  // rank solvers that are close: the whole head to head is measured in ROUNDS rounds, every round in its own
  // sessions and with a different solver order, and all rounds are kept (the report shows each and the per-round ratios).
  for (let round = 0; round < ROUNDS; round++) {
    const cfg = { nList: [N_MAIN], boundaries: ['api', 'batch'], allNSolvers: [], round };
    const k = H2H_SOLVERS.length, shift = Math.floor((round >> 1) * k / 2) % k;
    let order = [...H2H_SOLVERS.slice(shift), ...H2H_SOLVERS.slice(0, shift)];
    if (round % 2) order = order.reverse();
    for (const d of DATASETS) for (const l of [1, 2]) {
      // a group is kept only if all of its units come from one and the same session; otherwise all of it is measured again
      const done = (readDoc() || {}).unitsDone || {};
      const runs = new Set(unitsFor(ADAPTERS, order, [l]).map((u) => done[unitKey(cfg, u.solver, d, l)]));
      const oneSession = runs.size === 1 && !runs.has(undefined);
      if (oneSession && !redo) continue;
      runPlan(`h2h round ${round} ${d} limit${l}`, [d], order, MAIN_SCHEDULE, [N_MAIN], ['api', 'batch'], [], [l], 'always', round);
    }
  }
}
if (part === 'all' || part === 'competitors') runPlan('competitors', DATASETS, COMPETITORS, COMP_SCHEDULE, [N_MAIN, N_SMALL], ['best'], ['--prune-failed']);
if (part === 'all' || part === 'refs') {
  // reference rows at the small n, on the datasets where a package was actually timed there
  const doc = readDoc();
  const ds = doc ? DATASETS.filter((d) => doc.results.some((r) => r.dataset === d && r.group === 'competitor' && r.status === 'ok' && r.n === N_SMALL)) : [];
  if (ds.length) runPlan(`refs(n=${N_SMALL})`, ds, REF_SOLVERS, MAIN_SCHEDULE, [N_SMALL], ['api']);
}
console.error(`${stamp()} ${browser}: matrix complete -> ${outFile}; holds: ${holdsLog}; tables: node bench/web/report.mjs`);
