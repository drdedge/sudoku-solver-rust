// Helpers shared by the npm competitor adapters. Every competitor adapter is built from four pieces:
//   prepare(puzzle81) -> the package's own input type   (outside the timed region at the 'native' boundary)
//   run(input, limit) -> whatever the package returns   (the package call itself)
//   finish(raw, puzzle81, limit) -> {solution, count}   (outside the timed region at the 'native' boundary)
// The 'api' boundary times finish(run(prepare(p))) as one call. Packages whose input already is the
// harness string and whose output needs no conversion have no separate 'native' boundary.
// Conversions are written as tight loops so that the 'api' number is not inflated by sloppy glue.

export const DIST = new URL('../dist/vendor/', import.meta.url);

// 81-char string ('.' blank) -> flat array of 81 numbers. digits become d + digitOffset, blanks `blank`.
export function toFlat(p, blank = 0, digitOffset = 0) {
  const a = new Array(81);
  for (let i = 0; i < 81; i++) {
    const c = p.charCodeAt(i) - 48;
    a[i] = c >= 1 && c <= 9 ? c + digitOffset : blank;
  }
  return a;
}
// -> 9 rows of 9 numbers
export function toRows(p, blank = 0) {
  const g = new Array(9);
  for (let r = 0; r < 9; r++) {
    const row = new Array(9);
    for (let c = 0; c < 9; c++) {
      const d = p.charCodeAt(r * 9 + c) - 48;
      row[c] = d >= 1 && d <= 9 ? d : blank;
    }
    g[r] = row;
  }
  return g;
}
// '.' -> other blank character
export function withBlank(p, ch) {
  let s = '';
  for (let i = 0; i < 81; i++) { const c = p.charCodeAt(i); s += c >= 49 && c <= 57 ? p[i] : ch; }
  return s;
}
const DIGITS = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '?'];
const dig = (v) => (v >= 0 && v <= 9 && (v | 0) === v ? DIGITS[v] : '?');
export function flatToString(a, add = 0) {
  if (!a || a.length !== 81) return null;
  let s = '';
  for (let i = 0; i < 81; i++) s += dig(a[i] + add);
  return s;
}
export function rowsToString(g) {
  if (!g || g.length !== 9) return null;
  let s = '';
  for (let r = 0; r < 9; r++) { const row = g[r]; for (let c = 0; c < 9; c++) s += dig(row[c]); }
  return s;
}
export const first = (solution) => ({ solution, count: solution ? 1 : 0 });

export function makeCompetitor(def) {
  const { prepare, run, finish } = def;
  const stringNative = !prepare && !finish;
  const a = {
    id: def.id, label: def.label, version: def.version, licence: def.licence, kind: def.kind,
    supportsCount: !!def.supportsCount, async: !!def.async, notes: def.notes ?? null,
    init: def.init || (async () => {}),
  };
  if (stringNative) {
    a.solve = run;
  } else if (def.async) {
    a.solve = async (p, limit) => finish(await run(prepare ? prepare(p) : p, limit), p, limit);
  } else if (prepare && finish) {
    a.solve = (p, limit) => finish(run(prepare(p), limit), p, limit);
  } else if (prepare) {
    a.solve = (p, limit) => run(prepare(p), limit);
  } else {
    a.solve = (p, limit) => finish(run(p, limit), p, limit);
  }
  if (!stringNative) a.native = { prepare: prepare || ((p) => p), solve: run, finish: finish || ((r) => r) };
  return a;
}

// wasm-bindgen "bundler" output: instantiate the .wasm with the bundled JS glue as its import module(s).
export async function instantiateBindgen(id, wasmFile, glue, importModules) {
  const imports = {};
  for (const m of importModules) imports[m] = glue;
  const { instance } = await WebAssembly.instantiateStreaming(fetch(new URL(`${id}/${wasmFile}`, DIST)), imports);
  if (glue.__wbg_set_wasm) glue.__wbg_set_wasm(instance.exports);
  if (glue.__bench_bind_wasm) glue.__bench_bind_wasm(instance.exports);
  if (instance.exports.__wbindgen_start) instance.exports.__wbindgen_start();
  return instance;
}
