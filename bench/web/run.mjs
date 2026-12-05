#!/usr/bin/env node
// Browser benchmark driver. No browser-automation driver is involved: this script starts a local HTTP
// server (cross-origin isolated), launches the browser binary directly on the benchmark page, waits for
// the page to POST its results back, kills the browser and writes bench/results/raw/web_<browser>.json.
//
//   flock /tmp/sudoku-bench.lock taskset -c 3 node bench/web/run.mjs --browser chromium
//
// Options (all optional except --browser):
//   --browser chromium|firefox|webkitgtk
//   --datasets a,b,c        default: the five default datasets (see DEFAULT_DATASETS)
//   --n 10000,1000,100      descending ladder of puzzle counts. A solver is run at the first n it can
//                           finish inside the pass budget. Default: 10000,1000,100
//   --all-n-solvers a,b     these solvers are run at EVERY n of the ladder (reference rows for the
//                           small-n tables). Default: engine-js
//   --warmup W --passes N   default 10 / 20. W is a MINIMUM: warm-up continues until at least W passes and
//                           --min-warmup-ms (2000) of solving are done and the last 5 warm-up passes agree
//                           within 4%, capped at --max-warmup-ms (15000). All pass times are recorded.
//   --solvers a,b,c|default|all|group:<own|tdoku|competitor>
//   --limits 1,2            modes; default both
//   --boundaries api,native,batch   default all three (each adapter runs those it implements)
//                           'best' = native if the adapter has it, otherwise api (one boundary per solver)
//   --min-pass-ms 50        a pass is repeated loops over the dataset until it lasts at least this long
//   --pass-budget-ms 20000  watchdog: a pass longer than this is a DNF
//   --cell-budget-ms 30000  slow cells get fewer passes (never fewer than 1 warm-up + 3 timed)
//   --out <file>            default bench/results/raw/web_<browser>.json
//   --merge                 merge into an existing --out file (same browser build) instead of replacing it
//   --timeout-min 240       overall limit for the browser session (--timeout-s for seconds)
//   --units s:1,s:2,t:1     explicit list of solver:limit units instead of --solvers x --limits
//   --units-file f.json     the same as a JSON list [{dataset, solver, limit}, ...] (what run_matrix.mjs uses)
//   --prune-failed          a solver that failed on an earlier dataset is recorded as 'not_run' on later ones
//   --hold-budget-s 70      lock etiquette: stop starting new units when the next one might not finish in
//                           time; what was done is recorded (unitsDone) so run_matrix.mjs can resume.
//                           Normally you do not call run.mjs directly for a full matrix: run_matrix.mjs
//                           takes /tmp/sudoku-bench.lock once per short hold and calls this driver.
import http from 'node:http';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import crypto from 'node:crypto';
import { spawn, execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, '../..');
const TDOKU = path.join(ROOT, 'third_party/tdoku');
export const DEFAULT_DATASETS = ['puzzles0_kaggle', 'puzzles2_17_clue', 'puzzles3_magictour_top1465', 'puzzles5_forum_hardest_1905_11+', 'puzzles6_forum_hardest_1106'];

