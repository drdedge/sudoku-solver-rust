#!/usr/bin/env node
// Writes bench/web/RESULTS_PRELIM.md from bench/results/raw/web_<browser>.json (+ node.json).
// Pure formatting: every number in the report is copied or computed from those files.
//   node bench/web/report.mjs [--out bench/web/RESULTS_PRELIM.md] [--raw bench/results/raw]
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, '../..');
const arg = (k, d) => { const i = process.argv.indexOf('--' + k); return i > 0 ? process.argv[i + 1] : d; };
const RAW = path.resolve(arg('raw', path.join(ROOT, 'bench/results/raw')));
const OUT = path.resolve(arg('out', path.join(HERE, 'RESULTS_PRELIM.md')));

const BROWSERS = ['chromium', 'firefox', 'webkitgtk'];
const docs = [];
for (const b of BROWSERS) {
  const f = path.join(RAW, `web_${b}.json`);
  if (fs.existsSync(f)) docs.push({ key: b, file: f, doc: JSON.parse(fs.readFileSync(f, 'utf8')) });
}
const nodeDoc = fs.existsSync(path.join(RAW, 'node.json')) ? JSON.parse(fs.readFileSync(path.join(RAW, 'node.json'), 'utf8')) : null;
if (!docs.length) { console.error('no web_*.json under ' + RAW); process.exit(1); }
// Our wasm package was rebuilt while the matrix ran. A row of ours counts only if it was measured with the newest
// build of its .wasm file that appears in the result file; rows of older builds stay in the per-dataset tables,
// marked, and are left out of every facts table (except the one that compares the builds).
const buildOf = (r) => (r.group === 'own' && r.adapterNotes && r.adapterNotes.wasmSha256) || null;
for (const { doc } of docs) {
  const newest = new Map();   // wasm file -> { sha, date }
  for (const r of doc.results) { const b = buildOf(r); if (!b) continue; const f = r.adapterNotes.wasm; if (!newest.has(f) || r.date > newest.get(f).date) newest.set(f, { sha: b, date: r.date }); }
  for (const r of doc.results) { const b = buildOf(r); r._stale = !!b && newest.get(r.adapterNotes.wasm).sha !== b; }
  doc._newestBuilds = newest;
}

// ------------------------------------------------------------------ formatting helpers
const us = (v) => (v == null || !isFinite(v) ? '' : v < 10 ? v.toFixed(2) : v < 100 ? v.toFixed(1) : v < 100000 ? String(Math.round(v)) : Math.round(v).toLocaleString('en-US'));
const int = (v) => (v == null || !isFinite(v) ? '' : Math.round(v).toLocaleString('en-US'));
const pct = (v) => (v == null ? '' : (v * 100).toFixed(v < 0.1 ? 1 : 0) + '%');
const x = (v) => (v == null || !isFinite(v) ? '' : v >= 100 ? Math.round(v) + 'x' : v >= 10 ? v.toFixed(1) + 'x' : v.toFixed(2) + 'x');
const esc = (s) => String(s ?? '').replace(/\|/g, '\\|').replace(/\n/g, ' ');
const med = (xs) => { const s = [...xs].sort((a, b) => a - b); const m = s.length >> 1; return s.length ? (s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2) : null; };
const DATASET_ORDER = ['puzzles0_kaggle', 'puzzles2_17_clue', 'puzzles3_magictour_top1465', 'puzzles5_forum_hardest_1905_11+', 'puzzles6_forum_hardest_1106'];
const dsRank = (d) => { const i = DATASET_ORDER.indexOf(d); return i < 0 ? 99 : i; };
const BOUNDARY_TEXT = { api: 'api (string in, object out)', native: 'package types (conversions untimed)', batch: 'batch (one call)' };
const isTdoku = (r) => r.group === 'tdoku';
// who made what: 'own' = this project; 'tdoku' = upstream tdoku C++ built by us with Emscripten; 'rival' = the 2026
// native solvers hydrosudoku / fastdoku, compiled by us to wasm32; 'competitor' = a package published on npm
const GROUP_TEXT = { own: 'ours', tdoku: 'tdoku wasm', rival: 'rival wasm (our build)', competitor: 'npm package' };
const groupText = (r) => GROUP_TEXT[r.group] || r.group || '';
const isNonOwn = (r) => r.group === 'tdoku' || r.group === 'rival' || r.group === 'competitor';
const returns = (r) => (r.status !== 'ok' ? '' : r.limit === 1 ? 'grid' : r.solutionReturned ? 'grid + count' : 'count only');

function failureText(r) {
  const f = r.failure || {};
  const ex = (f.examples && f.examples.find((e) => e.puzzle)) || (f.diagnose && f.diagnose.examples && f.diagnose.examples[0]) || null;
  if (r.status === 'DNF') {
    const s = f.stuck;
    const where = s && s.puzzle ? `in ${s.phase} on puzzle #${s.puzzleIndex} \`${s.puzzle}\`${s.samePuzzleOneSecondLater ? ' (still on the same puzzle one second later)' : ' (was still advancing: slow, not hung)'}` : s ? `in phase ${s.phase}` : '';
    return `DNF: no result within ${Math.round((f.budgetMs || 0) / 1000)} s (${f.during || ''}) ${where}${f.note ? '; ' + f.note : ''}`;
  }
  if (r.status === 'wrong') {
    const d = f.diagnose;
    const many = d ? `${d.wrong + d.threw} of ${d.checked} puzzles checked` : `${f.failures} of ${f.checked ?? r.n}`;
    if (!ex) return `WRONG: ${many}; ${esc(JSON.stringify(f.examples && f.examples[0]))}`;
    return `WRONG ANSWER (${many}), e.g. puzzle #${ex.index} \`${ex.puzzle}\` -> got solution \`${ex.gotSolution}\`, count ${ex.gotCount}; expected \`${ex.expectedSolution}\`, count ${ex.expectedCount}`;
  }
  if (r.status === 'error') {
    const d = f.diagnose;
    const many = d ? ` (${d.threw} threw, ${d.wrong} wrong of ${d.checked} checked)` : '';
    return `ERROR${many}: ${esc(f.message || '')}${f.puzzle ? ` on puzzle #${f.index} \`${f.puzzle}\`` : ''}`;
  }
  if (r.status === 'skipped_too_slow') return `not run at this n: a cold probe of ${f.probePuzzles} puzzles predicts ${(f.predictedPassMs / 1000).toFixed(1)} s per pass (budget ${(f.passBudgetMs / 1000).toFixed(0)} s)`;
  return r.status;
}

