// Main thread of the benchmark page. It never solves anything: it creates one Worker per cell, acts as
// the watchdog (a synchronous solver loop can only be stopped by terminating its Worker), collects the
// results and POSTs them back to the local driver (run.mjs), which then kills the browser.
import { ADAPTERS } from './adapters/index.js';
import { PHASE } from './lib/passes.js';
import { unitKey, unitsFor, unitWorstMs } from './lib/units.js';

const qs = new URLSearchParams(location.search);
const token = qs.get('token') || '';
const log = (s) => { document.body.textContent += '\n' + s; };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const post = (path, body) => fetch(path + '?token=' + encodeURIComponent(token), { method: 'POST', body: typeof body === 'string' ? body : JSON.stringify(body) }).catch(() => {});
const progress = async (line) => { log(line); await post('/progress', line); };
const PHASE_NAME = Object.fromEntries(Object.entries(PHASE).map(([k, v]) => [v, k]));

async function loadDataset(name, nMax) {
  const r = await fetch(`/data/${encodeURIComponent(name)}?n=${nMax}`);
  if (!r.ok) throw new Error(`dataset ${name}: HTTP ${r.status}`);
  const bytes = new Uint8Array(await r.arrayBuffer());
  const total = Number(r.headers.get('x-total-puzzles'));
  const n = bytes.length / 81;
  const refText = await (await fetch(`/ref/${encodeURIComponent(name)}?n=${n}`)).text();
  const lines = refText.split('\n').filter((l) => l && l[0] !== '#');
  if (lines.length < n) throw new Error(`reference for ${name} has ${lines.length} lines, need ${n}`);
  const refSolBytes = new Uint8Array(n * 81), refCount = new Uint8Array(n);
  for (let i = 0; i < n; i++) {
    const l = lines[i];
    for (let j = 0; j < 81; j++) refSolBytes[i * 81 + j] = l.charCodeAt(j);
    refCount[i] = Number(l.slice(82));
  }
  return { name, total, n, bytes, refSolBytes, refCount };
}

// Runs one cell in a fresh Worker under the watchdog. Always resolves with a result record.
function runCellInWorker(cfg, entry, ds, n, limit, boundary) {
  return new Promise((resolve) => {
    const isolated = self.crossOriginIsolated === true && typeof SharedArrayBuffer !== 'undefined';
    const hbBuffer = isolated ? new SharedArrayBuffer(16) : null;
    const hb = hbBuffer ? new Int32Array(hbBuffer) : null;
    const worker = new Worker(new URL('./worker.js', import.meta.url), { type: 'module' });
    const base = { solver: entry.id, group: entry.group, dataset: ds.name, datasetTotal: ds.total, mode: 'limit' + limit, limit, boundary, n };
    let meta = null, initMs = null, timer = null, finished = false;
    const events = [];
    const finish = (rec) => {
      if (finished) return;
      finished = true;
      clearTimeout(timer);
      worker.terminate();
      resolve({ ...base, ...(meta || {}), ...rec });
    };
    const arm = (ms, what) => {
      clearTimeout(timer);
      timer = setTimeout(async () => {
        // budget exceeded: note where the solver is, look again a second later, then kill it
        const at = hb ? { phase: PHASE_NAME[hb[0]], passIndex: hb[1], puzzleIndex: hb[2] } : null;
        await sleep(1000);
        if (finished) return;
        let stuck = null;
        if (at) {
          const i = at.puzzleIndex;
          stuck = { ...at, samePuzzleOneSecondLater: hb[2] === i && hb[1] === at.passIndex,
            puzzle: i >= 0 && i < n ? new TextDecoder().decode(ds.bytes.subarray(i * 81, i * 81 + 81)) : null };
        }
        finish({ status: 'DNF', initMs, failure: { budgetMs: ms, during: what, stuck, passesCompleted: events.filter((e) => e.type === 'pass').map((e) => ({ ms: e.ms, reps: e.reps })) } });
      }, ms);
    };
    worker.onerror = (e) => finish({ status: 'error', failure: { message: 'worker error: ' + (e.message || 'failed to load') } });
    worker.onmessage = (ev) => {
      const m = ev.data;
      if (m.type === 'ready') { meta = m.meta; initMs = m.initMs; arm(cfg.passBudgetMs * 1.5 + 6000, 'probe / first pass'); }
      else if (m.type === 'pass' || m.type === 'probe') { events.push(m); arm(cfg.passBudgetMs + 5000, 'pass (incl. validation)'); }
      else if (m.type === 'done') finish(m.result);
      else if (m.type === 'fatal') finish({ status: 'error', failure: { message: m.message } });
    };
    arm(cfg.initBudgetMs, 'adapter import + init');
    const sub = (a, w) => a.slice(0, n * w);
    worker.postMessage({
      adapterUrl: new URL('./adapters/' + entry.module, import.meta.url).href,
      bytes: sub(ds.bytes, 81), refSolBytes: sub(ds.refSolBytes, 81), refCount: sub(ds.refCount, 1),
      n, limit, boundary, warmup: cfg.warmup, passes: cfg.passes, minPassMs: cfg.minPassMs,
      minWarmupMs: cfg.minWarmupMs, maxWarmupMs: cfg.maxWarmupMs,
      passBudgetMs: cfg.passBudgetMs, cellBudgetMs: cfg.cellBudgetMs, probeMs: cfg.probeMs, pauseMs: cfg.pauseMs, hbBuffer,
    });
  });
}