function parseArgs(argv) {
  const a = {};
  for (let i = 0; i < argv.length; i++) {
    const k = argv[i];
    if (!k.startsWith('--')) throw new Error('unexpected argument ' + k);
    const key = k.slice(2);
    if (i + 1 < argv.length && !argv[i + 1].startsWith('--')) a[key] = argv[++i]; else a[key] = true;
  }
  return a;
}
const sh = (cmd, args, opts = {}) => { try { return execFileSync(cmd, args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'], ...opts }).trim(); } catch { return null; } };
const sha256 = (file) => { try { return crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex'); } catch { return null; } };
// sha256 of a large binary (the browser), cached by path + size + mtime so that it is not recomputed in every short hold
const sha256Cached = (file) => {
  try {
    const st = fs.statSync(file), key = `${file}|${st.size}|${st.mtimeMs}`, cacheFile = path.join(os.tmpdir(), 'sudoku-bench-sha256-cache.json');
    let cache = {};
    try { cache = JSON.parse(fs.readFileSync(cacheFile, 'utf8')); } catch {}
    if (!cache[key]) { cache[key] = sha256(file); try { fs.writeFileSync(cacheFile, JSON.stringify(cache)); } catch {} }
    return cache[key];
  } catch { return null; }
};
const list = (s) => String(s).split(',').map((x) => x.trim()).filter(Boolean);

// ---------------------------------------------------------------- datasets
const dataCache = new Map();
export function loadPuzzles(name) {
  if (dataCache.has(name)) return dataCache.get(name);
  if (!/^[A-Za-z0-9_+.-]+$/.test(name)) throw new Error('bad dataset name');
  const text = fs.readFileSync(path.join(TDOKU, 'data', name), 'latin1');
  const out = [];
  for (const raw of text.split('\n')) {
    if (!raw || raw[0] === '#') continue;
    const line = raw.slice(0, 81);
    if (line.length < 81) continue;                       // blank / short lines
    if (!/^[1-9.0]{81}$/.test(line)) throw new Error(`dataset ${name}: bad puzzle line "${line}"`);
    out.push(line.replace(/0/g, '.'));
  }
  dataCache.set(name, out);
  return out;
}
export function loadRef(name) {
  const file = path.join(HERE, 'ref', name + '.sol');
  return fs.readFileSync(file, 'latin1').split('\n').filter((l) => l && l[0] !== '#');
}

// ---------------------------------------------------------------- environment / provenance
export function hostInfo() {
  const lscpu = sh('lscpu', []) || '';
  const field = (k) => (lscpu.split('\n').find((l) => l.startsWith(k + ':')) || '').split(':').slice(1).join(':').trim() || null;
  const status = fs.existsSync('/proc/self/status') ? fs.readFileSync('/proc/self/status', 'utf8') : '';
  return {
    lscpuModel: field('Model name'), lscpuCpus: field('CPU(s)'), lscpuMHz: field('CPU MHz') || field('BogoMIPS'),
    lscpuL2: field('L2 cache'), lscpuL3: field('L3 cache'), hypervisor: field('Hypervisor vendor'),
    cpusAllowedList: (status.match(/Cpus_allowed_list:\s*(\S+)/) || [])[1] || null,
    kernel: os.release(), os: (sh('sh', ['-c', '. /etc/os-release; echo "$PRETTY_NAME"']) || os.type()),
    node: process.version, loadavg: os.loadavg(), totalMemGiB: +(os.totalmem() / 2 ** 30).toFixed(1),
  };
}
export function projectInfo() {
  const manifestFile = path.join(HERE, 'wasm/manifest.json');
  const manifest = fs.existsSync(manifestFile) ? JSON.parse(fs.readFileSync(manifestFile, 'utf8')) : null;
  const harness = {};
  const adapterFiles = fs.readdirSync(path.join(HERE, 'adapters')).filter((f) => f.endsWith('.js')).sort().map((f) => 'adapters/' + f);
  for (const f of ['index.html', 'main.js', 'worker.js', 'lib/passes.js', 'lib/units.js', 'run.mjs', 'run_matrix.mjs', ...adapterFiles]) harness[f] = sha256(path.join(HERE, f));
  return {
    repoHead: sh('git', ['-C', ROOT, 'rev-parse', 'HEAD']),
    tdokuCommit: sh('git', ['-C', TDOKU, 'rev-parse', 'HEAD']),
    emsdkVersion: (() => { try { return JSON.parse(fs.readFileSync(path.join(ROOT, 'third_party/emsdk/upstream/emscripten/emscripten-version.txt'), 'utf8')); } catch { return null; } })(),
    emcc: manifest?.emcc ?? null,
    wasmManifest: manifest,
    engineJsSha256: sha256(path.join(ROOT, 'baseline/engine.js')),
    refSha256: (() => { try { return fs.readFileSync(path.join(HERE, 'ref/SHA256SUMS'), 'utf8').trim().split('\n'); } catch { return null; } })(),
    harnessSha256: harness,
  };
}

// ---------------------------------------------------------------- browsers
function findChromium() {
  if (process.env.CHROMIUM_BIN) return process.env.CHROMIUM_BIN;
  // The image wraps Playwright's full Chromium in a shell script that adds switches to headless
  // launches (among them a V8 flag). The benchmark starts the real binary so nothing is injected.
  const base = '/opt/pw-browsers';
  if (fs.existsSync(base)) {
    for (const d of fs.readdirSync(base).filter((x) => /^chromium-\d+$/.test(x)).sort().reverse()) {
      for (const rel of ['real/chrome-linux64/chrome', 'chrome-linux64/chrome', 'chrome-linux/chrome']) {
        const p = path.join(base, d, rel);
        if (fs.existsSync(p) && fs.readFileSync(p).subarray(0, 4).toString('latin1') === '\x7fELF') return p;
      }
    }
  }
  throw new Error('full Chromium binary not found (set CHROMIUM_BIN)');
}

const FIREFOX_PREFS = {
  // quiet first run, no update / telemetry / background traffic
  'browser.shell.checkDefaultBrowser': false, 'browser.startup.homepage_override.mstone': 'ignore',
  'browser.aboutwelcome.enabled': false, 'startup.homepage_welcome_url': '', 'startup.homepage_welcome_url.additional': '',
  'datareporting.policy.dataSubmissionEnabled': false, 'datareporting.healthreport.uploadEnabled': false,
  'toolkit.telemetry.enabled': false, 'toolkit.telemetry.unified': false, 'toolkit.telemetry.archive.enabled': false,
  'app.update.enabled': false, 'app.update.auto': false, 'app.normandy.enabled': false, 'app.shield.optoutstudies.enabled': false,
  'extensions.update.enabled': false, 'extensions.getAddons.cache.enabled': false, 'browser.safebrowsing.malware.enabled': false,
  'browser.safebrowsing.phishing.enabled': false, 'browser.safebrowsing.downloads.enabled': false,
  'network.captive-portal-service.enabled': false, 'network.connectivity-service.enabled': false,
  'browser.newtabpage.activity-stream.feeds.telemetry': false, 'browser.newtabpage.activity-stream.telemetry': false,
  'browser.tabs.warnOnClose': false, 'browser.sessionstore.resume_from_crash': false, 'toolkit.startup.max_resumed_crashes': -1,
  'services.settings.server': 'http://127.0.0.1:9/dummy', 'dom.push.serverURL': '', 'browser.region.network.url': '',
  'media.gmp-manager.url': '', 'extensions.systemAddon.update.enabled': false, 'network.prefetch-next': false,
  'network.dns.disablePrefetch': true, 'network.predictor.enabled': false, 'browser.search.update': false,
  // nothing but the local server is reachable: every non-loopback request goes to a closed local port
  'network.proxy.type': 1, 'network.proxy.http': '127.0.0.1', 'network.proxy.http_port': 9,
  'network.proxy.ssl': '127.0.0.1', 'network.proxy.ssl_port': 9, 'network.proxy.no_proxies_on': '127.0.0.1',
  'network.proxy.allow_hijacking_localhost': false,
};
// NOTE: no JavaScript-engine, JIT, wasm or timer-precision pref is changed for either browser.

function browserSpec(name, url, profileDir) {
  if (name === 'chromium') {
    const bin = findChromium();
    const args = [
      '--headless=new', '--no-sandbox', `--user-data-dir=${profileDir}`,
      '--no-first-run', '--no-default-browser-check', '--disable-extensions', '--disable-sync', '--disable-default-apps',
      '--disable-background-networking', '--disable-component-update', '--disable-domain-reliability', '--metrics-recording-only',
      '--disable-background-timer-throttling', '--disable-renderer-backgrounding', '--disable-backgrounding-occluded-windows',
      // nothing but the local server is reachable
      '--no-proxy-server', '--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1',
      url,
    ];
    return { name, label: 'Chromium', bin, args, version: sh(bin, ['--version']) };
  }
  if (name === 'firefox') {
    const bin = process.env.FIREFOX_BIN || path.join(ROOT, 'third_party/firefox/firefox');
    if (!fs.existsSync(bin)) throw new Error('Firefox not found at ' + bin + ' (run bench/scripts/setup_web.sh)');
    const userJs = Object.entries(FIREFOX_PREFS).map(([k, v]) => `user_pref(${JSON.stringify(k)}, ${JSON.stringify(v)});`).join('\n') + '\n';
    fs.writeFileSync(path.join(profileDir, 'user.js'), userJs);
    const ini = (() => { try { return fs.readFileSync(path.join(path.dirname(bin), 'application.ini'), 'utf8'); } catch { return ''; } })();
    return {
      name, label: 'Firefox', bin, args: ['--headless', '--no-remote', '--profile', profileDir, url],
      version: sh(bin, ['--version'], { env: { ...process.env, HOME: profileDir } }),
      buildId: (ini.match(/^BuildID=(.*)$/m) || [])[1] || null, sourceStamp: (ini.match(/^SourceStamp=(.*)$/m) || [])[1] || null,
      prefs: FIREFOX_PREFS,
    };
  }
  if (name === 'webkitgtk') {
    // WebKitGTK's MiniBrowser (apt: libwebkit2gtk-4.1-0) has no headless mode; it runs under Xvfb.
    const bin = process.env.WEBKITGTK_BIN || ['/usr/lib/x86_64-linux-gnu/webkit2gtk-4.1/MiniBrowser', '/usr/lib/x86_64-linux-gnu/webkitgtk-6.0/MiniBrowser'].find((p) => fs.existsSync(p));
    if (!bin) throw new Error('WebKitGTK MiniBrowser not installed (see bench/web/TOOLCHAIN.md)');
    const pkg = sh('sh', ['-c', "dpkg-query -W -f='${Package} ${Version}; ' libwebkit2gtk-4.1-0 libjavascriptcoregtk-4.1-0 libwebkitgtk-6.0-4 libjavascriptcoregtk-6.0-1 xvfb 2>/dev/null || true"]);
    const ver = (pkg && (pkg.match(/libwebkit\S* (\d+\.\d+\.\d+)/) || [])[1]) || 'unknown';
    return {
      name, label: `WebKitGTK ${ver} (JavaScriptCore) — NOT Safari`, bin: 'xvfb-run',
      // nothing but the local server is reachable: every other host goes to a closed local port
      args: ['-a', '--server-args=-screen 0 1280x800x24 -nolisten tcp', bin, '--private', '--proxy=http://127.0.0.1:9', '--ignore-host=127.0.0.1', url],
      realBin: bin, version: `WebKitGTK ${ver} (${pkg})`,
      note: 'WebKitGTK MiniBrowser (GTK3 port, Ubuntu package) under Xvfb. JavaScriptCore is the engine family Safari uses, but this is a different port, build and platform: these are NOT Safari numbers.',
    };
  }
  throw new Error('unknown browser ' + name);
}

// ---------------------------------------------------------------- server
const MIME = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.mjs': 'text/javascript; charset=utf-8', '.json': 'application/json', '.wasm': 'application/wasm', '.sol': 'text/plain' };
const STATIC_ROOTS = ['index.html', 'main.js', 'worker.js', 'lib/', 'adapters/', 'wasm/', 'dist/'];

function startServer(config, token, onProgress, onResult) {
  const headers = (type) => ({
    'Content-Type': type, 'Cache-Control': 'no-store',
    // cross-origin isolation: SharedArrayBuffer for the watchdog heartbeat and full-resolution timers
    'Cross-Origin-Opener-Policy': 'same-origin', 'Cross-Origin-Embedder-Policy': 'require-corp', 'Cross-Origin-Resource-Policy': 'same-origin',
    // page and workers may only talk to this server
    'Content-Security-Policy': "default-src 'self'; script-src 'self' 'wasm-unsafe-eval' 'unsafe-eval'; connect-src 'self'; worker-src 'self'; style-src 'self' 'unsafe-inline'",
  });
  const server = http.createServer((req, res) => {
    const u = new URL(req.url, 'http://127.0.0.1');
    const send = (code, type, body) => { res.writeHead(code, headers(type)); res.end(body); };
    try {
      if (req.method === 'POST') {
        if (u.searchParams.get('token') !== token) return send(403, 'text/plain', 'bad token');
        const chunks = [];
        req.on('data', (c) => chunks.push(c));
        req.on('end', () => {
          const body = Buffer.concat(chunks).toString('utf8');
          send(200, 'text/plain', 'ok');
          if (u.pathname === '/progress') onProgress(body);
          else if (u.pathname === '/result') onResult(body);
        });
        return;
      }
      let p = decodeURIComponent(u.pathname);
      if (p === '/') p = '/index.html';
      if (p === '/config.json') return send(200, MIME['.json'], JSON.stringify(config));
      if (p === '/own/engine.mjs') {
        // baseline/engine.js unmodified + one export line, so it can be imported as an ES module
        const src = fs.readFileSync(path.join(ROOT, 'baseline/engine.js'), 'utf8');
        return send(200, MIME['.mjs'], src + '\nexport default SudokuEngine;\n');
      }
      if (p.startsWith('/data/')) {
        const all = loadPuzzles(p.slice(6));
        const n = Math.min(all.length, Math.max(1, Number(u.searchParams.get('n')) || all.length));
        const buf = Buffer.from(all.slice(0, n).join(''), 'latin1');
        res.writeHead(200, { ...headers('application/octet-stream'), 'X-Total-Puzzles': String(all.length), 'Access-Control-Expose-Headers': 'X-Total-Puzzles' });
        return res.end(buf);
      }
      if (p.startsWith('/ref/')) {
        const all = loadRef(p.slice(5));
        const n = Math.min(all.length, Math.max(1, Number(u.searchParams.get('n')) || all.length));
        return send(200, 'text/plain', all.slice(0, n).join('\n') + '\n');
      }
      const rel = path.posix.normalize(p).replace(/^\/+/, '');
      if (rel.includes('..') || !STATIC_ROOTS.some((r) => (r.endsWith('/') ? rel.startsWith(r) : rel === r))) return send(404, 'text/plain', 'not found');
      const file = path.join(HERE, rel);
      if (!fs.existsSync(file) || !fs.statSync(file).isFile()) return send(404, 'text/plain', 'not found');
      return send(200, MIME[path.extname(file)] || 'application/octet-stream', fs.readFileSync(file));
    } catch (e) {
      return send(500, 'text/plain', String(e.message));
    }
  });
  return new Promise((resolve) => server.listen(0, '127.0.0.1', () => resolve(server)));
}

// ---------------------------------------------------------------- main
async function main() {
  const a = parseArgs(process.argv.slice(2));
  const browser = a.browser;
  if (!browser) throw new Error('--browser chromium|firefox|webkitgtk is required');
  const { ADAPTERS } = await import('./adapters/index.js');
  let solvers;
  const sel = a.solvers || 'default';
  if (sel === 'default') solvers = ADAPTERS.filter((x) => x.default).map((x) => x.id);
  else if (sel === 'all') solvers = ADAPTERS.map((x) => x.id);
  else solvers = list(sel).flatMap((s) => (s.startsWith('group:') ? ADAPTERS.filter((x) => x.group === s.slice(6) && x.default).map((x) => x.id) : [s]));
  const config = {
    datasets: a.datasets ? list(a.datasets) : DEFAULT_DATASETS,
    nList: list(a.n || '10000,1000,100').map(Number),
    allNSolvers: list(a['all-n-solvers'] ?? 'engine-js'),
    warmup: Number(a.warmup ?? 10), passes: Number(a.passes ?? 20),
    solvers, limits: list(a.limits || '1,2').map(Number), boundaries: list(a.boundaries || 'api,native,batch'),
    minPassMs: Number(a['min-pass-ms'] ?? 50), minWarmupMs: Number(a['min-warmup-ms'] ?? 2000), maxWarmupMs: Number(a['max-warmup-ms'] ?? 15000),
    passBudgetMs: Number(a['pass-budget-ms'] ?? 20000),
    cellBudgetMs: Number(a['cell-budget-ms'] ?? 30000), initBudgetMs: 30000, probeMs: 250, pauseMs: 5, settleMs: 50,
    // --units solver:limit,...  explicit work list (default: every solver x limit);  --hold-budget-s: the page
    // stops starting new units when the next one might not finish within this many seconds (lock etiquette)
    units: a['units-file'] ? JSON.parse(fs.readFileSync(a['units-file'], 'utf8'))
      : a.units ? list(a.units).map((u) => ({ solver: u.slice(0, u.lastIndexOf(':')), limit: Number(u.slice(u.lastIndexOf(':') + 1)) })) : null,
    holdBudgetMs: a['hold-budget-s'] ? Number(a['hold-budget-s']) * 1000 : 0,
    // --prune-failed: do not run a solver on later datasets of the plan after it failed on an earlier one
    // (recorded as status 'not_run' with the reason). failedSolvers carries failures of earlier holds.
    pruneFailed: !!a['prune-failed'], failedSolvers: {},
    // --round r (default 0): the same cells measured again in another browser session; rounds are kept side
    // by side in the result file (a cell of round r replaces only an earlier cell of the same round)
    round: Number(a.round || 0),
  };
  if (config.units) config.solvers = [...new Set(config.units.map((u) => u.solver))];
  if (config.warmup < 1) throw new Error('--warmup must be >= 1');
  for (const d of config.datasets) { loadPuzzles(d); loadRef(d); }
  const outFile = path.resolve(a.out || path.join(ROOT, 'bench/results/raw', `web_${browser}.json`));
  if (config.pruneFailed && a.merge && fs.existsSync(outFile)) {
    // failures recorded by earlier holds, in plan order of the datasets
    const old = JSON.parse(fs.readFileSync(outFile, 'utf8'));
    const mine = new Set(config.solvers);
    for (const d of config.datasets) {
      const bySolver = new Map();
      for (const r of old.results) if (r.dataset === d && mine.has(r.solver) && r.status !== 'not_run') { if (!bySolver.has(r.solver)) bySolver.set(r.solver, []); bySolver.get(r.solver).push(r); }
      for (const [solver, rs] of bySolver) {
        if (config.failedSolvers[solver]) continue;
        // judged per mode, like the page does: a mode with no valid timing and a wrong/error/DNF, or limit=1 too slow at every n
        for (const mode of ['limit1', 'limit2']) {
          const m = rs.filter((r) => r.mode === mode);
          if (!m.length || m.some((r) => r.status === 'ok')) continue;
          const b = m.find((r) => ['wrong', 'error', 'DNF'].includes(r.status));
          if (b) { config.failedSolvers[solver] = `${b.status === 'wrong' ? 'wrong answer' : b.status} on ${d} (limit=${b.limit}, n=${b.n})`; break; }
          if (mode === 'limit1') { config.failedSolvers[solver] = `too slow at every n on ${d} (limit=1, n=${[...new Set(m.map((r) => r.n))].join('/')})`; break; }
        }
      }
    }
  }

  const token = crypto.randomBytes(16).toString('hex');
  const profileDir = fs.mkdtempSync(path.join(os.tmpdir(), `sudoku-bench-${browser}-`));
  let resolveResult;
  const resultPromise = new Promise((r) => { resolveResult = r; });
  const t0 = Date.now();
  const server = await startServer(config, token,
    (line) => console.error(`[${((Date.now() - t0) / 1000).toFixed(0).padStart(5)}s] ${line}`),
    (body) => resolveResult(body));
  const port = server.address().port;
  const url = `http://127.0.0.1:${port}/index.html?token=${token}`;
  const spec = browserSpec(browser, url, profileDir);
  const host0 = hostInfo();
  if (host0.cpusAllowedList !== '3') console.error(`WARNING: CPU affinity is "${host0.cpusAllowedList}", expected "3" (run under: flock /tmp/sudoku-bench.lock taskset -c 3)`);
  console.error(`launching ${spec.label}: ${spec.bin} ${spec.args.map((x) => (x === url ? '<url>' : x)).join(' ')}`);
  const logFile = path.join(profileDir, 'browser.log');
  const logFd = fs.openSync(logFile, 'w');
  // throwaway HOME / XDG dirs: the browser cannot read or write the real user profile
  const env = { ...process.env, HOME: profileDir, XDG_CONFIG_HOME: path.join(profileDir, 'xdg-config'), XDG_CACHE_HOME: path.join(profileDir, 'xdg-cache'), XDG_DATA_HOME: path.join(profileDir, 'xdg-data'), MOZ_CRASHREPORTER_DISABLE: '1' };
  if (browser === 'firefox') env.MOZ_HEADLESS = '1';
  for (const k of ['HTTPS_PROXY', 'https_proxy', 'HTTP_PROXY', 'http_proxy', 'ALL_PROXY', 'all_proxy']) delete env[k];
  const child = spawn(spec.bin, spec.args, { detached: true, stdio: ['ignore', logFd, logFd], env });
  const exited = new Promise((r) => child.on('exit', (code, sig) => r(`browser exited early (code ${code}, signal ${sig})`)));
  // SIGTERM, then SIGKILL for whatever is left of the process group as soon as the browser is gone (or after 1 s)
  const kill = async () => {
    try { process.kill(-child.pid, 'SIGTERM'); } catch {}
    await Promise.race([exited, new Promise((r) => setTimeout(r, 1000))]);
    try { process.kill(-child.pid, 'SIGKILL'); } catch {}
  };
  const timeoutMs = a['timeout-s'] ? Number(a['timeout-s']) * 1000 : Number(a['timeout-min'] ?? 240) * 60000;
  const timeout = new Promise((r) => setTimeout(() => r('driver timeout'), timeoutMs));
  for (const sig of ['SIGINT', 'SIGTERM', 'SIGHUP']) process.on(sig, () => { try { process.kill(-child.pid, 'SIGKILL'); } catch {} fs.rmSync(profileDir, { recursive: true, force: true }); process.exit(130); });
  const outcome = await Promise.race([resultPromise.then((b) => ({ body: b })), exited.then((m) => ({ error: m })), timeout.then((m) => ({ error: m }))]);
  await kill();
  server.close();
  if (outcome.error) {
    console.error('FAILED: ' + outcome.error);
    try { console.error(fs.readFileSync(logFile, 'utf8').split('\n').slice(-30).join('\n')); } catch {}
    fs.rmSync(profileDir, { recursive: true, force: true });
    process.exit(1);
  }
  fs.rmSync(profileDir, { recursive: true, force: true });
  const page = JSON.parse(outcome.body);
  if (page.fatal) { console.error('page failed: ' + page.fatal); process.exit(1); }

  const run = {
    startedAt: new Date(t0).toISOString(), finishedAt: new Date().toISOString(), wallSeconds: (Date.now() - t0) / 1000,
    argv: process.argv.slice(2), config, pageEnv: page.env, unknownSolvers: page.unknownSolvers,
    hostAtStart: host0, loadavgAtEnd: os.loadavg(),
    // snapshot per run: a merged file can hold runs made with different harness / adapter / wasm versions
    project: projectInfo(),
  };
  const browserInfo = {
    name: browser, label: spec.label, version: spec.version, binary: spec.realBin || spec.bin, binarySha256: sha256Cached(spec.realBin || spec.bin),
    launchArgs: spec.args.map((x) => (x === url ? '<url>' : x.replace(profileDir, '<tmp profile>'))),
    buildId: spec.buildId ?? null, sourceStamp: spec.sourceStamp ?? null, prefs: spec.prefs ?? null, note: spec.note ?? null,
    userAgent: page.env.userAgent, crossOriginIsolated: page.env.crossOriginIsolated, hardwareConcurrency: page.env.hardwareConcurrency,
    envOverrides: 'HOME and XDG_* point at a throwaway directory; proxy variables removed',
    driver: 'none (binary launched directly; page POSTs results to the local server, which kills the browser)',
  };
  let doc = { schema: 1, kind: 'sudoku-web-bench', browser: browserInfo, host: host0, project: projectInfo(), runs: [], results: [] };
  if (a.merge && fs.existsSync(outFile)) {
    const old = JSON.parse(fs.readFileSync(outFile, 'utf8'));
    if (old.browser.version !== browserInfo.version || old.browser.userAgent !== browserInfo.userAgent) throw new Error('--merge: existing file is from a different browser build');
    doc = { ...old, project: projectInfo() };
  }
  const runIndex = doc.runs.length;
  run.truncatedByHoldBudget = page.truncated === true;
  run.unitsCompleted = (page.completedUnits || []).length;
  doc.runs.push(run);
  // which units (solver|dataset|mode|plan) are done: lets run_matrix.mjs resume instead of redoing work
  doc.unitsDone = doc.unitsDone || {};
  for (const k of page.completedUnits || []) doc.unitsDone[k] = runIndex;
  const key = (r) => [r.solver, r.dataset, r.mode, r.boundary, r.n, r.round || 0].join('|');
  const fresh = new Map(page.results.map((r) => [key({ ...r, round: config.round }), { ...r, round: config.round, run: runIndex, date: run.startedAt }]));
  doc.results = doc.results.filter((r) => !fresh.has(key(r))).concat([...fresh.values()]);
  fs.mkdirSync(path.dirname(outFile), { recursive: true });
  fs.writeFileSync(outFile, JSON.stringify(doc, null, 1));
  const counts = {};
  for (const r of page.results) counts[r.status] = (counts[r.status] || 0) + 1;
  console.error(`wrote ${outFile}: ${page.results.length} cells this run ${JSON.stringify(counts)}; ${run.unitsCompleted} units${run.truncatedByHoldBudget ? ' (hold budget reached, more pending)' : ''}; crossOriginIsolated=${page.env.crossOriginIsolated}; ${run.wallSeconds.toFixed(0)} s`);
  process.exit(0); // pending kill/timeout timers must not keep the process (and the bench lock) alive
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch((e) => { console.error(e.stack || String(e)); process.exit(1); });
}
