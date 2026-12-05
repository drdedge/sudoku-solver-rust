#!/usr/bin/env node
// Writes bench/web/COMPETITORS.md from
//   bench/web/competitors_raw.json        (npm registry search + download counts, see npm_field.mjs)
//   bench/web/vendor/package-lock.json    (pinned versions + integrity hashes)
//   bench/web/vendor/node_modules/<pkg>/  (package.json and LICENSE files, READ AS TEXT ONLY)
// and from the DECISIONS table below (what each package's solve API is and why it is in or out).
// Nothing from the packages is imported or executed.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const WEB = path.resolve(HERE, '../web');
const NM = path.join(WEB, 'vendor/node_modules');
const raw = JSON.parse(fs.readFileSync(path.join(WEB, 'competitors_raw.json'), 'utf8'));
const lock = JSON.parse(fs.readFileSync(path.join(WEB, 'vendor/package-lock.json'), 'utf8'));
const vendored = Object.keys(JSON.parse(fs.readFileSync(path.join(WEB, 'vendor/package.json'), 'utf8')).dependencies);

function licenceFileKind(t) {
  const h = t.slice(0, 1500);
  if (/GNU AFFERO GENERAL PUBLIC LICENSE/i.test(h)) return 'AGPL-3.0 text';
  if (/GNU LESSER GENERAL PUBLIC/i.test(h)) return 'LGPL text';
  if (/GNU GENERAL PUBLIC LICENSE\s+Version 2/i.test(h)) return 'GPL-2.0 text';
  if (/GNU GENERAL PUBLIC LICENSE\s+Version 3/i.test(h)) return 'GPL-3.0 text';
  if (/Apache License/i.test(h)) return 'Apache-2.0 text';
  if (/Permission is hereby granted, free of charge/i.test(t)) return 'MIT text';
  if (/Permission to use, copy, modify, and\/or distribute/i.test(t)) return 'ISC text';
  if (/Redistribution and use in source and binary forms/i.test(t)) return 'BSD text';
  return 'unrecognised text';
}
function facts(name) {
  const dir = path.join(NM, name);
  const pj = JSON.parse(fs.readFileSync(path.join(dir, 'package.json'), 'utf8'));
  const files = fs.readdirSync(dir).filter((f) => /^(licen[sc]e|copying)/i.test(f));
  const licFile = files.map((f) => `\`${f}\`: ${licenceFileKind(fs.readFileSync(path.join(dir, f), 'utf8'))}`).join('; ') || '**no licence file**';
  const r = raw.packages.find((p) => p.name === name) || {};
  const repo = String((pj.repository && (pj.repository.url || pj.repository)) || '').replace(/^git\+/, '').replace(/^git:/, 'https:').replace(/\.git$/, '');
  const l = lock.packages['node_modules/' + name] || {};
  return { name, version: pj.version, dl: r.downloadsLastMonth ?? null, licPkg: pj.license ?? null, licFile, repo, integrity: l.integrity, published: r.date ? r.date.slice(0, 10) : '' };
}

