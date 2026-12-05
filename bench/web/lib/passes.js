// Pass logic shared by the browser worker (worker.js) and the Node runner (run_node.mjs).
// One "cell" = (solver, dataset, mode/limit, boundary, n). A cell is: init -> probe -> W warm-up passes
// -> N timed passes. A pass is `reps` consecutive loops over the first n puzzles of the dataset, timed as
// one block with performance.now() (never single puzzles). Validation happens after each pass, outside
// the timed region.
//
// Boundaries
//   api    : adapter.solve(puzzle81: string, limit) -> {solution, count}, one call per puzzle.
//            The 81-char JS string in and the result object out are inside the timed region.
//   native : optional, for packages whose own input/output types are not strings:
//            adapter.native.solve(prepared, limit) with adapter.native.prepare(puzzle81) done before and
//            adapter.native.finish(raw, puzzle81) -> {solution, count} done after the timed region.
//            This is the most favourable honest number for such a package.
//   batch  : adapter.solveBatch(bytes, n, limit, out) -> sum of counts, one call per loop.

export const PHASE = { init: 0, probe: 1, pass: 2, validate: 3, diagnose: 4, done: 5 };

const ascii = new TextDecoder('utf-8');
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

export function median(xs) {
  const s = [...xs].sort((a, b) => a - b);
  const m = s.length >> 1;
  return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2;
}

// Smallest observable non-zero step of the clock, in ms.
export function timerResolutionMs(now) {
  let min = Infinity;
  for (let k = 0; k < 50; k++) {
    const a = now();
    let b = now();
    while (b === a) b = now();
    if (b - a < min) min = b - a;
  }
  return min;
}

function short(v) {
  let s;
  try { s = typeof v === 'string' ? v : JSON.stringify(v); } catch { s = String(v); }
  if (s === undefined) s = String(v);
  return s.length > 200 ? s.slice(0, 200) + '…' : s;
}

// Checks results[0..k) against the reference. Returns {failures, examples, solutionsReturned}.
function validateResults(job, puzzles, refSol, results, k) {
  const { refCount, limit } = job;
  let failures = 0, solutionsReturned = 0;
  const examples = [];
  for (let i = 0; i < k; i++) {
    const r = results[i];
    const wantCount = Math.min(refCount[i], limit);
    let ok = r != null && typeof r === 'object' && r.count === wantCount;
    if (ok) {
      const sol = r.solution;
      if (sol != null) {
        solutionsReturned++;
        // a returned solution must be THE reference solution whenever the puzzle has exactly one
        if (refCount[i] === 1 && sol !== refSol[i]) ok = false;
        if (refCount[i] === 0) ok = false;
      } else if (limit === 1 && wantCount === 1) {
        ok = false; // first-solution mode must return the solution
      }
    }
    if (!ok) {
      failures++;
      if (examples.length < 5) {
        examples.push({
          index: i, puzzle: puzzles[i], expectedSolution: refSol[i], expectedCount: wantCount,
          gotSolution: r == null ? String(r) : short(r.solution), gotCount: r == null ? null : short(r.count),
        });
      }
    }
  }
  return { failures, examples, solutionsReturned };
}

function validateBatch(job, puzzles, refSol, sum, out) {
  const { refCount, limit, n, refSolBytes } = job;
  let want = 0;
  for (let i = 0; i < n; i++) want += Math.min(refCount[i], limit);
  const examples = [];
  let failures = 0, solutionsReturned = 0;
  if (sum !== want) {
    failures++;
    examples.push({ index: -1, puzzle: null, expectedCount: want, gotCount: short(sum), note: 'sum of counts over the batch' });
  }
  // a solver that writes solutions has written a digit into the first output byte
  const wrote = out[0] >= 49 && out[0] <= 57;
  if (wrote) {
    for (let i = 0; i < n; i++) {
      if (refCount[i] !== 1) continue;
      solutionsReturned++;
      const o = i * 81;
      let same = true;
      for (let j = 0; j < 81; j++) if (out[o + j] !== refSolBytes[o + j]) { same = false; break; }
      if (!same) {
        failures++;
        if (examples.length < 5) {
          examples.push({ index: i, puzzle: puzzles[i], expectedSolution: refSol[i], gotSolution: short(ascii.decode(out.slice(o, o + 81))) });
        }
      }
    }
  } else if (limit === 1) {
    failures++;
    examples.push({ index: 0, puzzle: puzzles[0], note: 'batch call wrote no solutions in first-solution mode' });
  }
  return { failures, examples, solutionsReturned };
}

