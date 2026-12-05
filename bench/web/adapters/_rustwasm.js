// Adapter factory for the project's own Rust -> wasm package (engine/npm: index.mjs + two .wasm builds).
// It goes through the package's PUBLIC JS API, exactly as a user of the npm package would:
//   init({simd, bytes}), solve(puzzle81, {limit}) -> {solution, count, nodes, guesses},
//   solveBatch(bytes, n, limit, out) -> sum of counts.
//
// The driver only serves files under bench/web, so the package is copied (not modified) to
// bench/web/wasm/own/ first (run_matrix.mjs does this at start):
//   mkdir -p bench/web/wasm/own && cp engine/npm/index.mjs engine/npm/*.wasm bench/web/wasm/own/
// init() hashes the .wasm it loads and index.mjs; both sha256 go into the result file (`adapterNotes`),
// so a number can always be tied to the build it came from.
//
// Batch boundary: the package's solveBatch copies the n*81 input bytes into wasm memory and the n*81
// output bytes back out on every call (about 16 kB per 100 puzzles); the tdoku adapter does not
// (zero-copy buffers). That copy is part of this package's API and is inside the timed region.
import * as pkg from '../wasm/own/index.mjs';

const hex = async (buf) => [...new Uint8Array(await crypto.subtle.digest('SHA-256', buf))].map((b) => b.toString(16).padStart(2, '0')).join('');

// engine: one of the names the package reports from engines() ('tdoku_port', 'faithful', ...).
// NOTE: the package's own default is engines()[0], which at the time of writing is 'faithful' (the port
// of baseline/engine.js), NOT 'tdoku_port'; the adapters therefore always name the engine explicitly.
export function makeRustWasm(simd, engine) {
  const adapter = {
    id: `rust-wasm-${engine.replace(/_/g, '-')}-${simd ? 'simd' : 'nosimd'}`,
    label: `sudoku-engine-wasm (ours, Rust "${engine}", ${simd ? 'simd128' : 'scalar'})`,
    version: 'engine/npm (sha256 in adapterNotes)',
    licence: 'project (MIT AND BSD-2-Clause)',
    kind: 'wasm',
    supportsCount: true,
    notes: null,
    async init() {
      const file = simd ? 'sudoku_engine.simd.wasm' : 'sudoku_engine.nosimd.wasm';
      const bytes = await (await fetch(new URL(`../wasm/own/${file}`, import.meta.url))).arrayBuffer();
      const glue = await (await fetch(new URL('../wasm/own/index.mjs', import.meta.url))).arrayBuffer();
      const info = await pkg.init({ simd, bytes, engine });
      adapter.notes = { wasm: file, wasmBytes: bytes.byteLength, wasmSha256: await hex(bytes), indexMjsSha256: await hex(glue), engines: info.engines, packageDefaultEngine: info.engines[0], engineUsed: engine };
    },
    solve(puzzle, limit) { return pkg.solve(puzzle, { limit }); },
    solveBatch(bytes, n, limit, out) { return pkg.solveBatch(bytes, n, limit, out); },
  };
  return adapter;
}