function fmt(rec) {
  const head = `${rec.solver} | ${rec.dataset} | ${rec.mode} | ${rec.boundary} | n=${rec.n}`;
  if (rec.status === 'ok') {
    return `${head} | median ${rec.medianUsPerPuzzle.toFixed(3)} us best ${rec.bestUsPerPuzzle.toFixed(3)} us (W${rec.warmup}${rec.warmupConverged === false ? '!' : ''}+N${rec.passes}${rec.reducedPasses ? ' reduced' : ''}, reps ${rec.repsFinal}, warm-up needed ${rec.warmupPassesNeeded}p/${(rec.warmupMsNeeded / 1000).toFixed(1)}s, spread ${(rec.timedSpread * 100).toFixed(1)}%)${rec.solutionReturned ? '' : ' [count only]'}`;
  }
  const f = rec.failure || {};
  const ex = (f.examples && f.examples[0]) || (f.diagnose && f.diagnose.examples && f.diagnose.examples[0]) || f.stuck || {};
  return `${head} | ${rec.status} ${f.message || f.note || ''} ${f.failures !== undefined ? 'failures=' + f.failures : ''} ${ex.puzzle ? 'puzzle#' + (ex.index ?? ex.puzzleIndex) + ' ' + ex.puzzle : ''}`;
}