let md = '';
const w = (s = '') => { md += s + '\n'; };

// ------------------------------------------------------------------ header
w('# Browser benchmark: preliminary results');
w();
w('Generated by `node bench/web/report.mjs` from the raw files listed below. Nothing here is typed by hand:');
w('change the raw files (re-run `bench/web/run.mjs`) and regenerate.');
w();
w('**Status: preliminary.** One measurement per cell, on one shared, virtualised machine, the browser pinned to a single core');
w('and restarted for every short hold of the shared benchmark lock (see provenance).');
w('Read "How to read these tables" before quoting any number.');
w();
w('## Provenance');
w();
w('| | ' + docs.map((d) => d.doc.browser.label).join(' | ') + ' |');
w('|---|' + docs.map(() => '---|').join(''));
const prow = (name, fn) => w(`| ${name} | ` + docs.map((d) => esc(fn(d.doc, d))).join(' | ') + ' |');
prow('raw file', (d, e) => '`' + path.relative(ROOT, e.file) + '`');
prow('version', (d) => d.browser.version);
prow('binary', (d) => '`' + d.browser.binary + '`' + (d.browser.binarySha256 ? ' sha256 `' + d.browser.binarySha256.slice(0, 16) + '…`' : ''));
prow('user agent', (d) => d.browser.userAgent);
prow('driver', (d) => d.browser.driver || 'none (page POSTs results to the local server)');
prow('crossOriginIsolated', (d) => String(d.browser.crossOriginIsolated));
prow('hardwareConcurrency', (d) => String(d.browser.hardwareConcurrency));
prow('CPU pin (Cpus_allowed_list)', (d) => [...new Set(d.runs.map((r) => (r.hostAtStart || d.host).cpusAllowedList))].join(', '));
prow('CPU', (d) => `${d.host.lscpuModel}, ${d.host.lscpuCpus} CPUs${d.host.hypervisor ? ', ' + d.host.hypervisor : ''}`);
prow('browser sessions merged into the file (one per hold of the benchmark lock)', (d) => {
  const rs = d.runs, w = rs.map((r) => r.wallSeconds);
  return `${rs.length} sessions from ${rs[0].startedAt.replace('T', ' ').slice(0, 16)}Z to ${rs[rs.length - 1].finishedAt.replace('T', ' ').slice(0, 16)}Z; ${Math.round(w.reduce((a, b) => a + b, 0) / 60)} min in total, longest ${Math.round(Math.max(...w))} s, median ${Math.round(med(w))} s`;
});
prow('schedules used (requested warm-up + timed passes; pass / cell budget)', (d) => [...new Set(d.runs.map((r) => `W${r.config.warmup}+N${r.config.passes}, warm-up ${r.config.minWarmupMs / 1000}-${r.config.maxWarmupMs / 1000} s, budgets ${r.config.passBudgetMs / 1000}/${r.config.cellBudgetMs / 1000} s`))].join('; '));
prow('tdoku commit', (d) => d.project.tdokuCommit);
prow('Emscripten', (d) => d.project.emcc || d.project.emsdkVersion);
prow('our Rust wasm builds measured (sha256 of the .wasm the adapter loaded)', (d) => {
  const m = new Map();
  for (const r of d.results) if (r.adapterNotes && r.adapterNotes.wasmSha256 && r.group === 'own') m.set(`${r.adapterNotes.wasm} ${r.adapterNotes.wasmSha256.slice(0, 16)}… engine "${r.adapterNotes.engineUsed}"`, 1);
  return [...m.keys()].join('; ') || 'none';
});
prow('launch flags', (d) => '`' + (d.browser.launchArgs || []).filter((a) => !/^http:/.test(a)).join(' ').replace(/sudoku-bench-[a-z]+-\w+/g, '<tmp>') + '`');
w();
w('Full launch arguments, Firefox prefs, sha256 of every wasm file / harness file / reference file, kernel, load average');
w('and every single pass time are in the raw files. Toolchain: `bench/web/TOOLCHAIN.md`. Field: `bench/web/COMPETITORS.md`.');
w();
w('## Regenerating');
w();
w('```');
w('bench/scripts/setup_web.sh                                # toolchains, wasm builds, bundles (idempotent)');
w('node bench/web/run_matrix.mjs --browser chromium          # main + head to head + npm packages + reference rows, in short lock holds');
w('node bench/web/run_matrix.mjs --browser firefox');
w('node bench/web/run_matrix.mjs --browser webkitgtk --part main --main-solvers engine-js,rust-wasm-tdoku-port-simd,rust-wasm-tdoku-port-nosimd,tdoku-sse41,tdoku-sse41-firstsol,tdoku-avx2');
w('node bench/web/run_matrix.mjs --browser webkitgtk --part competitors');
w('node bench/web/run_matrix.mjs --node                      # engine.js in Node');
w('node bench/web/report.mjs                                 # this file');
w('```');
w();
w('`run_matrix.mjs` takes `/tmp/sudoku-bench.lock` itself (one hold of at most about 90 s per browser session, pinned to core 3)');
w('and skips every unit that is already in the result file; add `--redo` to measure again. Do not wrap it in `flock`.');
w();
w('## How to read these tables');
w();
w('* One table per browser, dataset, mode and **n** (number of puzzles = the first n of the dataset). Numbers from tables with');
w('  different n are different workloads and must not be compared. The first-n subsets differ a lot in difficulty.');
w('* **group** says whose code and whose build a row is:');
w('  * `ours`: `engine-js` (the project\'s JS baseline) and `rust-wasm-<engine>-<simd|nosimd>` (the project\'s wasm package');
w('    `engine/npm`, called through its public JS API with the engine named explicitly: `apex`, `tdoku_port`).');
w('  * `tdoku wasm`: upstream tdoku (C++, BSD-2-Clause) compiled by us with Emscripten, one build per SSE level.');
w('  * `rival wasm (our build)`: **2026 native rivals compiled to wasm32 by us** (`rival-hydrosudoku-wasm`, `rival-fastdoku-wasm`):');
w('    their Rust code (BSD-2-Clause) at a pinned commit, **our** wasm32 simd128 build (`bench/scripts/build_rivals_wasm.sh`), driven');
w('    through the same JS glue as our own package. Neither project publishes a wasm build or a JS API, so these rows are not');
w('    a published artefact of theirs. They return the solution at limit=2. According to the build notes in');
w('    `bench/web/adapters/_rivalwasm.js`, on wasm32 each runs its scalar band engine because their SIMD engines are AVX2/NEON only.');
w('  * `npm package`: a published package of `bench/web/COMPETITORS.md`, bundled unmodified.');
w('* Rows measured in several **rounds** (the directly compared wasm solvers) appear once per round in the per-dataset tables;');
w('  the other facts tables use the round with the lowest median unless they say otherwise.');
w('* **session** = number of the browser session (one hold of the benchmark lock, one browser start) the row was measured in.');
w('  Rows with the same session number saw the same browser process and the same minute of machine load. The directly compared');
w('  solvers (ours, the rivals, the best tdoku builds) were measured once more with one session per dataset and mode for that reason.');
w('* **limit=1** = return the first solution. **limit=2** = stop after a second solution (uniqueness check). The two are never');
w('  in one table. Solvers that cannot count are absent from limit=2 tables. "returns" says what the solver gave back in limit=2:');
w('  `grid + count`, or `count only` (less work at the boundary: no grid is produced).');
w('* **boundary**: `api` = one JS call per puzzle with an 81-char string in and a result object out, all of it timed.');
w('  `batch` = one call for all n puzzles on a preloaded byte buffer inside wasm memory (wasm only). `package types` = for');
w('  npm packages whose own input is not a string: the package is called with its own input type and the conversion from/to');
w('  strings is done outside the timed region (the most favourable honest number for that package).');
w('* **median / best**: a pass is `reps` loops over the n puzzles, timed as one block. "median" is the median pass, "best" the');
w('  fastest pass, both divided by reps x n. **spread** = (slowest - fastest) / median over the timed passes.');
w('* **warm-up**: `W` passes were run before timing started (adaptive: at least the requested count, at least the minimum');
w('  warm-up time, and until five consecutive passes agree within 4 %); `!` = the cap was hit before that happened.');
w('  "needed" = warm-up passes / seconds of solving after which pass times stayed within 10 % of the final median.');
w('* `reduced` = the cell did not fit its time budget with the full schedule and ran fewer passes (never fewer than 1 + 3).');
w('* A solver that returned a wrong answer, threw, or did not finish has **no time**, only its failure, in the failure list');
w('  below each table. "not run at this n" rows then show up in a smaller-n table, where they were validated on fewer puzzles only.');
w('* Time budget rule: a package that failed (wrong answer, exception, no result) or was too slow at every n on one dataset was');
w('  not run on the following datasets; each browser section ends with the list of what was not run and why.');
w('* Schedules are short (see provenance) because the machine is shared: the tables are good for factors, not for');
w('  differences of a few percent.');
w('* **The machine has slow phases.** Pass times sit on plateaus: the same cell runs for seconds at one level (pass to pass');
w('  within 1 %) and then, or in another session, at a level 1.3x to 1.6x slower. Both browsers show it for every wasm solver,');
w('  so it is the machine (shared, virtualised; the other three cores run builds and other jobs), not a JIT effect. A plain');
w('  busy loop on another core does not reproduce it (`bench/scripts/probe_core_interference.mjs`); the cause was not found.');
w('  Consequences: the median of a single cell can be 1.5x off; a difference below about 1.5x between two single cells means');
w('  nothing; the **best pass** and the **lowest round median** are the figures to compare, and close results stay undecided.');
w('* Everything ran on **one core shared by the whole browser** (project rule `taskset -c 3`). The browser\'s GC and JIT helper');
w('  threads compete with the solver, which makes allocation-heavy cells noisy (large spread, median well above best).');
w('  When median and best disagree about a ranking, the ranking is not established.');
w();