// id = adapter id in bench/web/adapters (null = no adapter). verdict: 'in' | 'out'.
// flag = licence remark. api/count describe the package, why = selection reason or exclusion reason.
const D = {
  'sudoku-gen': { id: null, verdict: 'out', api: 'none: `getSudoku(difficulty)` generates a puzzle together with its stored solution', count: 'n/a', why: 'generator only, cannot solve a given puzzle (highest download count of the field, listed so that nobody wonders where it went)' },
  '@algorithm.ts/sudoku': { id: 'algorithm-ts-sudoku', verdict: 'in', api: '`new SudokuSolver({childMatrixWidth:3}).solve(puzzle: number[81] (0..8, -1 blank), out: number[81])` -> boolean; dancing links', count: 'first solution only', why: 'top 8 by downloads (#1 solver)' },
  'sudoku-core': { id: 'sudoku-core (+ sudoku-core-solve)', verdict: 'in', api: 'headline `solve(board)` is a human-logic solver that never guesses -> `{solved, board, steps, ...}`; brute force is `getUniqueSolution(board: (number|null)[81])` -> grid only if exactly one solution, `hasAnySolution(board)` -> boolean', count: 'yes, natively "is it unique" (`getUniqueSolution` + `hasAnySolution`); no first-solution-only call that works on every puzzle', why: 'top 8 by downloads (#2). Two adapters: `sudoku-core` = `getUniqueSolution` (both modes do the uniqueness work), `sudoku-core-solve` = the headline human-logic `solve()`' },
  'sudoku': { id: 'sudoku', verdict: 'in', flag: '**no licence field and no licence file**; README says GPL-3.0-or-later', api: '`solvepuzzle(board: (number|null)[81], digits 0..8)` -> same shape or null', count: 'first solution only', why: 'top 8 by downloads (#3)' },
  'sudoku-umd': { id: 'sudoku-umd', verdict: 'in', api: '`sudoku.solve(board: 81-char string, "." blank)` -> solution string or false (robatron sudoku.js, Norvig-style propagation + search)', count: 'first solution only', why: 'top 8 by downloads (#4)' },
  'lisudoku-solver': { id: 'lisudoku-solver', verdict: 'in', flag: 'package.json says "SEE LICENSE IN LICENSE"; file is AGPL-3.0', api: 'Rust -> wasm (wasm-bindgen). `bruteSolve(constraints: {gridSize, fixedNumbers:[{position:{row,col},value}], regions})` -> `{solutionCount, solution?: number[][]}`', count: 'yes (`solutionCount`, stops at 2) and returns the grid', why: 'top 8 by downloads (#5); wasm/Rust' },
  'sudoku-dlx': { id: 'sudoku-dlx', verdict: 'in', api: '`solveString(sudoku: 81-char string, all?: boolean)` -> one `{number,row,col}[]` per solution; dancing links ("Fast Sudoku solver")', count: 'yes, but only "first" or "all" (no stop at 2); limit=2 is run as "all"', why: 'top 8 by downloads (#6); advertises fast' },
  '@fgv/ts-sudoku-lib': { id: null, verdict: 'out', api: 'none: rules / state / hint library (puzzle model, cages, validity); no function that solves a 9x9 grid', count: 'n/a', why: 'no programmatic solver' },
  'fast-sudoku-solver': { id: 'fast-sudoku-solver', verdict: 'in', api: '`solveSudoku(grid: number[9][9], -1 unknown)` -> `[solvable, solution: number[9][9]]`', count: 'first solution only', why: 'top 8 by downloads (#7); advertises fast' },
  'sudoku-multi-solver': { id: 'sudoku-multi-solver', verdict: 'in', api: 'async: `new SudokuSolver({board: number[9][9], -1 empty}).solve()` -> `Promise<number[9][9]>`, fills the board in place', count: 'first solution only', why: 'top 8 by downloads (#8); advertises fast' },
  '@forfuns/sudoku': { id: 'forfuns-sudoku', verdict: 'in', api: '`new Sudoku(puzzle: number[81], -1 blank, strict).getSolution()` -> number[81]; `strict=true` throws when the puzzle has more than one solution', count: 'yes via `strict` (unique or not); grid returned when unique', why: 'next by downloads (#9)' },
  '@mattflow/sudoku-solver': { id: 'mattflow-sudoku-solver', verdict: 'in', api: '`solve(puzzle: string | array, options)` -> 81-char string; called with `{emptyValue: ".", maxIterations: 0}` (see findings: the default iteration cap is cumulative across calls)', count: 'first solution only', why: 'next by downloads (#10)' },
  'js-sudoku-solver': { id: 'js-sudoku-solver', verdict: 'in', flag: 'ISC in package.json, **no licence file**', api: '`getSudokuSolution(board: number[9][9], "9x9")` -> `{status, solution: number[9][9]}`', count: 'first solution only', why: 'next by downloads (#10, tie). **Returns wrong grids** (see findings)' },
  'sudoku-vision-solver': { id: 'sudoku-vision-solver', verdict: 'in', flag: 'no repository URL', api: '`getSudokuSolution(grid: number[9][9])` -> `number[9][9]` or null', count: 'first solution only', why: 'advertises "high-performance"' },
  'qqwing': { id: 'qqwing', verdict: 'in', flag: 'GPL-2.0 in package.json, **no licence file**', api: '`q = new qqwing(); q.setPuzzle(number[81]); q.solve()` -> boolean, `q.getSolutionString()`; `q.countSolutions()` -> number', count: 'yes, counts all solutions (no stop at 2), returns no grid from the counting call', why: 'JS port of the well-known QQWing solver' },
  'jons-sudoku-solver': { id: 'jons-sudoku-solver', verdict: 'in', flag: 'MIT in package.json, **no licence file**', api: '`SudokuSolver.solve(grid: number[9][9])` -> `number[9][9]` (human strategies + backtracking)', count: 'first solution only', why: 'additional plain solver below the top 8' },
  '@lulek1410/sudokudlx': { id: 'lulek1410-sudokudlx', verdict: 'in', api: '`m = SudokuToOptionsMatrixConverter.createOptionsMatrix(grid: number[9][9]); sols = new Dlx().solve(m, numSolutions); convertSolutionToSudoku(m, sols[0])`', count: 'yes (`numSolutions`)', why: 'dancing links (DLX). **Returns wrong grids / wrong counts** (see findings)' },
  '@cedwards036/sudoku-solver': { id: 'cedwards036-sudoku-solver', verdict: 'in', api: '`solveClassicSudoku(grid: number[9][9])` -> array of at most 2 solutions', count: 'yes, always looks for a second solution (limit=1 does limit=2 work)', why: 'dancing links (DLX); the only package whose native semantics are exactly "limit 2"' },
  'rustoku-wasm': { id: 'rustoku-wasm', verdict: 'in', api: 'Rust -> wasm. `solve(board: string)` -> string; `count_solutions(board: string, until?)` -> number', count: 'yes (`count_solutions(board, 2)`), count only, no grid from that call', why: 'wasm/Rust' },
  '@pyroth/sodo': { id: 'pyroth-sodo', verdict: 'in', api: 'Rust -> wasm. `solve(puzzle: string, size?)` -> string', count: 'first solution only', why: 'wasm/Rust' },
  '@chamodanethra/sudoku_solver-wasm': { id: 'chamodanethra-sudoku-solver-wasm', verdict: 'in', api: 'Rust -> wasm. `calculate(data: string)` (nine lines of nine digits, "0" blank) -> same layout', count: 'first solution only', why: 'wasm/Rust' },
  'openzeloku': { id: 'openzeloku', verdict: 'in', api: '`solve(grid: number[81], 9)` -> number[81] or null; `countSolutions(grid, 9, limit)` -> `{solved, unique, solution, solutionCount}`', count: 'yes, with a limit, and returns the grid', why: 'advertises "fast, dependency-free"' },
  'sudogame': { id: 'sudogame', verdict: 'in', flag: 'MIT in package.json, **no licence file**', api: '`new SpeedSolver({size:3}).solve(grid: number[9][9])` -> `{question, solution}` (SAT, MiniSat compiled to asm.js)', count: 'first solution only (a separate `LazySolver` generator enumerates all solutions; not used)', why: 'advertises a "fast and efficient" SpeedSolver' },
  'sudoku-wasm': { id: null, verdict: 'out', flag: '**no licence field, no licence file**, no repository', api: 'Rust -> wasm. `solve()` on a board object returns only a boolean; the package exposes no getter for the solved grid', count: 'n/a', why: 'cannot return a solution, so nothing can be validated' },
  'sudoku-wasm-engine': { id: null, verdict: 'out', flag: 'MIT in package.json, **no licence file**; repository URL is the placeholder `github.com/yourusername/...`', api: 'C++ -> wasm (Emscripten **pthreads**). `new SudokuEngine(path).initialize()` then `solvePuzzle(str)` -> `{solution, solved}`; bulk API runs batches on a thread pool', count: 'first solution only', why: 'NOT EVALUATED: its entry point loads the wasm glue by appending a `<script>` to `document.body` and reads `window.Module`, so it cannot run inside a Web Worker (every solver in this harness runs in its own Worker with a watchdog), and its Emscripten glue spawns its own pthread Workers from the page URL. Advertises "high-performance ... multithreaded batch processing": this is a gap of the field, see caveats' },
  'sudokublitz': { id: 'sudokublitz', verdict: 'in', api: '`solve(new Board(str81), {stopAtFirst, maxSolutions})` -> `{count, solution}`', count: 'yes, with a limit, and returns the grid', why: 'advertises "high-performance"' },
  'wasm-sudoku-solver': { id: null, verdict: 'out', api: 'the tarball contains Rust sources (`crate/`), a webpack config and a demo page, but **no built `.wasm`**', count: 'n/a', why: 'nothing runnable is published; building a competitor\'s Rust crate ourselves would no longer be "the npm package"' },
  'rust-sudoku-solver': { id: 'rust-sudoku-solver', verdict: 'in', flag: '**no licence field, no licence file**, no repository', api: 'Rust -> wasm. `solve_string(s: string)` -> string (undocumented; any non-digit is a blank)', count: 'first solution only', why: 'wasm/Rust' },
  '@edracoon/sudoku-solver-wasm': { id: 'edracoon-sudoku-solver-wasm', verdict: 'in', flag: '**no licence field, no licence file**', api: 'C -> wasm (Emscripten). `solveFlat(grid: 81-char string, "0" blank)` -> string or null', count: 'first solution only', why: 'wasm' },
  '@uninorte/cerebro-sudoku': { id: null, verdict: 'out', flag: 'MIT in package.json, **no licence file**, no repository', api: 'single 27 kB source file without README', count: 'unknown', why: 'NOT EVALUATED: 27 downloads/month, no documentation, not in the top 8 and does not advertise speed' },
  'sudoku-rust': { id: 'sudoku-rust', verdict: 'in', flag: '**no licence field, no licence file**, no repository', api: 'Rust -> wasm. `solve_sudoku_js(board: number[9][9])` -> `number[9][9]`', count: 'first solution only', why: 'wasm/Rust' },
  'qqwing-wasm': { id: null, verdict: 'out', flag: '**MISMATCH**: package.json says GPL-2.0-or-later, the `LICENSE` file is LGPL text', api: 'Emscripten build of the QQWing command-line program; the only export is `callMain(argv)` with stdin/stdout', count: 'n/a', why: 'no programmatic solve API (a CLI in wasm)' },
  'your-own-sudoku-engine': { id: 'your-own-sudoku-engine', verdict: 'in', flag: 'no repository URL', api: '`solve(board: number[81])` -> `{board: number[81], success}`', count: 'first solution only', why: 'advertises "highly optimized"' },
};

