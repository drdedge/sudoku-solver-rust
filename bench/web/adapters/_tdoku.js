// Adapter factory for the tdoku WebAssembly builds (bench/web/wasm/tdoku_<variant>[_firstsol].wasm,
// produced by bench/scripts/build_tdoku_wasm.sh from third_party/tdoku, BSD-2-Clause, (c) 2019 Tom Dillon).
//
// The glue is written to give tdoku its best case at the "api" boundary:
//  - no Emscripten JS runtime, no ccall: the raw exports are called directly;
//  - the puzzle string is copied byte by byte into wasm memory with no validation or normalisation
//    (the harness guarantees 81 chars, '1'..'9' or '.'; tdoku does not accept '0' for blanks);
//  - the result string is produced by whichever of three decoders is fastest in the running engine,
//    measured once in init() (reported in `notes`).
//
// limit === 1 : {solution, count}.
// limit  >  1 : pristine builds return {solution: null, count} (upstream tdoku only counts when limit > 1);
//               "_firstsol" builds (upstream + bench/scripts/patches/tdoku-first-solution.patch) return
//               the solution as well.
const VERSION = 'tdoku af426180 (2019+), emscripten 7.0.3';

export function makeTdoku(variant, { firstsol = false, archFlags = '' } = {}) {
  const file = `tdoku_${variant}${firstsol ? '_firstsol' : ''}.wasm`;
  let ex = null, u8 = null, inPtr = 0, outPtr = 0, decode = null;
  const refresh = () => { u8 = new Uint8Array(ex.memory.buffer); };
  const td = new TextDecoder('utf-8');
  const decoders = {
    textDecoder: (p) => td.decode(u8.subarray(p, p + 81)),
    fromCharCodeApply: (p) => String.fromCharCode.apply(null, u8.subarray(p, p + 81)),
    concat: (p) => { let s = ''; for (let i = 0; i < 81; i++) s += String.fromCharCode(u8[p + i]); return s; },
  };
  const adapter = {
    id: `tdoku-${variant}${firstsol ? '-firstsol' : ''}`,
    label: `tdoku wasm ${variant}${firstsol ? ' +first-solution patch' : ''}`,
    version: VERSION,
    licence: 'BSD-2-Clause',
    kind: 'wasm',
    supportsCount: true,
    notes: null,
    async init() {
      const url = new URL(`../wasm/${file}`, import.meta.url);
      // Reactor module: C++ static constructors run in _initialize(), after `ex` is set. random_get is
      // only used there, to seed the RNG of tdoku's puzzle generator object (never used by the solver).
      const imports = {
        env: { emscripten_notify_memory_growth: () => { if (ex) refresh(); } },
        wasi_snapshot_preview1: { random_get: (ptr, len) => { crypto.getRandomValues(new Uint8Array(ex.memory.buffer, ptr, len)); return 0; } },
      };
      const { instance } = await WebAssembly.instantiateStreaming(fetch(url), imports);
      ex = instance.exports;
      ex._initialize();
      inPtr = ex.malloc(96);
      outPtr = ex.malloc(96);
      refresh();
      u8[inPtr + 81] = 0;
      // pick the fastest way to turn 81 bytes into a JS string in this engine
      u8.fill(49, outPtr, outPtr + 81);
      const timings = {};
      let best = null;
      for (let round = 0; round < 3; round++) {
        for (const [name, fn] of Object.entries(decoders)) {
          let sink = 0;
          const t0 = performance.now();
          for (let i = 0; i < 4000; i++) sink += fn(outPtr).length;
          const dt = performance.now() - t0;
          if (sink !== 4000 * 81) throw new Error('decoder self-test failed');
          if (round === 2) { timings[name] = Math.round(dt / 4000 * 1e6); if (!best || dt < best.dt) best = { name, dt }; }
        }
      }
      decode = decoders[best.name];
      adapter.notes = { wasm: file, archFlags, solutionDecoder: best.name, decoderNsPerCall: timings };
    },
    solve(puzzle, limit) {
      for (let i = 0; i < 81; i++) u8[inPtr + i] = puzzle.charCodeAt(i);
      const withSolution = limit === 1 || firstsol;
      const count = ex.tdoku_solve(inPtr, limit, withSolution && limit > 1 ? 1 : 0, outPtr);
      return { solution: withSolution && count > 0 ? decode(outPtr) : null, count };
    },
    // Zero-copy batch buffers inside wasm memory. The harness fills `input` once, outside the timed region.
    allocBatch(n) {
      const a = ex.malloc(n * 81 + 1), b = ex.malloc(n * 81 + 1);
      if (!a || !b) throw new Error('malloc failed');
      refresh();
      return { input: u8.subarray(a, a + n * 81), output: u8.subarray(b, b + n * 81) };
    },
    solveBatch(bytes, n, limit, out) {
      const config = firstsol && limit > 1 ? 1 : 0;
      if (bytes.buffer === ex.memory.buffer && out.buffer === ex.memory.buffer) {
        return ex.tdoku_solve_batch(bytes.byteOffset, n, limit, config, out.byteOffset);
      }
      // generic path: copy in, solve, copy out
      const a = ex.malloc(n * 81 + 1), b = ex.malloc(n * 81 + 1);
      refresh();
      u8.set(bytes, a);
      const sum = ex.tdoku_solve_batch(a, n, limit, config, b);
      out.set(u8.subarray(b, b + n * 81));
      ex.free(a); ex.free(b);
      return sum;
    },
  };
  return adapter;
}