// ------------------------------------------------------------------ per browser
const facts = [];   // collected lines for the summary
const allFailures = [];
for (const { key, doc } of docs) {
  const B = doc.browser.label;
  const notRun = doc.results.filter((r) => r.solver && r.status === 'not_run');
  const res = doc.results.filter((r) => r.solver && r.status !== 'not_run');
  const cells = new Map(); // dataset|mode|n -> rows
  for (const r of res) {
    const k = `${r.dataset}|${r.mode}|${r.n}`;
    if (!cells.has(k)) cells.set(k, []);
    cells.get(k).push(r);
  }
  const keys = [...cells.keys()].sort((a, b) => {
    const [da, ma, na] = a.split('|'), [db, mb, nb] = b.split('|');
    return dsRank(da) - dsRank(db) || ma.localeCompare(mb) || Number(nb) - Number(na);
  });
  w(`## ${B}`);
  w();
  w(`${doc.browser.version}. ${doc.browser.note ? doc.browser.note : ''}`);
  w();
  const fastestLines = [];
  for (const k of keys) {
    const [dataset, mode, n] = k.split('|');
    const rows = cells.get(k);
    const ok = rows.filter((r) => r.status === 'ok').sort((a, b) => a.medianUsPerPuzzle - b.medianUsPerPuzzle);
    const bad = rows.filter((r) => r.status !== 'ok');
    const total = rows[0].datasetTotal;
    w(`### ${B} · \`${dataset}\` · ${mode === 'limit1' ? 'limit=1 (first solution)' : 'limit=2 (uniqueness)'} · n = ${n}${Number(n) < total ? ` (first ${n} of ${total})` : ' (whole dataset)'}`);
    w();
    if (ok.length) {
      w('| # | solver | group | kind | boundary | median µs/puzzle | best µs/puzzle | puzzles/s (median) | spread | warm-up W (needed) | timed passes x reps | returns | session |');
      w('|--:|---|---|---|---|--:|--:|--:|--:|---|---|---|--:|');
      ok.forEach((r, i) => {
        w(`| ${i + 1} | \`${r.solver}\`${r._stale ? ` (older build ${buildOf(r).slice(0, 8)})` : ''} | ${groupText(r)} | ${r.kind} | ${r.boundary === 'native' ? 'package types' : r.boundary} | ${us(r.medianUsPerPuzzle)} | ${us(r.bestUsPerPuzzle)} | ${int(r.puzzlesPerSecMedian)} | ${pct(r.timedSpread)} | ${r.warmup}${r.warmupConverged === false ? '!' : ''} (${r.warmupPassesNeeded} p, ${(r.warmupMsNeeded / 1000).toFixed(1)} s) | ${r.passes} x ${r.repsFinal}${r.reducedPasses ? ' reduced' : ''} | ${returns(r)} | ${r.run ?? ''}${r.round ? ` (round ${r.round})` : ''} |`);
      });
      w();
      const cur = ok.filter((r) => !r._stale);
      const byBest = [...cur].sort((a, b) => a.bestUsPerPuzzle - b.bestUsPerPuzzle)[0];
      const f = cur[0];
      fastestLines.push(`| \`${dataset}\` | ${mode} | ${n} | \`${f.solver}\` ${f.boundary} ${us(f.medianUsPerPuzzle)} | \`${byBest.solver}\` ${byBest.boundary} ${us(byBest.bestUsPerPuzzle)} | ${(() => { const a = cur.find((r) => r.boundary !== 'batch'); return a ? `\`${a.solver}\` ${us(a.medianUsPerPuzzle)}` : ''; })()} | ${ok.length} ok, ${bad.length} failed/skipped |`);
    } else {
      w('No solver produced a valid timing in this cell.');
      w();
    }
    if (bad.length) {
      w('Failures and skips (no time is reported for these):');
      w();
      for (const r of bad) {
        w(`* \`${r.solver}\` (${r.boundary === 'native' ? 'package types' : r.boundary}): ${failureText(r)}`);
        if (r.status !== 'skipped_too_slow') allFailures.push({ browser: B, r });
      }
      w();
    }
  }
  if (notRun.length) {
    // time budget rule of run_matrix.mjs (--prune-failed): see "How to read"
    w(`### ${B} · packages not run on later datasets`);
    w();
    w('A package that returned a wrong answer, threw, did not finish, or was too slow at every n on one dataset was not run on the');
    w('datasets after it (order: kaggle, 17_clue, magictour, hardest_1905_11+, hardest_1106). It has no time there.');
    w();
    w('| solver | reason (first failure) | not run on |');
    w('|---|---|---|');
    const by = new Map();
    for (const r of notRun) { if (!by.has(r.solver)) by.set(r.solver, { reason: r.failure && r.failure.reason, where: [] }); by.get(r.solver).where.push(`${r.dataset.replace(/^puzzles\d_/, '')} ${r.mode}`); }
    for (const [sv, v] of by) w(`| \`${sv}\` | ${v.reason} | ${v.where.join(', ')} |`);
    w();
  }
  facts.push({ key, B, doc, res, fastestLines, notRun });
}