/**
 * @param adapter  see bench/web/adapters/README.md
 * @param job      { bytes: Uint8Array(n*81), refSolBytes: Uint8Array(n*81), refCount: Uint8Array(n), n,
 *                   limit, boundary, warmup, passes, minPassMs, maxReps, passBudgetMs, cellBudgetMs,
 *                   probeMs, pauseMs, now: () => ms, hb: Int32Array(4) | null }
 * @param emit     (msg) => void   progress events for the watchdog ({type:'pass'|'probe'|...})
 */
export async function runCell(adapter, job, emit = () => {}) {
  const { bytes, refSolBytes, refCount, n, limit, boundary, now } = job;
  const hb = job.hb || new Int32Array(4);
  const minPassMs = job.minPassMs ?? 20;
  const maxReps = job.maxReps ?? 100000;
  const pauseMs = job.pauseMs ?? 5;
  const probeMs = job.probeMs ?? 250;
  const res = {
    status: 'ok', n, limit, boundary, warmupRequested: job.warmup, passesRequested: job.passes,
    warmup: job.warmup, passes: job.passes, reducedPasses: false, reps: 1, pass: [],
    probe: null, validation: null, solutionReturned: null, failure: null,
  };

  const puzzles = new Array(n), refSol = new Array(n);
  for (let i = 0; i < n; i++) {
    // TextDecoder gives a fresh flat string per puzzle (not a slice of one big string)
    puzzles[i] = ascii.decode(bytes.subarray(i * 81, i * 81 + 81));
    refSol[i] = ascii.decode(refSolBytes.subarray(i * 81, i * 81 + 81));
  }

  let call, inputs = puzzles, finish = null;
  if (boundary === 'api') {
    call = (p, l) => adapter.solve(p, l);
  } else if (boundary === 'native') {
    const nat = adapter.native;
    inputs = puzzles.map((p) => nat.prepare(p));
    call = (p, l) => nat.solve(p, l);
    finish = (raw, i) => nat.finish(raw, puzzles[i]);
  } else if (boundary !== 'batch') {
    throw new Error('unknown boundary ' + boundary);
  }

  const fail = (status, failure) => { res.status = status; res.failure = failure; hb[0] = PHASE.done; return res; };

  // Untimed per-puzzle pass with try/catch around every call: counts failing puzzles after an
  // exception or a wrong answer, bounded to ~10 s.
  const diagnose = () => {
    hb[0] = PHASE.diagnose;
    const t0 = now();
    let checked = 0, threw = 0, wrong = 0;
    const examples = [];
    for (let i = 0; i < n; i++) {
      if (now() - t0 > 10000) break;
      hb[2] = i;
      checked++;
      let r;
      try { r = call(inputs[i], limit); if (finish) r = finish(r, i); } catch (e) {
        threw++;
        if (examples.length < 5) examples.push({ index: i, puzzle: puzzles[i], threw: short(String(e && e.message || e)) });
        continue;
      }
      const v = validateResults({ refCount: [refCount[i]], limit }, [puzzles[i]], [refSol[i]], [r], 1);
      if (v.failures) {
        wrong++;
        if (examples.length < 5) { v.examples[0].index = i; examples.push(v.examples[0]); }
      }
    }
    return { checked, threw, wrong, examples };
  };

  // ---------------------------------------------------------------- batch
  if (boundary === 'batch') {
    let inBuf = bytes, outBuf;
    if (adapter.allocBatch) {
      const a = adapter.allocBatch(n);
      a.input.set(bytes);
      inBuf = a.input; outBuf = a.output;
      res.batchZeroCopy = true;
    } else {
      outBuf = new Uint8Array(n * 81);
      res.batchZeroCopy = false;
    }
    let reps = 1, cellStart = now();
    let W = job.warmup, N = job.passes;
    for (let p = 0; p < W + N; p++) {
      hb[0] = PHASE.pass; hb[1] = p; hb[2] = -1;
      outBuf.fill(0);
      let sum = 0;
      const t0 = now();
      try {
        for (let r = 0; r < reps; r++) sum = adapter.solveBatch(inBuf, n, limit, outBuf);
      } catch (e) {
        return fail('error', { pass: p, message: short(String(e && e.message || e)) });
      }
      const ms = now() - t0;
      hb[0] = PHASE.validate;
      const v = validateBatch(job, puzzles, refSol, sum, outBuf);
      if (v.failures) return fail('wrong', { pass: p, failures: v.failures, examples: v.examples });
      res.solutionReturned = v.solutionsReturned > 0;
      const phase = p < W ? 'warmup' : 'timed';
      res.pass.push({ phase, ms, reps });
      emit({ type: 'pass', index: p, phase, ms, reps });
      if (p === 0) {
        const total = Math.floor(job.cellBudgetMs / Math.max(ms / reps, minPassMs));
        if (total < W + N) {
          W = Math.max(1, Math.min(W, Math.floor(total / 3)));
          N = Math.max(3, Math.min(N, total - W));
          res.reducedPasses = true; res.warmup = W; res.passes = N;
        }
      }
      if (p < W - 1 && ms < minPassMs) reps = Math.min(maxReps, Math.max(reps + 1, Math.ceil(reps * minPassMs / Math.max(ms, 0.001) * 1.25)));
      if (pauseMs) await sleep(pauseMs);
    }
    res.reps = reps;
    res.cellMs = now() - cellStart;
    res.validation = { passesValidated: res.pass.length, checkedPerPass: n, what: 'sum of counts' + (res.solutionReturned ? ' + every solution' : ' (count only, no solutions written)') };
    hb[0] = PHASE.done;
    return summarise(res);
  }

  // ---------------------------------------------------------------- api / native
  const out = new Array(n);

  // Probe: solve puzzles one after another for ~probeMs (cold). Fail fast on wrong answers, and if the
  // dataset cannot be finished, extrapolate the pass time so hopeless cells are skipped, not DNF'd.
  hb[0] = PHASE.probe; hb[1] = -1;
  {
    let i = 0, tHalf = 0, iHalf = 0;
    const t0 = now();
    try {
      for (; i < n; i++) {
        hb[2] = i;
        out[i] = call(inputs[i], limit);
        if ((i & 7) === 7 || i < 8) {
          const el = now() - t0;
          if (!iHalf && el > probeMs / 2) { iHalf = i + 1; tHalf = el; }
          if (el > probeMs && i + 1 >= 8) { i++; break; }
        }
      }
    } catch (e) {
      const d = diagnose();
      return fail('error', { phase: 'probe', index: i, puzzle: puzzles[i], message: short(String(e && e.message || e)), diagnose: d });
    }
    const el = now() - t0;
    const k = Math.min(i, n);
    if (finish) for (let j = 0; j < k; j++) out[j] = finish(out[j], j);
    const v = validateResults(job, puzzles, refSol, out, k);
    res.probe = { puzzles: k, ms: el };
    if (v.failures) {
      const d = diagnose();
      return fail('wrong', { phase: 'probe', failures: v.failures, checked: k, examples: v.examples, diagnose: d });
    }
    if (k < n) {
      const rate = iHalf && k > iHalf ? (el - tHalf) / (k - iHalf) : el / k; // ms per puzzle, second half of the probe
      const predicted = rate * n;
      res.probe.predictedPassMs = predicted;
      if (predicted > job.passBudgetMs) {
        emit({ type: 'probe', puzzles: k, ms: el, predictedPassMs: predicted });
        return fail('skipped_too_slow', { predictedPassMs: predicted, passBudgetMs: job.passBudgetMs, probePuzzles: k, probeMs: el,
          note: 'not run at this n: pass time extrapolated from a cold probe exceeds the pass budget' });
      }
    }
    emit({ type: 'probe', puzzles: k, ms: el });
  }

  let reps = 1, W = job.warmup, N = job.passes;
  const cellStart = now();
  let solutionsReturned = 0;
  for (let p = 0; p < W + N; p++) {
    hb[0] = PHASE.pass; hb[1] = p;
    let i = 0;
    const t0 = now();
    try {
      for (let r = 0; r < reps; r++) {
        for (i = 0; i < n; i++) {
          hb[2] = i;
          out[i] = call(inputs[i], limit);
        }
      }
    } catch (e) {
      const d = diagnose();
      return fail('error', { pass: p, index: i, puzzle: puzzles[i], message: short(String(e && e.message || e)), diagnose: d });
    }
    const ms = now() - t0;
    hb[0] = PHASE.validate;
    if (finish) for (let j = 0; j < n; j++) out[j] = finish(out[j], j);
    const v = validateResults(job, puzzles, refSol, out, n);
    if (v.failures) return fail('wrong', { pass: p, failures: v.failures, checked: n, examples: v.examples });
    solutionsReturned = v.solutionsReturned;
    const phase = p < W ? 'warmup' : 'timed';
    res.pass.push({ phase, ms, reps });
    emit({ type: 'pass', index: p, phase, ms, reps });
    if (p === 0) {
      const total = Math.floor(job.cellBudgetMs / Math.max(ms / reps, minPassMs));
      if (total < W + N) {
        W = Math.max(1, Math.min(W, Math.floor(total / 3)));
        N = Math.max(3, Math.min(N, total - W));
        res.reducedPasses = true; res.warmup = W; res.passes = N;
      }
    }
    if (p < W - 1 && ms < minPassMs) reps = Math.min(maxReps, Math.max(reps + 1, Math.ceil(reps * minPassMs / Math.max(ms, 0.001) * 1.25)));
    if (pauseMs) await sleep(pauseMs);
  }
  res.reps = reps;
  res.cellMs = now() - cellStart;
  res.solutionReturned = solutionsReturned > 0;
  res.validation = { passesValidated: res.pass.length, checkedPerPass: n, what: 'count and solution of every puzzle, every pass' + (res.solutionReturned ? '' : ' (count only: solver returns no solution in this mode)') };
  hb[0] = PHASE.done;
  return summarise(res);
}

