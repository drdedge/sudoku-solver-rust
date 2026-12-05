#!/usr/bin/env node
// Bundles the vendored npm competitor packages for the browser with esbuild.
//
// SECURITY: the packages under bench/web/vendor/node_modules are untrusted. This script never
// require()s or imports them. esbuild only parses and concatenates their text; .wasm files are copied
// and their import/export sections are read with the small parser below (no WebAssembly.Module in Node).
// The bundles are executed only inside a dedicated Web Worker of the benchmark page.
//
//   node bench/scripts/build_vendor_bundles.mjs            # all
//   node bench/scripts/build_vendor_bundles.mjs sudoku-dlx # some
//
// Output: bench/web/dist/vendor/<id>/index.js (+ wasm files) and bench/web/dist/vendor/manifest.json
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const WEB = path.resolve(HERE, '../web');
const VENDOR = path.join(WEB, 'vendor');
const NM = path.join(VENDOR, 'node_modules');
const OUT = path.join(WEB, 'dist/vendor');
const esbuild = createRequire(path.join(WEB, 'tools/package.json'))('esbuild'); // our build tool, not a competitor

// id -> { pkg, entry, wasm?: [files copied next to the bundle], wasmNs?: specifier of a `import * as wasm from '<spec>'`
//         that is replaced by a late-bound namespace (old wasm-bindgen "bundler" output) }
export const COMPETITORS = [
  { id: 'algorithm-ts-sudoku', pkg: '@algorithm.ts/sudoku', entry: 'lib/esm/index.mjs' },
  { id: 'sudoku-core', pkg: 'sudoku-core', entry: 'dist/index.mjs' },
  { id: 'sudoku', pkg: 'sudoku', entry: 'dist-web/index.js' },
  { id: 'sudoku-umd', pkg: 'sudoku-umd', entry: 'sudoku.js' },
  { id: 'lisudoku-solver', pkg: 'lisudoku-solver', entry: 'lisudoku_solver_bg.js', wasm: ['lisudoku_solver_bg.wasm'] },
  { id: 'sudoku-dlx', pkg: 'sudoku-dlx', entry: 'built/lib/index.js' },
  { id: 'fast-sudoku-solver', pkg: 'fast-sudoku-solver', entry: 'dist/index.js' },
  { id: 'sudoku-multi-solver', pkg: 'sudoku-multi-solver', entry: 'lib/sudoku-multi-solver.mjs' },
  { id: 'forfuns-sudoku', pkg: '@forfuns/sudoku', entry: 'index.js' },
  { id: 'mattflow-sudoku-solver', pkg: '@mattflow/sudoku-solver', entry: 'index.js' },
  { id: 'js-sudoku-solver', pkg: 'js-sudoku-solver', entry: 'index.js' },
  { id: 'sudoku-vision-solver', pkg: 'sudoku-vision-solver', entry: 'dist/index.mjs' },
  { id: 'rustoku-wasm', pkg: 'rustoku-wasm', entry: 'rustoku_wasm_bg.js', wasm: ['rustoku_wasm_bg.wasm'] },
  { id: 'pyroth-sodo', pkg: '@pyroth/sodo', entry: 'sodo_wasm.js', wasm: ['sodo_wasm_bg.wasm'] },
  { id: 'chamodanethra-sudoku-solver-wasm', pkg: '@chamodanethra/sudoku_solver-wasm', entry: 'sudoku_solver_wasm.js', wasm: ['sudoku_solver_wasm_bg.wasm'], wasmNs: './sudoku_solver_wasm_bg.wasm' },
  { id: 'rust-sudoku-solver', pkg: 'rust-sudoku-solver', entry: 'rust_sudoku_solver.js', wasm: ['rust_sudoku_solver_bg.wasm'], wasmNs: './rust_sudoku_solver_bg' },
  { id: 'sudoku-rust', pkg: 'sudoku-rust', entry: 'sudoku_rust_bg.js', wasm: ['sudoku_rust_bg.wasm'], wasmNs: './sudoku_rust_bg.wasm' },
  { id: 'edracoon-sudoku-solver-wasm', pkg: '@edracoon/sudoku-solver-wasm', entry: 'module/index.js', wasm: ['module/sudoku.wasm'] },
  { id: 'openzeloku', pkg: 'openzeloku', entry: 'dist/index.js' },
  { id: 'sudokublitz', pkg: 'sudokublitz', entry: 'dist/index.mjs' },
  { id: 'your-own-sudoku-engine', pkg: 'your-own-sudoku-engine', entry: 'dist/index.mjs' },
  { id: 'qqwing', pkg: 'qqwing', entry: 'qqwing-1.3.4.js' },
  { id: 'sudogame', pkg: 'sudogame', entry: 'dist/index.mjs' },
  { id: 'cedwards036-sudoku-solver', pkg: '@cedwards036/sudoku-solver', entry: 'lib/index.js' },
  { id: 'lulek1410-sudokudlx', pkg: '@lulek1410/sudokudlx', entry: 'lib/index.js' },
  { id: 'jons-sudoku-solver', pkg: 'jons-sudoku-solver', entry: 'lib/index.js' },
];