// ------------------------------------------------------------------ Node
if (nodeDoc) {
  w('## Node.js (engine.js only)');
  w();
  w(`\`bench/results/raw/node.json\`: Node ${nodeDoc.runtime.version} (V8 ${nodeDoc.runtime.v8}), CPU pin ${nodeDoc.host.cpusAllowedList}, ${nodeDoc.runs[0].startedAt.slice(0, 16)}Z.`);
  w('Single process, no Worker; JIT state carries over between cells (in the browser every cell gets a fresh Worker).');
  w('Competitor packages are never loaded in Node.');
  w();
  w('| dataset | mode | n | median µs/puzzle | best µs/puzzle | puzzles/s (median) | spread | warm-up W (needed) | timed passes x reps |');
  w('|---|---|--:|--:|--:|--:|--:|---|---|');
  for (const r of [...nodeDoc.results].sort((a, b) => dsRank(a.dataset) - dsRank(b.dataset) || a.mode.localeCompare(b.mode) || b.n - a.n)) {
    if (r.status === 'ok') w(`| \`${r.dataset}\` | ${r.mode} | ${r.n} | ${us(r.medianUsPerPuzzle)} | ${us(r.bestUsPerPuzzle)} | ${int(r.puzzlesPerSecMedian)} | ${pct(r.timedSpread)} | ${r.warmup}${r.warmupConverged === false ? '!' : ''} (${r.warmupPassesNeeded} p, ${(r.warmupMsNeeded / 1000).toFixed(1)} s) | ${r.passes} x ${r.repsFinal}${r.reducedPasses ? ' reduced' : ''} |`);
    else w(`| \`${r.dataset}\` | ${r.mode} | ${r.n} | ${r.status} | | | | | |`);
  }
  w();
}

