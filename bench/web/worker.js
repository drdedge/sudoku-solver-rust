// Dedicated module Worker: runs exactly one benchmark cell for one solver, then reports.
// A fresh Worker is created for every cell (solver x dataset x mode x boundary x n), so JIT state,
// wasm tiers and heaps never leak from one measurement into another, and a hung solver can be
// terminated by the main-thread watchdog without affecting anything else.
import { runCell, timerResolutionMs, PHASE } from './lib/passes.js';

const now = () => performance.now();

self.onmessage = async (ev) => {
  const job = ev.data;
  const hb = job.hbBuffer ? new Int32Array(job.hbBuffer) : new Int32Array(4);
  try {
    hb[0] = PHASE.init;
    const t0 = now();
    const mod = await import(job.adapterUrl);
    const adapter = mod.default;
    await adapter.init();
    const initMs = now() - t0;
    const meta = {
      id: adapter.id, label: adapter.label, version: adapter.version, licence: adapter.licence, kind: adapter.kind,
      supportsCount: !!adapter.supportsCount, hasBatch: typeof adapter.solveBatch === 'function',
      hasNative: !!adapter.native, notes: adapter.notes ?? null,
    };
    self.postMessage({ type: 'ready', initMs, meta, crossOriginIsolated: self.crossOriginIsolated === true });
    const res = await runCell(adapter, { ...job, now, hb }, (m) => self.postMessage(m));
    res.initMs = initMs;
    res.timerResolutionUs = timerResolutionMs(now) * 1000;
    res.workerCrossOriginIsolated = self.crossOriginIsolated === true;
    res.adapterNotes = adapter.notes ?? null;
    self.postMessage({ type: 'done', result: res, meta });
  } catch (e) {
    self.postMessage({ type: 'fatal', message: String(e && e.stack || e).slice(0, 600) });
  }
};
