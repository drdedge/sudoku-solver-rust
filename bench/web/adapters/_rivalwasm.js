// hydrosudoku / fastdoku compiled by us to wasm32 (+simd128) from their Rust sources at the pinned
// commits (research/competitors/wasm; build: bench/scripts/build_rivals_wasm.sh). Neither project ships
// a WebAssembly build or a JS API, so this is NOT a published artefact of theirs: on wasm32 each runs its
// scalar band engine (their SIMD triad engines are AVX2/NEON only). The module has the same raw exports
// as our own, so it is driven through the very same JS glue (engine/npm/index.mjs) and pays the same
// boundary cost as our package.
import * as pkg from '../wasm/own/index.mjs';

const hex = async (buf) => [...new Uint8Array(await crypto.subtle.digest('SHA-256', buf))].map((b) => b.toString(16).padStart(2, '0')).join('');
const VERSION = { hydrosudoku: '567ac27', fastdoku: '93250e4' };

export function makeRivalWasm(engine) {
  const adapter = {
    id: `rival-${engine}-wasm`,
    label: `${engine} (rival, our wasm32 simd128 build of its Rust source)`,
    version: VERSION[engine],
    licence: 'BSD-2-Clause',
    kind: 'wasm',
    supportsCount: true,
    notes: null,
    async init() {
      const bytes = await (await fetch(new URL('../wasm/rivals.wasm', import.meta.url))).arrayBuffer();
      const info = await pkg.init({ bytes, engine });
      adapter.notes = { wasm: 'rivals.wasm', wasmBytes: bytes.byteLength, wasmSha256: await hex(bytes), engines: info.engines, engineUsed: engine };
    },
    solve(puzzle, limit) { return pkg.solve(puzzle, { limit }); },
    solveBatch(bytes, n, limit, out) { return pkg.solveBatch(bytes, n, limit, out); },
  };
  return adapter;
}