// ------------------------------------------------------------------ facts
let F = '';
const fw = (s = '') => { F += s + '\n'; };
fw('## Facts (computed from the tables; no interpretation)');
fw();
for (const { B, res, fastestLines } of facts) {
  const okAll = res.filter((r) => r.status === 'ok');
  const okRes = okAll.filter((r) => !r._stale);
  // a cell measured in several rounds: the facts tables below use the round with the lowest median
  const find = (solver, dataset, mode, boundary, n) => okRes.filter((r) => r.solver === solver && r.dataset === dataset && r.mode === mode && r.boundary === boundary && r.n === n).sort((a, b) => a.medianUsPerPuzzle - b.medianUsPerPuzzle)[0];
  const datasets = [...new Set(res.map((r) => r.dataset))].sort((a, b) => dsRank(a) - dsRank(b));
  const maxN = (dataset) => Math.max(...res.filter((r) => r.dataset === dataset).map((r) => r.n));
  fw(`### ${B}`);
  fw();
  fw('**Fastest row of each table** (by median; by best; fastest per-puzzle-call row, i.e. not `batch`):');
  fw();
  fw('| dataset | mode | n | fastest by median (µs) | fastest by best (µs) | fastest non-batch by median (µs) | rows |');
  fw('|---|---|--:|---|---|---|---|');
  fastestLines.forEach((l) => fw(l));
  fw();

  // head to head: ours vs tdoku wasm vs the rivals compiled to wasm vs the fastest npm package, per table (never across n)
  const tableKeys = [...new Set(res.map((r) => `${r.dataset}|${r.mode}|${r.n}`))].sort((a, b) => {
    const [da, ma, na] = a.split('|'), [db, mb, nb] = b.split('|');
    return dsRank(da) - dsRank(db) || ma.localeCompare(mb) || Number(nb) - Number(na);
  });
  const OURS = okRes.some((r) => r.solver === 'rust-wasm-apex-simd') ? 'rust-wasm-apex-simd' : 'rust-wasm-tdoku-port-simd';
  const OPP = [['tdoku-sse41', 'tdoku-sse41'], ['tdoku-ssse3', 'tdoku-ssse3'], ['tdoku-sse41-firstsol', 'tdoku-sse41-firstsol (grid + count)'], ['rival-hydrosudoku-wasm', 'rival hydrosudoku wasm'], ['rival-fastdoku-wasm', 'rival fastdoku wasm'], ['rust-wasm-tdoku-port-simd', 'ours: tdoku_port simd']].filter(([id]) => id !== OURS);
  const maxRounds = Math.max(1, ...okRes.map((r) => (r.round || 0) + 1));
  {
    const byBuild = new Map();
    for (const r of okAll) { const b = buildOf(r); if (!b || r.n < 300) continue; const k = `${r.adapterNotes.wasm}|${b}`; if (!byBuild.has(k)) byBuild.set(k, { file: r.adapterNotes.wasm, sha: b, stale: r._stale, rounds: new Set(), from: r.date, to: r.date, cells: 0 }); const e = byBuild.get(k); e.rounds.add(r.round || 0); e.cells++; if (r.date < e.from) e.from = r.date; if (r.date > e.to) e.to = r.date; }
    if (byBuild.size) {
      fw('**Builds of our wasm package in this file** (`engine/npm` was rebuilt while the matrix ran; only the newest build of each file is used in the facts below):');
      fw();
      fw('| .wasm file | sha256 | head-to-head rounds measured with it | sessions from / to (UTC) | cells | used below |');
      fw('|---|---|---|---|--:|---|');
      for (const e of [...byBuild.values()].sort((a, b) => a.from.localeCompare(b.from))) fw(`| \`${e.file}\` | \`${e.sha.slice(0, 16)}…\` | ${[...e.rounds].sort((a, b) => a - b).join(', ')} | ${e.from.slice(11, 16)} / ${e.to.slice(11, 16)} | ${e.cells} | ${e.stale ? 'no (older build; rows are marked in the per-dataset tables)' : '**yes**'} |`);
      fw();
      // old vs new build of the engine we compare with
      const oldRows = okAll.filter((r) => r._stale && r.solver === OURS);
      if (oldRows.length) {
        fw(`\`${OURS}\`, newest build against the older build (lowest round median, best pass in brackets, rounds in square brackets; different sessions, so differences below about 1.5x per cell mean little, see "How to read"):`);
        fw();
        fw('| dataset | mode | n | newest build api | newest build batch | older build api | older build batch |');
        fw('|---|---|--:|--:|--:|--:|--:|');
        const ag = (rs) => (rs.length ? `${us(Math.min(...rs.map((r) => r.medianUsPerPuzzle)))} (${us(Math.min(...rs.map((r) => r.bestUsPerPuzzle)))}) [${rs.length}]` : '');
        const ks = [...new Set(oldRows.map((r) => `${r.dataset}|${r.mode}|${r.n}`))].sort((a, b) => dsRank(a.split('|')[0]) - dsRank(b.split('|')[0]) || a.split('|')[1].localeCompare(b.split('|')[1]));
        for (const k of ks) {
          const [dataset, mode, ns] = k.split('|');
          const sel = (stale, b) => okAll.filter((r) => r.solver === OURS && r.dataset === dataset && r.mode === mode && r.n === Number(ns) && r.boundary === b && !!r._stale === stale);
          fw(`| \`${dataset}\` | ${mode} | ${ns} | ${ag(sel(false, 'api'))} | ${ag(sel(false, 'batch'))} | ${ag(sel(true, 'api'))} | ${ag(sel(true, 'batch'))} |`);
        }
        fw();
      }
    }
  }
  fw(`**Head to head, per table.** The directly compared wasm solvers were measured in up to ${maxRounds} rounds; every round is one browser session per`);
  fw('dataset and mode, with a different solver order. Each cell: `api / batch`; the number is the **lowest round median** in µs/puzzle,');
  fw('in brackets the best single pass of any round, in square brackets the number of rounds. (Slow phases of the machine only make a');
  fw('round slower, never faster, so the lowest round is the least disturbed one; every round is in the per-dataset tables.)');
  fw('How this summary came about, so that it can be weighed: the first measurement had one cell per solver in unrelated sessions;');
  fw('one same-session round then disagreed with it by up to 1.5x for the same solver; rounds were added, and the aggregate');
  fw('(lowest round median, best pass) was chosen **after** seeing that noise, because slow phases only inflate times. It is one');
  fw('of several defensible aggregates; every round median is in the per-dataset tables for anyone who prefers another.');
  fw('"best tdoku wasm" is taken from the builds measured in the same rounds as ours where there is one (same number of rounds on both sides).');
  fw('Only rows of the SAME table (same n) are side by side. `engine.js` and the npm packages were measured once, in other sessions.');
  fw('Only the rounds measured with the newest build of our package count, for ours and for the solvers measured in the same sessions.');
  fw();
  fw('| dataset | mode | n | engine.js (ours, JS) api | ours: apex simd | ours: tdoku_port simd | ours: tdoku_port scalar | best tdoku wasm (pristine) | tdoku firstsol (grid + count) | rival: hydrosudoku wasm | rival: fastdoku wasm | fastest npm package |');
  fw('|---|---|--:|--:|---|---|---|---|---|---|---|---|');
  const ratioLines = [];
  for (const k of tableKeys) {
    const [dataset, mode, ns] = k.split('|'); const n = Number(ns);
    const rows = okRes.filter((r) => r.dataset === dataset && r.mode === mode && r.n === n);
    // rounds that count: those in which the current build of ours was measured; a solver measured in several rounds
    // is taken from exactly those rounds (same sessions as ours), a solver measured once is taken as it is
    const oursRounds = new Set(rows.filter((r) => r.solver === OURS).map((r) => r.round || 0));
    const all = (solver, b) => {
      const rs = rows.filter((r) => r.solver === solver && r.boundary === b).sort((x, y) => (x.round || 0) - (y.round || 0));
      const inSet = rs.filter((r) => oursRounds.has(r.round || 0));
      return inSet.length ? inSet : rs;
    };
    const agg = (rs) => (rs.length ? { med: Math.min(...rs.map((r) => r.medianUsPerPuzzle)), best: Math.min(...rs.map((r) => r.bestUsPerPuzzle)), k: rs.length, rs } : null);
    const A = (solver, b) => agg(all(solver, b));
    const c = (a) => (a ? `${us(a.med)} (${us(a.best)})${a.k > 1 ? ` [${a.k}]` : ''}` : '-');
    const pair = (solver) => { const a = A(solver, 'api'), b = A(solver, 'batch'); return a || b ? `${c(a)} / ${c(b)}` : ''; };
    const countOnly = (a) => (a && a.rs[0].limit === 2 && !a.rs[0].solutionReturned ? ' count only' : '');
    const pristineIds = [...new Set(rows.filter((r) => isTdoku(r) && !r.solver.endsWith('-firstsol')).map((r) => r.solver))];
    const inOurRounds = (o) => o.a.rs.some((r) => oursRounds.has(r.round || 0) && rows.some((q) => q.solver === OURS && q.run === r.run));
    const candT = pristineIds.map((id) => ({ id, a: A(id, 'api') })).filter((o) => o.a).sort((x, y) => x.a.med - y.a.med);
    const bestT = candT.find(inOurRounds) || candT[0];
    const fsIds = [...new Set(rows.filter((r) => isTdoku(r) && r.solver.endsWith('-firstsol')).map((r) => r.solver))];
    const bestFs = fsIds.map((id) => ({ id, a: A(id, 'api') })).filter((o) => o.a).sort((x, y) => x.a.med - y.a.med)[0];
    const comp = rows.filter((r) => r.group === 'competitor').sort((x, y) => x.medianUsPerPuzzle - y.medianUsPerPuzzle)[0];
    const nComp = rows.filter((r) => r.group === 'competitor').length;
    const oursApi = A(OURS, 'api');
    const e = A('engine-js', 'api');
    fw(`| \`${dataset}\` | ${mode} | ${n} | ${e ? c(e) : ''} | ${pair('rust-wasm-apex-simd')} | ${pair('rust-wasm-tdoku-port-simd')} | ${pair('rust-wasm-tdoku-port-nosimd')} | ${bestT ? `\`${bestT.id}\` ${pair(bestT.id)}${countOnly(bestT.a)}` : ''} | ${bestFs ? `\`${bestFs.id}\` ${pair(bestFs.id)}` : ''} | ${pair('rival-hydrosudoku-wasm')} | ${pair('rival-fastdoku-wasm')} | ${comp ? `\`${comp.solver}\` ${us(comp.medianUsPerPuzzle)} (${us(comp.bestUsPerPuzzle)}) (${comp.boundary === 'native' ? 'package types' : comp.boundary}; fastest of ${nComp})${oursApi ? ` = ${x(comp.medianUsPerPuzzle / oursApi.med)} ours` : ''}` : 'none timed at this n'} |`);
    // per-round ratios: opponent / ours inside one session
    for (const b of ['api', 'batch']) {
      const mine = A(OURS, b);
      if (!mine) continue;
      const cells = [], notFaster = [];
      for (const [id] of OPP) {
        const o = A(id, b);
        if (!o) { cells.push(''); continue; }
        const per = mine.rs.map((m) => { const r = o.rs.find((q) => (q.round || 0) === (m.round || 0)); return r ? { v: r.medianUsPerPuzzle / m.medianUsPerPuzzle, same: r.run === m.run } : null; }).filter(Boolean);
        const rb = o.best / mine.best;
        cells.push(`${per.map((q) => q.v.toFixed(2) + (q.same ? '' : '*')).join(', ')} (best: ${rb.toFixed(2)})`);
        const vals = [...per.map((q) => q.v), rb];
        if (id !== 'rust-wasm-tdoku-port-simd' && !vals.every((v) => v > 1)) notFaster.push(`${id} (ours faster in ${per.filter((q) => q.v > 1).length} of ${per.length} rounds by median; best-pass ratio ${rb.toFixed(2)})`);
      }
      const any = cells.some(Boolean);
      if (!any) continue;
      ratioLines.push(`| \`${dataset}\` | ${mode} | ${n} | ${b} | ${mine.rs.map((r) => us(r.medianUsPerPuzzle)).join(', ')} (best ${us(mine.best)}) | ${cells.join(' | ')} | ${mine.k < 3 ? `only ${mine.k} round${mine.k > 1 ? 's' : ''} with the newest build: no reading (numbers only)` : notFaster.length ? 'not established or slower against: ' + notFaster.join('; ') : `ours faster than every row listed, in every round (${mine.k}) and by best pass`} |`);
    }
  }
  fw();
  if (ratioLines.length) {
    fw(`**\`${OURS}\` against each directly compared row, round by round.** ratio = their median / our median **inside the same round**`);
    fw('(same browser session; `*` = not the same session), so **above 1 means ours is faster**; one number per round, then in brackets');
    fw('the ratio of the best single passes over all rounds. A row is called faster only if every one of these numbers is above 1.');
    fw('A ratio within a few percent of 1 is inside the noise of this machine. At limit=2 the pristine tdoku builds only count');
    fw('(no grid is returned: less work at the boundary); `tdoku-sse41-firstsol` returns the grid, as ours and the rivals do.');
    fw();
    fw(`| dataset | mode | n | boundary | ours: median per round (best) µs | ${OPP.map(([, t]) => t).join(' | ')} | reading |`);
    fw(`|---|---|--:|---|---|${OPP.map(() => '---|').join('')}---|`);
    ratioLines.forEach((l) => fw(l));
    fw();
  }

  // tdoku wasm vs engine.js
  const tdokuIds = [...new Set(okRes.filter(isTdoku).map((r) => r.solver))];
  fw('**tdoku-wasm vs engine.js** (same table, `api` boundary for both, largest n; ratio = engine.js median / tdoku median):');
  fw();
  fw('| dataset | mode | n | engine.js median (best) µs | fastest pristine tdoku `api`: median (best) µs | ratio | fastest `-firstsol` tdoku `api` (grid + count): median (best) µs | ratio |');
  fw('|---|---|--:|--:|---|--:|---|--:|');
  for (const dataset of datasets) {
    for (const mode of ['limit1', 'limit2']) {
      const n = maxN(dataset);
      const e = find('engine-js', dataset, mode, 'api', n);
      const cand = (firstsol) => tdokuIds.filter((id) => id.endsWith('-firstsol') === firstsol).map((id) => find(id, dataset, mode, 'api', n)).filter(Boolean).sort((a, b) => a.medianUsPerPuzzle - b.medianUsPerPuzzle)[0];
      const p = cand(false), fs_ = cand(true);
      if (!e && !p) continue;
      const cell = (r) => (r ? `\`${r.solver}\` ${us(r.medianUsPerPuzzle)} (${us(r.bestUsPerPuzzle)})${r.limit === 2 && !r.solutionReturned ? ' count only' : ''}` : '');
      fw(`| \`${dataset}\` | ${mode} | ${n} | ${e ? `${us(e.medianUsPerPuzzle)} (${us(e.bestUsPerPuzzle)})` : ''} | ${cell(p)} | ${e && p ? x(e.medianUsPerPuzzle / p.medianUsPerPuzzle) : ''} | ${cell(fs_)} | ${e && fs_ ? x(e.medianUsPerPuzzle / fs_.medianUsPerPuzzle) : ''} |`);
    }
  }
  fw();

  // per-variant table: all tdoku variants per dataset (limit1 api/batch, limit2 api/batch)
  const variants = [...new Set(tdokuIds.map((id) => id.replace(/-firstsol$/, '')))];
  if (variants.length) {
    fw('**Every tdoku-wasm variant** (median µs/puzzle, best in brackets; largest n). `api-batch` = api median minus batch median = cost of the JS boundary per call:');
    fw();
    fw('| dataset | variant | limit=1 api | limit=1 batch | api-batch µs/call | limit=2 api (count only) | limit=2 batch (count only) | limit=2 api firstsol (grid + count) | limit=2 batch firstsol |');
    fw('|---|---|--:|--:|--:|--:|--:|--:|--:|');
    const overhead = [];
    for (const dataset of datasets) {
      const n = maxN(dataset);
      for (const v of variants) {
        const c = (id, mode, b) => { const r = find(id, dataset, mode, b, n); return r ? `${us(r.medianUsPerPuzzle)} (${us(r.bestUsPerPuzzle)})` : ''; };
        const a = find(v, dataset, 'limit1', 'api', n), b = find(v, dataset, 'limit1', 'batch', n);
        const oh = a && b ? a.medianUsPerPuzzle - b.medianUsPerPuzzle : null;
        const ohBest = a && b ? a.bestUsPerPuzzle - b.bestUsPerPuzzle : null;
        if (oh != null) overhead.push({ dataset, v, oh, ohBest });
        fw(`| \`${dataset}\` n=${n} | \`${v}\` | ${c(v, 'limit1', 'api')} | ${c(v, 'limit1', 'batch')} | ${oh == null ? '' : `${oh.toFixed(2)} (${ohBest.toFixed(2)})`} | ${c(v, 'limit2', 'api')} | ${c(v, 'limit2', 'batch')} | ${c(v + '-firstsol', 'limit2', 'api')} | ${c(v + '-firstsol', 'limit2', 'batch')} |`);
      }
    }
    fw();
    if (overhead.length) {
      const easy = overhead.filter((o) => o.dataset === 'puzzles0_kaggle');
      fw(`api-vs-batch overhead, limit=1: on \`puzzles0_kaggle\` (cheapest puzzles, so the boundary is the largest share) the difference of medians is ${easy.map((o) => `${o.v.replace('tdoku-', '')} ${o.oh.toFixed(2)}`).join(', ')} µs/call; difference of best passes: ${easy.map((o) => `${o.v.replace('tdoku-', '')} ${o.ohBest.toFixed(2)}`).join(', ')} µs/call. Over all datasets and variants the difference of best passes has median ${med(overhead.map((o) => o.ohBest)).toFixed(2)} µs/call (min ${Math.min(...overhead.map((o) => o.ohBest)).toFixed(2)}, max ${Math.max(...overhead.map((o) => o.ohBest)).toFixed(2)}); negative or large values on the hard datasets are noise, because there the boundary is far below the pass-to-pass spread.`);
      fw();
    }
  }

  // warm-up
  fw('**Warm-up** (passes / seconds of solving until pass times stayed within 10 % of the final median; "cold" = first pass / median):');
  fw();
  fw('| group | cells | warm-up passes needed: median / max | seconds needed: median / max | cold first pass / median: median / max | cells that hit the warm-up cap (`!`) |');
  fw('|---|--:|---|---|---|--:|');
  const groups = [['engine.js (api)', (r) => r.solver === 'engine-js'], ['our Rust wasm, api', (r) => r.group === 'own' && r.kind === 'wasm' && r.boundary === 'api'], ['our Rust wasm, batch', (r) => r.group === 'own' && r.kind === 'wasm' && r.boundary === 'batch'], ['tdoku wasm, api', (r) => isTdoku(r) && r.boundary === 'api'], ['tdoku wasm, batch', (r) => isTdoku(r) && r.boundary === 'batch'],
    ['rivals compiled to wasm, api', (r) => r.group === 'rival' && r.boundary === 'api'], ['rivals compiled to wasm, batch', (r) => r.group === 'rival' && r.boundary === 'batch'],
    ['npm competitors, JS', (r) => r.group === 'competitor' && r.kind === 'js'], ['npm competitors, wasm', (r) => r.group === 'competitor' && r.kind === 'wasm']];
  for (const [name, fn] of groups) {
    const g = okRes.filter(fn).filter((r) => !r.reducedPasses);
    if (!g.length) continue;
    const m = (xs) => `${Number(med(xs).toFixed(1))} / ${Number(Math.max(...xs).toFixed(1))}`;
    fw(`| ${name} | ${g.length} | ${m(g.map((r) => r.warmupPassesNeeded))} | ${m(g.map((r) => r.warmupMsNeeded / 1000))} | ${m(g.map((r) => r.firstPassOverMedian))} | ${g.filter((r) => r.warmupConverged === false).length} |`);
  }
  fw();
  fw('(cells that ran the reduced schedule are left out of this table; their warm-up was cut by the time budget.)');
  fw();
  const noisy = okRes.filter((r) => r.timedSpread > 0.2).length;
  fw(`Noise: ${noisy} of ${okRes.length} timed cells have a spread above 20 %; median of spreads ${pct(med(okRes.map((r) => r.timedSpread)))}; median of (median / best) ${med(okRes.map((r) => r.medianUsPerPuzzle / r.bestUsPerPuzzle)).toFixed(3)}.`);
  fw();
}

fw('### Wrong answers, exceptions and DNFs (every browser)');
fw();
if (!allFailures.length) fw('None.');
else {
  fw('| browser | solver | dataset | mode | n | what happened |');
  fw('|---|---|---|---|--:|---|');
  for (const { browser, r } of allFailures) fw(`| ${browser.replace(/ \(JavaScriptCore\).*/, '')} | \`${r.solver}\` | \`${r.dataset}\` | ${r.mode} | ${r.n} | ${failureText(r)} |`);
}
fw();

// facts go right after "How to read", before the per-browser tables
const marker = '\n## ' + docs[0].doc.browser.label + '\n';
const at = md.indexOf(marker);
md = md.slice(0, at + 1) + F + md.slice(at + 1);
fs.writeFileSync(OUT, md);
console.log(`wrote ${OUT}: ${md.split('\n').length} lines, browsers: ${docs.map((d) => d.key).join(', ')}${nodeDoc ? ', node' : ''}`);