async function main() {
  const cfg = await (await fetch('/config.json')).json();
  const env = {
    userAgent: navigator.userAgent, crossOriginIsolated: self.crossOriginIsolated === true,
    hardwareConcurrency: navigator.hardwareConcurrency, sharedArrayBuffer: typeof SharedArrayBuffer !== 'undefined',
    deviceMemory: navigator.deviceMemory ?? null, language: navigator.language,
    wasmSimd: WebAssembly.validate(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 123, 3, 2, 1, 0, 10, 10, 1, 8, 0, 65, 0, 253, 15, 253, 98, 11])),
    pageUrl: location.origin + location.pathname,
  };
  await progress(`page up: ${env.userAgent} crossOriginIsolated=${env.crossOriginIsolated} hc=${env.hardwareConcurrency}`);
  const results = [];
  const want = cfg.solvers;
  const unknown = want.filter((id) => !ADAPTERS.some((a) => a.id === id));
  // units in plan order: the explicit list from the driver, or every solver x limit
  const units = (cfg.units || unitsFor(ADAPTERS, want, cfg.limits)).filter((u) => ADAPTERS.some((a) => a.id === u.solver));
  const completedUnits = [];
  let truncated = false;
  const tPage = performance.now();
  // solvers that already failed on an earlier dataset (from earlier holds, via the driver, and from this one)
  const failed = { ...(cfg.failedSolvers || {}) };
  let unitsStarted = 0, maxUnitMs = 0;
  outer:
  for (const dsName of cfg.datasets) {
    const mine = units.filter((u) => !u.dataset || u.dataset === dsName);
    if (!mine.length) continue;
    let ds = null, ladder = null;
    for (const unit of mine) {
      const entry = ADAPTERS.find((a) => a.id === unit.solver), limit = unit.limit;
      if (limit > 1 && !entry.supportsCount) continue; // first-solution-only packages never appear in limit=2
      if (entry.limits && !entry.limits.includes(limit)) continue;
      // Lock etiquette: a hold of the machine-wide benchmark lock must stay short. A new unit is started only
      // while the hold budget still has room for one as long as the longest unit seen in this hold (x1.5),
      // and never when even its worst case would overshoot the budget by more than 25 s. What is left undone
      // is reported to the driver and picked up in the next hold.
      if (cfg.holdBudgetMs && unitsStarted > 0) {
        const el = performance.now() - tPage;
        if (el + Math.max(1.5 * maxUnitMs, 4000) > cfg.holdBudgetMs || el + unitWorstMs(cfg, entry) > cfg.holdBudgetMs + 25000) { truncated = true; break outer; }
      }
      // Time budget rule for slow or broken solvers (only with --prune-failed): a solver that returned a wrong
      // answer, threw, did not finish, or was too slow at every n on an earlier dataset of the plan is not run
      // on the later ones; that is recorded as status 'not_run' with the reason, never silently.
      if (cfg.pruneFailed && failed[entry.id]) {
        results.push({ solver: entry.id, group: entry.group, dataset: dsName, mode: 'limit' + limit, limit, boundary: '-', n: Math.min(Math.max(...cfg.nList), 1e9), status: 'not_run', failure: { reason: failed[entry.id] } });
        completedUnits.push(unitKey(cfg, entry.id, dsName, limit));
        continue;
      }
      if (!ds) {
        try { ds = await loadDataset(dsName, Math.max(...cfg.nList)); } catch (e) { await progress(`dataset ${dsName}: ${e.message}`); results.push({ dataset: dsName, status: 'error', failure: { message: String(e.message) } }); continue outer; }
        // descending n ladder, capped by the dataset size
        ladder = [...new Set(cfg.nList.map((x) => Math.min(x, ds.n)))].sort((a, b) => b - a);
        await progress(`dataset ${dsName}: ${ds.n} of ${ds.total} puzzles loaded; n ladder ${ladder.join(',')}`);
      }
      const tUnit = performance.now();
      unitsStarted++;
      // 'best' = the most favourable boundary the adapter offers: native types if it has them, else api
      let bounds = cfg.boundaries.filter((b) => entry.boundaries.includes(b));
      if (cfg.boundaries.includes('best')) bounds = [...new Set([entry.boundaries.includes('native') ? 'native' : 'api', ...bounds])];
      let anyOk = false, bad = null;
      for (const boundary of bounds) {
        const allN = cfg.allNSolvers.includes(entry.id);
        for (let li = 0; li < ladder.length; li++) {
          const n = ladder[li];
          await sleep(cfg.settleMs);
          const rec = await runCellInWorker(cfg, entry, ds, n, limit, boundary);
          results.push(rec);
          await progress(fmt(rec));
          if (rec.status === 'ok') { anyOk = true; if (allN) continue; break; }
          if (rec.status === 'skipped_too_slow') continue;            // try the next smaller n
          if (rec.status === 'DNF') {
            bad = bad || `DNF on ${dsName} (limit=${limit}, n=${n})`;
            // if it hung on a puzzle that every smaller n also contains, smaller n cannot finish either
            const i = rec.failure?.stuck?.samePuzzleOneSecondLater ? rec.failure.stuck.puzzleIndex : -1;
            const next = ladder[li + 1];
            if (next !== undefined && i >= 0 && i < next) { rec.failure.note = `not retried at n=${next}: the puzzle it hung on (#${i}) is part of every smaller n`; break; }
            continue;
          }
          bad = bad || `${rec.status === 'wrong' ? 'wrong answer' : rec.status} on ${dsName} (limit=${limit}, n=${n})`;
          break; // wrong answer or exception: the failure is the result for this dataset
        }
      }
      if (!failed[entry.id]) {
        if (bad && !anyOk) failed[entry.id] = bad;
        else if (!anyOk && limit === 1) failed[entry.id] = `too slow at every n on ${dsName} (limit=1, n=${ladder.join('/')})`;
      }
      maxUnitMs = Math.max(maxUnitMs, performance.now() - tUnit);
      completedUnits.push(unitKey(cfg, entry.id, dsName, limit));
    }
  }
  await progress(`${truncated ? 'hold budget reached' : 'all requested units done'}: ${completedUnits.length} units in ${((performance.now() - tPage) / 1000).toFixed(0)} s, posting results`);
  await post('/result', { env, config: cfg, unknownSolvers: unknown, results, completedUnits, truncated, pageSeconds: (performance.now() - tPage) / 1000 });
  log('posted.');
}

main().catch(async (e) => { await post('/result', { fatal: String(e && e.stack || e) }); });