// ---- minimal WebAssembly section reader (imports + exports only) -------------------------------
function wasmInfo(buf) {
  let p = 8;
  const u32 = () => { let r = 0, s = 0, b; do { b = buf[p++]; r |= (b & 0x7f) << s; s += 7; } while (b & 0x80); return r >>> 0; };
  const name = () => { const n = u32(); const s = buf.toString('utf8', p, p + n); p += n; return s; };
  const limits = () => { const f = buf[p++]; u32(); if (f & 1) u32(); };
  const imports = [], exports = [];
  if (buf.readUInt32LE(0) !== 0x6d736100) throw new Error('not a wasm file');
  while (p < buf.length) {
    const id = buf[p++], size = u32(), end = p + size;
    if (id === 2) {
      for (let n = u32(); n > 0; n--) {
        const module = name(), field = name(), kind = buf[p++];
        if (kind === 0) u32(); else if (kind === 1) { p++; limits(); } else if (kind === 2) limits(); else if (kind === 3) { p += 2; } else throw new Error('import kind ' + kind);
        imports.push({ module, name: field, kind: ['function', 'table', 'memory', 'global'][kind] });
      }
    } else if (id === 7) {
      for (let n = u32(); n > 0; n--) { const field = name(), kind = buf[p++]; u32(); exports.push({ name: field, kind: ['function', 'table', 'memory', 'global'][kind] }); }
    }
    p = end;
  }
  return { imports, exports };
}

const sha256 = (b) => crypto.createHash('sha256').update(b).digest('hex');
const readJsonText = (f) => JSON.parse(fs.readFileSync(f, 'utf8')); // package.json is data, read as text

async function buildOne(c) {
  const pkgDir = path.join(NM, c.pkg);
  const pj = readJsonText(path.join(pkgDir, 'package.json'));
  const outDir = path.join(OUT, c.id);
  fs.rmSync(outDir, { recursive: true, force: true });
  fs.mkdirSync(outDir, { recursive: true });
  const wasmFiles = [];
  let nsInfo = null;
  for (const w of c.wasm || []) {
    const bytes = fs.readFileSync(path.join(pkgDir, w));
    const info = wasmInfo(bytes);
    fs.writeFileSync(path.join(outDir, path.basename(w)), bytes);
    wasmFiles.push({ file: path.basename(w), bytes: bytes.length, sha256: sha256(bytes), importModules: [...new Set(info.imports.map((i) => i.module))], imports: info.imports.map((i) => `${i.module}:${i.name}`), exports: info.exports.map((e) => e.name) });
    if (c.wasmNs) nsInfo = info;
  }
  const plugins = [];
  if (c.wasmNs) {
    // `import * as wasm from './x_bg.wasm'` cannot be bundled. Replace it by a module whose named exports
    // are bound later, by __bench_bind_wasm(instance.exports), once the adapter has instantiated the wasm.
    const names = nsInfo.exports.map((e) => e.name).filter((n) => /^[A-Za-z_$][\w$]*$/.test(n));
    const src = `export let ${names.join(', ')};\nexport function __bench_bind_wasm(e) {\n${names.map((n) => `  ${n} = e[${JSON.stringify(n)}];`).join('\n')}\n}\n`;
    plugins.push({
      name: 'late-bound-wasm-namespace',
      setup(b) {
        b.onResolve({ filter: /.*/ }, (args) => (args.path === c.wasmNs ? { path: 'wasm-ns', namespace: 'bench-wasm-ns' } : null));
        b.onLoad({ filter: /.*/, namespace: 'bench-wasm-ns' }, () => ({ contents: src, loader: 'js' }));
      },
    });
  }
  const entry = path.join(pkgDir, c.entry);
  const stdin = c.wasmNs
    ? { contents: `export * from ${JSON.stringify(entry)};\nexport { __bench_bind_wasm } from ${JSON.stringify(c.wasmNs)};\n`, resolveDir: pkgDir, loader: 'js' }
    : null;
  const result = await esbuild.build({
    ...(stdin ? { stdin } : { entryPoints: [entry] }),
    bundle: true, format: 'esm', platform: 'browser', target: 'es2022', outfile: path.join(outDir, 'index.js'),
    external: ['node:*', 'fs', 'path', 'url', 'module', 'crypto', 'worker_threads', 'os', 'child_process'],
    absWorkingDir: VENDOR, logLevel: 'silent', legalComments: 'inline', minify: false, sourcemap: false, plugins,
    banner: { js: `// esbuild bundle of ${c.pkg}@${pj.version} (licence per package.json: ${JSON.stringify(pj.license ?? null)}). Third-party code: do not redistribute; browser Worker only.` },
  });
  const js = fs.readFileSync(path.join(outDir, 'index.js'));
  return {
    id: c.id, package: c.pkg, version: pj.version, licenseField: pj.license ?? null, entry: c.entry,
    bundle: `${c.id}/index.js`, bundleBytes: js.length, bundleSha256: sha256(js), wasm: wasmFiles,
    warnings: result.warnings.map((w) => w.text).slice(0, 10),
  };
}

const only = process.argv.slice(2);
fs.mkdirSync(OUT, { recursive: true });
const manifestFile = path.join(OUT, 'manifest.json');
const manifest = fs.existsSync(manifestFile) ? JSON.parse(fs.readFileSync(manifestFile, 'utf8')) : { esbuild: esbuild.version, bundles: {} };
manifest.esbuild = esbuild.version;
for (const c of COMPETITORS) {
  if (only.length && !only.includes(c.id)) continue;
  try {
    const m = await buildOne(c);
    manifest.bundles[c.id] = m;
    console.log(`ok   ${c.id.padEnd(34)} ${m.package}@${m.version}  ${m.bundleBytes} B${m.wasm.length ? '  wasm ' + m.wasm.map((w) => `${w.file} ${w.bytes} B imports from [${w.importModules.join(', ')}]`).join('; ') : ''}${m.warnings.length ? '  warnings: ' + m.warnings.join(' | ') : ''}`);
  } catch (e) {
    manifest.bundles[c.id] = { id: c.id, package: c.pkg, error: String(e.message || e).slice(0, 500) };
    console.log(`FAIL ${c.id}: ${String(e.message || e).slice(0, 500)}`);
  }
}
fs.writeFileSync(manifestFile, JSON.stringify(manifest, null, 1));
await esbuild.stop?.();