export function summarise(res) {
  const n = res.n;
  const us = res.pass.map((p) => (p.ms * 1000) / (p.reps * n));
  const timed = us.filter((_, i) => res.pass[i].phase === 'timed');
  if (!timed.length) return res;
  const med = median(timed), best = Math.min(...timed), worst = Math.max(...timed);
  res.medianUsPerPuzzle = med;
  res.bestUsPerPuzzle = best;
  res.worstUsPerPuzzle = worst;
  res.puzzlesPerSecMedian = 1e6 / med;
  res.puzzlesPerSecBest = 1e6 / best;
  res.timedSpread = (worst - best) / med;
  res.repsFinal = res.pass[res.pass.length - 1].reps;
  res.timedPassMsMedian = median(res.pass.filter((p) => p.phase === 'timed').map((p) => p.ms));
  // Warm-up audit: first pass that is within 10% of the steady state (median of the timed passes),
  // and how many puzzle solves happened before it (probe included).
  let first = us.findIndex((u) => u <= med * 1.10);
  if (first < 0) first = us.length;
  let solves = res.probe ? res.probe.puzzles : 0;
  for (let i = 0; i < first; i++) solves += res.pass[i].reps * n;
  res.warmupPassesToWithin10pct = first;
  res.puzzleSolvesBeforeWithin10pct = solves;
  res.firstPassOverMedian = us[0] / med;
  res.lastWarmupOverMedian = res.warmup > 0 ? us[res.warmup - 1] / med : null;
  res.warmupSufficient = first <= res.warmup;
  return res;
}
