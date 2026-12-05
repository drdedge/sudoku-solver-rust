// Pass logic shared by the browser worker (worker.js) and the Node runner (run_node.mjs).
//
// One "cell" = (solver, dataset, mode/limit, boundary, n). A cell is:
//   init -> probe -> warm-up passes -> N timed passes.
// A pass is `reps` consecutive loops over the first n puzzles of the dataset, timed as ONE block with
// performance.now() (never single puzzles). `reps` is chosen during the first warm-up passes so that a
// pass lasts at least minPassMs. Validation happens after every pass, outside the timed region.
//
// Warm-up is adaptive, because JIT and wasm tier-up need *time*, not a fixed number of passes (V8 moves
// wasm from Liftoff to TurboFan in the background, which takes seconds when the browser has one core):
//   warm-up continues until  passes >= W  AND  solving time >= minWarmupMs  AND  the last STABLE_K
//   warm-up passes agree within STABLE_TOL;  it is cut off at maxWarmupMs (warmupConverged = false).
// Every pass (warm-up and timed) is recorded so the warm-up can be audited.
//
// Slow cells: if W + N passes would not fit into cellBudgetMs, the cell runs a reduced fixed schedule
// (never fewer than 1 warm-up + 3 timed passes) and is flagged reducedPasses.
//
// Boundaries
//   api    : adapter.solve(puzzle81: string, limit) -> {solution, count}, one call per puzzle.
//            The 81-char JS string in and the result object out are inside the timed region.
//   native : optional, for packages whose own input/output types are not strings:
//            adapter.native.solve(prepared, limit) with adapter.native.prepare(puzzle81) done before and
//            adapter.native.finish(raw, puzzle81, limit) -> {solution, count} done after the timed region.
//            This is the most favourable honest number for such a package.
//   batch  : adapter.solveBatch(bytes, n, limit, out) -> sum of counts, one call per loop.

export const PHASE = { init: 0, probe: 1, pass: 2, validate: 3, diagnose: 4, done: 5 };
export const STABLE_K = 5;
export const STABLE_TOL = 0.04;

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
const errText = (e) => short(String((e && e.message) || e));

