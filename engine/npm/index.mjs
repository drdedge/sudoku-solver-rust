// JS API over the wasm module. Drop-in for engine.js's solve():
//
//   import { init, solve } from './index.mjs';
//   await init();                         // once (compiles the wasm module)
//   solve(puzzle81, { limit: 2 })         // -> { solution, count, nodes, guesses }
//
// puzzle81: 81 characters, '1'..'9' are clues, anything else is a blank.
// limit:    stop after this many solutions (default 2 = uniqueness proof, like engine.js).
// Returns:  solution  first solution found as an 81-char string, or null if count is 0
//           count     number of solutions found, up to limit
//           nodes     search nodes at which the solver branched (tdoku's "guesses")
//           guesses   branch alternatives explored (engine.js's "guesses")

let wasm = null, mem = null, inPtr = 0, outPtr = 0, engineId = 0;
const names = [];

async function loadBytes(simd) {
  const url = new URL(simd ? './sudoku_engine.simd.wasm' : './sudoku_engine.nosimd.wasm', import.meta.url);
  if (url.protocol === 'file:') {
    const { readFile } = await import('node:fs/promises');
    return readFile(url);
  }
  return new Uint8Array(await (await fetch(url)).arrayBuffer());
}

// Smallest valid module using a v128 instruction; validate() is false where wasm SIMD
// is unavailable.
const SIMD_PROBE = new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 123, 3, 2, 1, 0, 10, 10, 1, 8, 0, 65, 0, 253, 15, 253, 98, 11]);
export const simdSupported = () => WebAssembly.validate(SIMD_PROBE);

/**
 * @param {{ simd?: boolean, engine?: string, bytes?: BufferSource }} [opts]
 *   simd:   force the simd128 or the scalar build (default: feature-detect)
 *   engine: one of engines() (default: the first, which is the fastest)
 *   bytes:  the wasm module bytes, if the host wants to load them itself
 */
export async function init(opts = {}) {
  const simd = opts.simd ?? simdSupported();
  const bytes = opts.bytes ?? await loadBytes(simd);
  const { instance } = await WebAssembly.instantiate(bytes, {});
  wasm = instance.exports;
  mem = new Uint8Array(wasm.memory.buffer);
  names.length = 0;
  for (let i = 0; i < wasm.engine_count(); i++) {
    const p = wasm.engine_name_ptr(i), n = wasm.engine_name_len(i);
    names.push(String.fromCharCode(...new Uint8Array(wasm.memory.buffer, p, n)));
  }
  inPtr = wasm.in_ptr(); outPtr = wasm.out_ptr();
  setEngine(opts.engine ?? names[0]);
  return { simd, engines: [...names] };
}

export const engines = () => [...names];
export function setEngine(name) {
  const i = names.indexOf(name);
  if (i < 0) throw new Error(`unknown engine ${name}; have ${names.join(', ')}`);
  engineId = i;
}

function view() {
  // memory.buffer is replaced when wasm memory grows
  if (mem.buffer !== wasm.memory.buffer) mem = new Uint8Array(wasm.memory.buffer);
  return mem;
}

export function solve(puzzle, opts) {
  const limit = opts?.limit ?? 2;
  const m = view();
  for (let i = 0; i < 81; i++) m[inPtr + i] = puzzle.charCodeAt(i);
  const count = wasm.solve(engineId, limit);
  const solution = count ? String.fromCharCode.apply(null, m.subarray(outPtr, outPtr + 81)) : null;
  return { solution, count, nodes: wasm.last_nodes(), guesses: wasm.last_candidates() };
}

/**
 * Batch boundary: n puzzles as n*81 ASCII bytes in, n*81 solution bytes out, one call
 * into wasm. Returns the sum of the solution counts.
 */
export function solveBatch(bytes, n, limit, outSolutions) {
  const p = wasm.batch_reserve(n);
  view().set(bytes.subarray(0, n * 81), p);
  const sum = wasm.solve_batch(engineId, n, limit);
  if (outSolutions) { const o = wasm.batch_out_ptr(); outSolutions.set(view().subarray(o, o + n * 81)); }
  return sum;
}
