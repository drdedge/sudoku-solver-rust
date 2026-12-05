// Adapter registry. The main thread reads ONLY this file (it never imports an adapter module, so no
// solver code ever runs on the main thread); each Worker imports exactly one `module`.
//   id            : --solvers name, must equal the adapter's own `id`
//   module        : file in this directory
//   group         : 'own' | 'tdoku' | 'competitor'
//   supportsCount : false -> the solver only appears in limit=1 tables
//   boundaries    : which timing boundaries the adapter implements ('api', 'native', 'batch')
//   default       : part of the default --solvers set
const T = (variant, extra = {}) => ([
  { id: `tdoku-${variant}`, module: `tdoku-${variant}.js`, group: 'tdoku', supportsCount: true, boundaries: ['api', 'batch'], default: true, ...extra },
  { id: `tdoku-${variant}-firstsol`, module: `tdoku-${variant}-firstsol.js`, group: 'tdoku', supportsCount: true, boundaries: ['api', 'batch'], default: true, limits: [2], ...extra },
]);

export const ADAPTERS = [
  { id: 'engine-js', module: 'engine-js.js', group: 'own', supportsCount: true, boundaries: ['api'], default: true },
  ...T('sse2'), ...T('ssse3'), ...T('sse41'), ...T('sse42'),
  // tdoku_avx.wasm is byte-identical to tdoku_sse42.wasm (tdoku has no AVX-only code path), so it is
  // registered but not part of the default set.
  ...T('avx', { default: false }),
  ...T('avx2'),
  // ---- npm competitors (bench/web/COMPETITORS.md); bundles are built by bench/scripts/build_vendor_bundles.mjs
  // COMPETITORS-BEGIN
  { id: 'algorithm-ts-sudoku', module: 'algorithm-ts-sudoku.js', group: 'competitor', supportsCount: false, boundaries: ['api', 'native'], default: false },
  { id: 'sudoku-core', module: 'sudoku-core.js', group: 'competitor', supportsCount: true, boundaries: ['api', 'native'], default: false },
  { id: 'sudoku-core-solve', module: 'sudoku-core-solve.js', group: 'competitor', supportsCount: false, boundaries: ['api', 'native'], default: false },
  { id: 'sudoku', module: 'sudoku.js', group: 'competitor', supportsCount: false, boundaries: ['api', 'native'], default: false },
  { id: 'sudoku-umd', module: 'sudoku-umd.js', group: 'competitor', supportsCount: false, boundaries: ['api'], default: false },
  { id: 'lisudoku-solver', module: 'lisudoku-solver.js', group: 'competitor', supportsCount: true, boundaries: ['api', 'native'], default: false },
  { id: 'sudoku-dlx', module: 'sudoku-dlx.js', group: 'competitor', supportsCount: true, boundaries: ['api', 'native'], default: false },
  { id: 'fast-sudoku-solver', module: 'fast-sudoku-solver.js', group: 'competitor', supportsCount: false, boundaries: ['api', 'native'], default: false },
  { id: 'sudoku-multi-solver', module: 'sudoku-multi-solver.js', group: 'competitor', supportsCount: false, boundaries: ['api', 'native'], default: false },
  { id: 'forfuns-sudoku', module: 'forfuns-sudoku.js', group: 'competitor', supportsCount: true, boundaries: ['api', 'native'], default: false },
  { id: 'mattflow-sudoku-solver', module: 'mattflow-sudoku-solver.js', group: 'competitor', supportsCount: false, boundaries: ['api'], default: false },
  { id: 'js-sudoku-solver', module: 'js-sudoku-solver.js', group: 'competitor', supportsCount: false, boundaries: ['api', 'native'], default: false },
  { id: 'sudoku-vision-solver', module: 'sudoku-vision-solver.js', group: 'competitor', supportsCount: false, boundaries: ['api', 'native'], default: false },
  { id: 'rustoku-wasm', module: 'rustoku-wasm.js', group: 'competitor', supportsCount: true, boundaries: ['api'], default: false },
  { id: 'pyroth-sodo', module: 'pyroth-sodo.js', group: 'competitor', supportsCount: false, boundaries: ['api'], default: false },
  { id: 'chamodanethra-sudoku-solver-wasm', module: 'chamodanethra-sudoku-solver-wasm.js', group: 'competitor', supportsCount: false, boundaries: ['api', 'native'], default: false },
  { id: 'rust-sudoku-solver', module: 'rust-sudoku-solver.js', group: 'competitor', supportsCount: false, boundaries: ['api'], default: false },
  { id: 'sudoku-rust', module: 'sudoku-rust.js', group: 'competitor', supportsCount: false, boundaries: ['api', 'native'], default: false },
  { id: 'edracoon-sudoku-solver-wasm', module: 'edracoon-sudoku-solver-wasm.js', group: 'competitor', supportsCount: false, boundaries: ['api', 'native'], default: false },
  { id: 'openzeloku', module: 'openzeloku.js', group: 'competitor', supportsCount: true, boundaries: ['api', 'native'], default: false },
  { id: 'sudokublitz', module: 'sudokublitz.js', group: 'competitor', supportsCount: true, boundaries: ['api'], default: false },
  { id: 'your-own-sudoku-engine', module: 'your-own-sudoku-engine.js', group: 'competitor', supportsCount: false, boundaries: ['api', 'native'], default: false },
  { id: 'qqwing', module: 'qqwing.js', group: 'competitor', supportsCount: true, boundaries: ['api', 'native'], default: false },
  { id: 'sudogame', module: 'sudogame.js', group: 'competitor', supportsCount: false, boundaries: ['api', 'native'], default: false },
  { id: 'cedwards036-sudoku-solver', module: 'cedwards036-sudoku-solver.js', group: 'competitor', supportsCount: true, boundaries: ['api', 'native'], default: false },
  { id: 'lulek1410-sudokudlx', module: 'lulek1410-sudokudlx.js', group: 'competitor', supportsCount: true, boundaries: ['api', 'native'], default: false },
  { id: 'jons-sudoku-solver', module: 'jons-sudoku-solver.js', group: 'competitor', supportsCount: false, boundaries: ['api', 'native'], default: false },
  // COMPETITORS-END
  // ---- the project's own Rust -> wasm package (engine/npm, copied to bench/web/wasm/own/; see _rustwasm.js).
  // Not in the default set because the copy is a build artefact that may be absent: name them in --solvers.
  { id: 'rust-wasm-apex-simd', module: 'rust-wasm-apex-simd.js', group: 'own', supportsCount: true, boundaries: ['api', 'batch'], default: false },
  { id: 'rust-wasm-tdoku-port-simd', module: 'rust-wasm-tdoku-port-simd.js', group: 'own', supportsCount: true, boundaries: ['api', 'batch'], default: false },
  { id: 'rust-wasm-tdoku-port-nosimd', module: 'rust-wasm-tdoku-port-nosimd.js', group: 'own', supportsCount: true, boundaries: ['api', 'batch'], default: false },
  { id: 'rust-wasm-faithful-simd', module: 'rust-wasm-faithful-simd.js', group: 'own', supportsCount: true, boundaries: ['api', 'batch'], default: false },
  { id: 'rust-wasm-faithful-nosimd', module: 'rust-wasm-faithful-nosimd.js', group: 'own', supportsCount: true, boundaries: ['api', 'batch'], default: false },
  // ---- the 2026 rivals compiled by us to wasm32 (see _rivalwasm.js; bench/scripts/build_rivals_wasm.sh)
  { id: 'rival-hydrosudoku-wasm', module: 'rival-hydrosudoku-wasm.js', group: 'rival', supportsCount: true, boundaries: ['api', 'batch'], default: false },
  { id: 'rival-fastdoku-wasm', module: 'rival-fastdoku-wasm.js', group: 'rival', supportsCount: true, boundaries: ['api', 'batch'], default: false },
  // ---- further builds: copy one of the rust-wasm-*.js files / see README.md, then add a line like the ones above
];