// Checks results[0..k) against the reference. Returns {failures, examples, solutionsReturned}.
function validateResults(refCount, limit, puzzles, refSol, results, k, offset = 0) {
  let failures = 0, solutionsReturned = 0;
  const examples = [];
  for (let i = 0; i < k; i++) {
    const r = results[i];
    const wantCount = Math.min(refCount[offset + i], limit);
    let ok = r != null && typeof r === 'object' && r.count === wantCount;
    if (ok) {
      const sol = r.solution;
      if (sol != null) {
        solutionsReturned++;
        // a returned solution must be THE reference solution whenever the puzzle has exactly one
        if (refCount[offset + i] === 1 && sol !== refSol[offset + i]) ok = false;
        if (refCount[offset + i] === 0) ok = false;
      } else if (limit === 1 && wantCount === 1) {
        ok = false; // first-solution mode must return the solution
      }
    }
    if (!ok) {
      failures++;
      if (examples.length < 5) {
        examples.push({
          index: offset + i, puzzle: puzzles[offset + i], expectedSolution: refSol[offset + i], expectedCount: wantCount,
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
        if (examples.length < 5) examples.push({ index: i, puzzle: puzzles[i], expectedSolution: refSol[i], gotSolution: short(ascii.decode(out.slice(o, o + 81))) });
      }
    }
  } else if (limit === 1) {
    failures++;
    examples.push({ index: 0, puzzle: puzzles[0], note: 'batch call wrote no solutions in first-solution mode' });
  }
  return { failures, examples, solutionsReturned };
}

// The timed loops live in small plain functions of their own (not inside the async runCell), so the
// JITs compile them like any ordinary hot function. Each Worker runs exactly one cell, so `solve` is
// monomorphic here. `hb[2] = i` is the watchdog heartbeat (one store into a SharedArrayBuffer).
function loopSync(solve, inputs, out, n, reps, limit, hb) {
  for (let r = 0; r < reps; r++) {
    for (let i = 0; i < n; i++) {
      hb[2] = i;
      out[i] = solve(inputs[i], limit);
    }
  }
}
// For packages whose solve API returns a Promise: every call is awaited inside the timed region.
async function loopAsync(solve, inputs, out, n, reps, limit, hb) {
  for (let r = 0; r < reps; r++) {
    for (let i = 0; i < n; i++) {
      hb[2] = i;
      out[i] = await solve(inputs[i], limit);
    }
  }
}
function loopBatch(solveBatch, inBuf, n, limit, outBuf, reps) {
  let sum = 0;
  for (let r = 0; r < reps; r++) sum = solveBatch(inBuf, n, limit, outBuf);
  return sum;
}

// Runs warm-up + timed passes. onePass(reps, passIndex) performs one timed pass plus its validation and
// returns {ms} or {fail: [status, failure]}.
async function schedule(job, res, emit, now, onePass, opts = {}) {
  const minPassMs = job.minPassMs ?? 50;
  const maxReps = opts.fixedReps ? 1 : (job.maxReps ?? 100000);
  const pauseMs = job.pauseMs ?? 5;
  const W = Math.max(1, job.warmup), N = job.passes;
  const minWarmupMs = job.minWarmupMs ?? 2000, maxWarmupMs = job.maxWarmupMs ?? 15000;
  let reps = 1, p = 0, warmMs = 0, fixed = null; // fixed = {W, N} reduced schedule for slow cells
  let converged = false;
  const perLoop = [];
  const record = (phase, ms) => {
    res.pass.push({ phase, ms, reps });
    perLoop.push(ms / reps);
    emit({ type: 'pass', index: p, phase, ms, reps });
    p++;
  };
  // ---- warm-up
  for (;;) {
    const r = await onePass(reps, p);
    if (r.fail) return r.fail;
    warmMs += r.ms;
    record('warmup', r.ms);
    if (p === 1) {
      const total = Math.floor(job.cellBudgetMs / Math.max(r.ms / reps, minPassMs));
      if (total < W + N) {
        const w = Math.max(1, Math.min(W, Math.floor(total / 3)));
        fixed = { W: w, N: Math.max(3, Math.min(N, total - w)) };
        res.reducedPasses = true;
      }
    }
    if (pauseMs) await sleep(pauseMs);
    if (fixed) { if (p >= fixed.W) break; continue; }
    if (p <= 3 && r.ms < minPassMs && reps < maxReps) {
      reps = Math.min(maxReps, Math.max(reps + 1, Math.ceil((reps * minPassMs) / Math.max(r.ms, 0.001) * 1.25)));
      continue;
    }
    if (p >= W && warmMs >= minWarmupMs && perLoop.length >= STABLE_K) {
      const last = perLoop.slice(-STABLE_K);
      const lo = Math.min(...last), hi = Math.max(...last);
      if ((hi - lo) / lo <= STABLE_TOL) { converged = true; break; }
    }
    if (warmMs >= maxWarmupMs && p >= W) break;
  }
  res.warmup = p;
  res.warmupMs = warmMs;
  res.warmupConverged = fixed ? null : converged;
  // ---- timed
  const timedN = fixed ? fixed.N : N;
  for (let k = 0; k < timedN; k++) {
    const r = await onePass(reps, p);
    if (r.fail) return r.fail;
    record('timed', r.ms);
    if (pauseMs) await sleep(pauseMs);
  }
  res.passes = timedN;
  res.reps = reps;
  return null;
}

/**
 * @param adapter  see bench/web/adapters/README.md
 * @param job      { bytes: Uint8Array(n*81), refSolBytes: Uint8Array(n*81), refCount: Uint8Array(n), n,
 *                   limit, boundary, warmup, passes, minPassMs, minWarmupMs, maxWarmupMs, maxReps,
 *                   passBudgetMs, cellBudgetMs, probeMs, pauseMs, now: () => ms, hb: Int32Array(4) | null }
 * @param emit     (msg) => void   progress events for the watchdog ({type:'pass'|'probe'|...})
 */
export async function runCell(adapter, job, emit = () => {}) {
  const { bytes, refSolBytes, refCount, n, limit, boundary, now } = job;
  const hb = job.hb || new Int32Array(4);
  const probeMs = job.probeMs ?? 250;
  const res = {
    status: 'ok', n, limit, boundary, warmupRequested: job.warmup, passesRequested: job.passes,
    warmup: 0, passes: 0, reducedPasses: false, reps: 1, pass: [],
    probe: null, validation: null, solutionReturned: null, failure: null,
  };
  const cellStart = now();
  const fail = (status, failure) => { res.status = status; res.failure = failure; res.cellMs = now() - cellStart; hb[0] = PHASE.done; return res; };

  const puzzles = new Array(n), refSol = new Array(n);
  for (let i = 0; i < n; i++) {
    // TextDecoder gives a fresh flat string per puzzle (not a slice of one big string)
    puzzles[i] = ascii.decode(bytes.subarray(i * 81, i * 81 + 81));
    refSol[i] = ascii.decode(refSolBytes.subarray(i * 81, i * 81 + 81));
  }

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
    const solveBatch = adapter.solveBatch;
    const failed = await schedule(job, res, emit, now, async (reps, p) => {
      hb[0] = PHASE.pass; hb[1] = p; hb[2] = -1;
      outBuf.fill(0);
      let sum, ms;
      try {
        const t0 = now();
        sum = loopBatch(solveBatch, inBuf, n, limit, outBuf, reps);
        ms = now() - t0;
      } catch (e) {
        return { fail: ['error', { pass: p, message: errText(e) }] };
      }
      hb[0] = PHASE.validate;
      const v = validateBatch(job, puzzles, refSol, sum, outBuf);
      if (v.failures) return { fail: ['wrong', { pass: p, failures: v.failures, examples: v.examples }] };
      res.solutionReturned = v.solutionsReturned > 0;
      return { ms };
    });
    if (failed) return fail(...failed);
    res.cellMs = now() - cellStart;
    res.validation = { passesValidated: res.pass.length, checkedPerPass: n, what: 'sum of counts' + (res.solutionReturned ? ' + every solution' : ' (count only, no solutions written)') };
    hb[0] = PHASE.done;
    return summarise(res);
  }

  // ---------------------------------------------------------------- api / native
  // NOTE: solve functions are called as plain functions (no `this`).
  const isAsync = adapter.async === true;
  let call, prepare = null, finish = null;
  if (boundary === 'api') {
    call = adapter.solve;
  } else if (boundary === 'native') {
    const nat = adapter.native;
    prepare = nat.prepare;
    call = nat.solve;
    finish = (raw, i) => nat.finish(raw, puzzles[i], limit);
  } else {
    throw new Error('unknown boundary ' + boundary);
  }
  const makeInputs = () => (prepare ? puzzles.map((p) => prepare(p)) : puzzles);
  let inputs = makeInputs();
  const out = new Array(n);

  // Untimed pass with try/catch around every call: counts failing puzzles after an exception or a
  // wrong answer, bounded to ~3 s.
  const diagnose = async () => {
    hb[0] = PHASE.diagnose;
    const t0 = now();
    let checked = 0, threw = 0, wrong = 0;
    const examples = [];
    for (let i = 0; i < n; i++) {
      if (now() - t0 > (job.diagnoseMs ?? 3000)) break;
      hb[2] = i;
      checked++;
      let r;
      try {
        r = call(prepare ? prepare(puzzles[i]) : puzzles[i], limit);
        if (isAsync) r = await r;
        if (finish) r = finish(r, i);
      } catch (e) {
        threw++;
        if (examples.length < 5) examples.push({ index: i, puzzle: puzzles[i], threw: errText(e) });
        continue;
      }
      const v = validateResults(refCount, limit, puzzles, refSol, [r], 1, i);
      if (v.failures) { wrong++; if (examples.length < 5) examples.push(v.examples[0]); }
    }
    return { checked, threw, wrong, examples };
  };

  // Probe: solve puzzles one after another for ~probeMs (cold). Fail fast on wrong answers, and if the
  // dataset cannot be finished, extrapolate the pass time so hopeless cells are skipped, not DNF'd.
  hb[0] = PHASE.probe; hb[1] = -1;
  {
    let i = 0, tHalf = 0, iHalf = 0;
    const t0 = now();
    try {
      for (; i < n; i++) {
        hb[2] = i;
        const r = call(inputs[i], limit);
        out[i] = isAsync ? await r : r;
        if ((i & 7) === 7 || i < 8) {
          const el = now() - t0;
          if (!iHalf && el > probeMs / 2) { iHalf = i + 1; tHalf = el; }
          if (el > probeMs && i + 1 >= 8) { i++; break; }
        }
      }
    } catch (e) {
      const d = await diagnose();
      return fail('error', { phase: 'probe', index: i, puzzle: puzzles[i], message: errText(e), diagnose: d });
    }
    const el = now() - t0;
    const k = Math.min(i, n);
    try {
      if (finish) for (let j = 0; j < k; j++) out[j] = finish(out[j], j);
    } catch (e) {
      return fail('error', { phase: 'probe/finish', message: errText(e), diagnose: await diagnose() });
    }
    const v = validateResults(refCount, limit, puzzles, refSol, out, k);
    res.probe = { puzzles: k, ms: el };
    if (v.failures) {
      const d = await diagnose();
      return fail('wrong', { phase: 'probe', failures: v.failures, checked: k, examples: v.examples, diagnose: d });
    }
    // Does the package modify the input it is given (e.g. solve the board in place)? Then prepared
    // inputs cannot be reused: they are rebuilt before every pass and a pass is exactly one loop.
    if (prepare) {
      for (let j = 0; j < k; j++) {
        if (JSON.stringify(inputs[j]) !== JSON.stringify(prepare(puzzles[j]))) { res.inputMutated = true; break; }
      }
      res.inputMutated = res.inputMutated === true;
      if (res.inputMutated) inputs = makeInputs();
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

  let solutionsReturned = 0;
  const failed = await schedule(job, res, emit, now, async (reps, p) => {
    if (res.inputMutated) inputs = makeInputs();
    hb[0] = PHASE.pass; hb[1] = p;
    let ms;
    try {
      if (isAsync) {
        const t0 = now();
        await loopAsync(call, inputs, out, n, reps, limit, hb);
        ms = now() - t0;
      } else {
        const t0 = now();
        loopSync(call, inputs, out, n, reps, limit, hb);
        ms = now() - t0;
      }
    } catch (e) {
      const i = hb[2];
      const d = await diagnose();
      return { fail: ['error', { pass: p, index: i, puzzle: puzzles[i], message: errText(e), diagnose: d }] };
    }
    hb[0] = PHASE.validate;
    try {
      if (finish) for (let j = 0; j < n; j++) out[j] = finish(out[j], j);
    } catch (e) {
      return { fail: ['error', { pass: p, phase: 'finish', message: errText(e) }] };
    }
    const v = validateResults(refCount, limit, puzzles, refSol, out, n);
    if (v.failures) return { fail: ['wrong', { pass: p, failures: v.failures, checked: n, examples: v.examples }] };
    solutionsReturned = v.solutionsReturned;
    return { ms };
  }, { fixedReps: res.inputMutated === true });
  if (failed) return fail(...failed);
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
  // the last pass that is NOT within 10% (late tier-up shows up here), and how many puzzle solves /
  // how much solving time happened before the steady state was first reached (probe included).
  let first = us.findIndex((u) => u <= med * 1.10);
  if (first < 0) first = us.length;
  let lastSlowWarm = -1;
  for (let i = 0; i < res.warmup; i++) if (us[i] > med * 1.10) lastSlowWarm = i;
  let solves = res.probe ? res.probe.puzzles : 0, ms = res.probe ? res.probe.ms : 0;
  for (let i = 0; i <= lastSlowWarm; i++) { solves += res.pass[i].reps * n; ms += res.pass[i].ms; }
  res.firstPassWithin10pct = first;
  res.warmupPassesNeeded = lastSlowWarm + 1;       // passes until every later warm-up pass is within 10% of steady state
  res.warmupSolvesNeeded = solves;
  res.warmupMsNeeded = ms;
  res.firstPassOverMedian = us[0] / med;
  res.lastWarmupOverMedian = res.warmup > 0 ? us[res.warmup - 1] / med : null;
  return res;
}