const rows = vendored.map(facts).sort((a, b) => (b.dl ?? 0) - (a.dl ?? 0));
const missing = rows.filter((r) => !D[r.name]).map((r) => r.name);
if (missing.length) throw new Error('no decision for: ' + missing.join(', '));
const esc = (s) => String(s).replace(/\|/g, '\\|');
const fetched = raw.fetchedAt.slice(0, 10);
const win = raw.packages[0].downloadsWindow;

// packages of the search result that were NOT installed, for the "what else is out there" list
const ranked = [...raw.packages].sort((a, b) => (b.downloadsLastMonth ?? 0) - (a.downloadsLastMonth ?? 0));
const notInstalled = ranked.filter((p) => !vendored.includes(p.name) && p.name !== 'neun-by-neun' && (p.downloadsLastMonth ?? 0) >= 400);

let md = '';
const w = (s = '') => { md += s + '\n'; };
w('# The competitor field: Sudoku solvers on npm');
w();
w('Generated by `bench/scripts/make_competitors_md.mjs` (data) with hand-written decisions in that script.');
w('Timings are **not** in this file; they are in `RESULTS_PRELIM.md` and `bench/results/raw/web_*.json`.');
w();
w('## How the field was found');
w();
w(`* \`bench/scripts/npm_field.mjs\`, run ${raw.fetchedAt}: npm registry search (\`registry.npmjs.org/-/v1/search\`) for`);
w(`  ${Object.entries(raw.terms).map(([t, v]) => `\`${t}\` (${v.fetched} of ${v.total})`).join(', ')};`);
w(`  ${raw.uniquePackagesSeen} distinct packages seen, ${raw.packages.length} of them Sudoku-related by name/description/keywords.`);
w(`* Monthly downloads: \`api.npmjs.org/downloads/point/last-month/<pkg>\`, window **${win}**, fetched **${fetched}**. Raw data: \`bench/web/competitors_raw.json\`.`);
w('* The search term `tdoku` has zero hits: nobody publishes tdoku (or a port of it) on npm.');
w('* Selection rule: the 8 most-downloaded packages that have a programmatic 9x9 solve, plus every package that advertises');
w('  speed, WebAssembly or Rust, plus a few plain solvers just below the cut. Packages whose description says they are');
w('  an app, a UI component, a generator, an API client or a format converter were not installed (list at the end).');
w('* Every installed package is pinned in `bench/web/vendor/package.json` / `package-lock.json` (exact version + sha512');
w('  integrity) and was installed with `npm install --ignore-scripts`. None of them was ever loaded in Node. Their entry');
w('  files were read as text to write the adapters in `bench/web/adapters/`.');
w();
w('A word on the download numbers: below roughly 1000/month they say little. A whole band of unrelated solver packages');
w('sits at 430-490 downloads/month (see the list at the end), which looks like the floor that mirrors and bots give any');
w('package. Only the first six or seven entries are clearly above that floor.');
w();
w('## SECURITY FINDING: `neun-by-neun` ships host-fingerprinting / exfiltration code');
w();
w('`neun-by-neun@0.1.0` (803 downloads/month, rank 13 of the field, no repository, this version published 2026-11-06, described as a');
w('zero-dependency Sudoku generator and solver with a CLI) was installed for inspection (with `--ignore-scripts`; it has no');
w('install scripts) and then **removed**. Its tarball contains `src/helper.js`');
w('(sha256 `66b2d940fbb203d7bbb141352fc1436019afa2e2a1056fa38c7481860f2545b8`), which collects the host name, user name,');
w('Windows domain / logon server, whether a proxy is configured, OneDrive paths, VPN indicators and entries of the hosts');
w('file, and sends them with an HTTP GET to an external host. It is called from the package\'s CLI (`bin/nine-by-nine.js`),');
w('not from the library entry `src/index.js`. A comment in the file calls this a harmless self-test; that is the package\'s');
w('own text and was given no weight. The code was **never executed** here (not in Node, not in a browser).');
w('Tarball integrity: `sha512-iVvoVXWahDJCBqNJ3bfzvP3JRCz+kYEBqvRx+TdJSo+Fz3uJFhcTz9aU/ABHnFQkHdk0xm4PSW9cuK80XfzSsA==`.');
w('It is excluded from the benchmark and is not in `package.json` / `package-lock.json`. Do not add it back.');
w();
w('## Table');
w();
w(`Monthly downloads: window ${win}, fetched ${fetched}. "Licence" = the \`license\` field of package.json AND what the licence`);
w('file in the tarball actually is; mismatches and missing pieces are in bold. "Count?" = can the package tell whether a');
w('puzzle has more than one solution (needed for the limit=2 mode) or does it only return the first solution it finds.');
w();
w('| # | package @ pinned version | downloads / month | licence: package.json | licence: file in tarball | repository | benchmark | adapter id |');
w('|--:|---|--:|---|---|---|---|---|');
rows.forEach((r, i) => {
  const d = D[r.name];
  w(`| ${i + 1} | \`${r.name}@${r.version}\` | ${r.dl ?? '?'} | ${r.licPkg ? esc(r.licPkg) : '**none**'} | ${r.licFile} | ${r.repo || '**none**'} | ${d.verdict === 'in' ? 'included' : '**excluded**'} | ${d.id ? '`' + d.id + '`' : ''} |`);
});
const nbn = raw.packages.find((p) => p.name === 'neun-by-neun') || {};
w(`| - | \`neun-by-neun@${nbn.version ?? '0.1.0'}\` | ${nbn.downloadsLastMonth ?? '?'} | ${nbn.license ?? 'not in registry data'} (registry metadata) | (package removed, not re-read) | ${(nbn.links && nbn.links.repository) || '**none**'} | **excluded: malicious code, see above** | |`);
w();
w('### What each package\'s solve API takes and returns');
w();
w('| package | solve API (as shipped) | count solutions? | why included / why excluded | licence remarks |');
w('|---|---|---|---|---|');
for (const r of rows) {
  const d = D[r.name];
  w(`| \`${r.name}\` | ${esc(d.api)} | ${esc(d.count)} | ${d.verdict === 'in' ? 'IN: ' : '**OUT**: '}${esc(d.why)} | ${d.flag ? esc(d.flag) : ''} |`);
}
w();
const inc = rows.filter((r) => D[r.name].verdict === 'in');
w(`Included: **${inc.length} packages** (${inc.length + 1} adapters, \`sudoku-core\` has two). Excluded after inspection: ${rows.length - inc.length} (+ \`neun-by-neun\`).`);
w();
w('### Licence summary');
w();
w('* **Mismatch**: `qqwing-wasm` (package.json GPL-2.0-or-later, file is LGPL text). `lisudoku-solver` says "SEE LICENSE IN LICENSE" and the file is AGPL-3.0 (consistent, but strong copyleft).');
w('* **No licence at all** (no field, no file): `sudoku` (README claims GPL-3.0-or-later), `sudoku-wasm`, `rust-sudoku-solver`, `sudoku-rust`, `@edracoon/sudoku-solver-wasm`.');
w('* **Field only, no licence file in the tarball**: `js-sudoku-solver` (ISC), `qqwing` (GPL-2.0), `jons-sudoku-solver` (MIT), `sudogame` (MIT), `sudoku-wasm-engine` (MIT), `@uninorte/cerebro-sudoku` (MIT).');
w('* Copyleft among the included: `lisudoku-solver` (AGPL-3.0), `qqwing` (GPL-2.0), `sudoku` (GPL-3.0-or-later per README).');
w('* Consequence for this repository: the packages are **not redistributed**. `bench/web/vendor/node_modules/` and the esbuild');
w('  output `bench/web/dist/` are git-ignored; only names, versions and hashes are committed. Publishing a hosted benchmark page');
w('  that serves these bundles would be redistribution and needs a licence review per package (the unlicensed ones cannot be served).');
w();
w('## Findings about included packages (details and exact puzzles: `RESULTS_PRELIM.md`)');
w();
w('* `js-sudoku-solver@2.0.2` returns **invalid grids**. Cause, read from the package source');
w('  (`sudoku/Step-Validator/isValid9x9.js`): the box check is `if (board[tempRow][tempCol] == num) false;` (the `return` is');
w('  missing), so the 3x3-box constraint is never enforced.');
w('* `@lulek1410/sudokudlx@1.0.9`, used exactly as its README shows, returns grids that contain zeros or wrong digits and');
w('  reports a second solution for uniquely solvable puzzles. Its cover step unlinks a column header when the column becomes');
w('  empty instead of failing, so unsatisfiable constraints are dropped silently.');
w('* `sudoku-core@4.1.1`: the function people will call first, `solve()`, is a human-technique solver that gives up when a');
w('  puzzle needs guessing. That is by design and it is reported as such (adapter `sudoku-core-solve`), next to the package\'s');
w('  brute-force `getUniqueSolution()` (adapter `sudoku-core`).');
w('* `@mattflow/sudoku-solver@2.2.0` with default options stops working after a few hundred puzzles: its step counter is a');
w('  module-global `var iterations = 0` that is never reset, so once the process has done 2^20 search steps in total every');
w('  further call throws "Max iterations reached. No solution found." (seen in all three browsers on `puzzles0_kaggle`).');
w('  The adapter therefore passes the documented `maxIterations: 0` ("disable"). This is the one package that is not run');
w('  with its default options.');
w('* `rust-sudoku-solver@0.1.3` has no documentation; that any non-digit means "blank" (and that `0` does not) was found by');
w('  trial in the browser.');
w('* `qqwing@1.3.4` randomises its guess order (`Math.random`), so its time on puzzles that need guessing varies run to run.');
w('* `sudoku-multi-solver@2.0.7` is async-only; every call is awaited inside the timed region (one microtask hop per puzzle).');
w();
w('## Not installed (search hits with at least 400 downloads/month)');
w();
w('Decided from the registry description only; their code was not inspected. "below cut" = an ordinary solver library that');
w('ranks below the top 8 and does not advertise speed, wasm or Rust.');
w();
w('| downloads / month | package | description (registry) | reason |');
w('|--:|---|---|---|');
const REASON = [
  [/^proto-sudoku-wc$/, 'web-component app'], [/killer-sudoku-generator/, 'killer-Sudoku generator'], [/cli-sudoku/, 'terminal game extension'],
  [/electron-game/, 'game'], [/apiverve/, 'client of a hosted API (generator)'], [/dsh-sudoku-waiting/, 'games for a chat UI'], [/sudojo/, 'client / types of a hosted API'],
  [/ts-sudoku-ui/, 'React UI'], [/capacitor/, 'billing bridge of an app'], [/penpa-to-scl|sudoku-formats/, 'format converter'], [/unica/, 'puzzle generator'],
  [/kazu/, 'multi-puzzle collection'], [/puzzletide/, 'multi-puzzle generator'], [/sudokuru/, 'app package'], [/sudoku-vue|sudoku-react/, 'UI adapter'],
];
for (const p of notInstalled) {
  const hit = REASON.find(([re]) => re.test(p.name));
  w(`| ${p.downloadsLastMonth} | \`${p.name}@${p.version}\` | ${esc((p.description || '').slice(0, 110))} | ${hit ? 'not a solver library: ' + hit[1] : 'below cut'} |`);
}
w();
w('Also seen and not installed: `klsudoku` (252/month) and `sudoku-c` (70/month) are native Node addons (C++/N-API) and cannot run');
w('in a browser; `@sudoku-studio/cryptominisat` and `@sudoku-studio/pblib` are SAT toolkits, not Sudoku solvers.');
w();
w('## Caveats for anyone who wants to make a "fastest" claim from this field');
w();
w('* The field is "npm packages". Fast solvers that are not on npm (tdoku itself, JCZSolve, fsss2,');
w('  solvers embedded in web apps) are not in it, except tdoku, which this project compiled to wasm itself.');
w('* `sudoku-wasm-engine` (multithreaded wasm, 40 downloads/month) was not measured because it cannot run in a Worker.');
w('* The solver packages in the 430-490 downloads band were not measured (list above).');
w('* Most packages solve "first solution only". The limit=2 tables therefore have far fewer rows, and some rows do different');
w('  work there: count without a grid (`rustoku-wasm`, `qqwing`, upstream tdoku), "find all" (`sudoku-dlx`), or uniqueness');
w('  test (`sudoku-core`, `@forfuns/sudoku`). The adapter header comments say exactly which calls are used.');
fs.writeFileSync(path.join(WEB, 'COMPETITORS.md'), md);
console.log(`wrote ${path.join(WEB, 'COMPETITORS.md')}: ${rows.length} installed packages, ${inc.length} included, ${notInstalled.length} not-installed rows`);
