// Browser timing of wasm engine variants: the same loop as wb.mjs, run inside a headless browser page.
//   flock /tmp/sudoku-bench.lock taskset -c 3 node bw.mjs --browser chromium|firefox --jobs mt:1,mt:2 --solvers new1:apex,ship0:apex [--inv a]
// A local HTTP server (cross-origin isolated, so performance.now() is fine-grained) serves one page, the
// modules (<stem>.wasm next to this script) and the puzzle sets; the browser binary is started directly
// (the same binaries and switches as bench/web/run.mjs), the page POSTs its JSON lines back.
import http from 'node:http';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawn, execFileSync } from 'node:child_process';
const K = path.dirname(new URL(import.meta.url).pathname);
const D = '/home/user/sudoku-solver-rust/third_party/tdoku/data/';
const SETS = { mt: D + 'puzzles3_magictour_top1465', kag: D + 'puzzles0_kaggle', k17: D + 'puzzles2_17_clue', h1106: D + 'puzzles6_forum_hardest_1106', h1905: D + 'puzzles5_forum_hardest_1905_11+' };
const a = {};
for (let i = 2; i < process.argv.length; i++) { const k = process.argv[i].slice(2); const v = process.argv[i + 1]; if (v !== undefined && !v.startsWith('--')) { a[k] = v; i++; } else a[k] = true; }
const PAGE = `<!doctype html><meta charset="utf-8"><title>bw</title><script type="module">
const q = new URLSearchParams(location.search);
const jobs = q.get('jobs').split(','), specs = q.get('solvers').split(','), warm = +(q.get('warm') || 3), inv = q.get('inv') || '', warmms = +(q.get('warmms') || 0);
const out = [];
try {
  const mods = {};
  async function mod(stem) {
    if (mods[stem]) return mods[stem];
    const { instance } = await WebAssembly.instantiate(await (await fetch('/mod/' + stem + '.wasm')).arrayBuffer(), {});
    const ex = instance.exports, names = [], dec = new TextDecoder();
    for (let i = 0; i < ex.engine_count(); i++) names.push(dec.decode(new Uint8Array(ex.memory.buffer, ex.engine_name_ptr(i), ex.engine_name_len(i))));
    return (mods[stem] = { ex, names });
  }
  const enc = new TextEncoder();
  const solvers = [];
  for (const spec of specs) {
    const [stem, name] = spec.split(':');
    const m = await mod(stem);
    let id = m.names.indexOf(name);
    if (id < 0) {
      if (!m.ex.make_engine) throw new Error(spec + ': not in module');
      const ip = m.ex.in_ptr();
      new Uint8Array(m.ex.memory.buffer, ip, 81).set(enc.encode(name));
      id = m.ex.make_engine(name.length);
      if (id === 0xffffffff) throw new Error('unknown engine ' + spec);
    }
    solvers.push({ spec, ex: m.ex, id });
  }
  for (const job of jobs) {
    const [set, lim, pp] = job.split(':');
    const limit = +lim, passes = +(pp || 15);
    const text = await (await fetch('/set/' + set)).text();
    const lines = text.split('\\n').filter((l) => l.length >= 81 && l[0] !== '#').map((l) => l.slice(0, 81)).slice(0, 2000);
    const n = lines.length, puz = enc.encode(lines.join(''));
    // a pass = reps batches, at least about 30 ms, so that the page timer's resolution does not matter
    let reps = 1;
    const run = (s) => {
      const p = s.ex.batch_reserve(n);
      new Uint8Array(s.ex.memory.buffer).set(puz, p);
      const t = performance.now();
      let sum = 0;
      for (let r = 0; r < reps; r++) sum = s.ex.solve_batch(s.id, n, limit);
      return [(performance.now() - t) * 1000 / (n * reps), sum];
    };
    // first job of a page: keep all solvers busy for warmms, so that a browser that compiles the
    // optimised tier in the background (Firefox, on the one core we are pinned to) has finished
    if (job === jobs[0]) { const t0 = performance.now(); while (performance.now() - t0 < warmms) for (const s of solvers) run(s); }
    for (const s of solvers) { s.t = []; for (let w = 0; w < warm; w++) s.sum = run(s)[1]; }
    const one = run(solvers[0])[0] * n / 1000;
    reps = Math.max(1, Math.ceil(30 / one));
    for (const s of solvers) run(s);
    for (let p = 0; p < passes; p++) for (let k = 0; k < solvers.length; k++) { const s = solvers[(k + p) % solvers.length]; const [us, sum] = run(s); if (sum !== s.sum) throw new Error('unstable count'); s.t.push(us); }
    for (const s of solvers) { const v = s.t.slice().sort((x, y) => x - y); s.floor = v[0]; s.med = v[v.length >> 1]; }
    const base = solvers[0];
    for (const s of solvers) out.push({ inv, browser: q.get('browser'), set, n, limit, solver: s.spec, floor: +s.floor.toFixed(4), med: +s.med.toFixed(4), rfloor: +(s.floor / base.floor).toFixed(4), rmed: +(s.med / base.med).toFixed(4), nodes: null, sum: s.sum, passes, reps, isolated: self.crossOriginIsolated });
  }
} catch (e) { out.push({ error: String(e && e.stack || e) }); }
await fetch('/done', { method: 'POST', body: out.map((o) => JSON.stringify(o)).join('\\n') });
</script>`;
let finish;
const done = new Promise((r) => { finish = r; });
const server = http.createServer((req, res) => {
  const u = new URL(req.url, 'http://x');
  const h = { 'Cross-Origin-Opener-Policy': 'same-origin', 'Cross-Origin-Embedder-Policy': 'require-corp', 'Cache-Control': 'no-store' };
  if (u.pathname === '/') { res.writeHead(200, { ...h, 'Content-Type': 'text/html' }); res.end(PAGE); }
  else if (u.pathname.startsWith('/mod/')) { res.writeHead(200, { ...h, 'Content-Type': 'application/wasm' }); res.end(fs.readFileSync(path.join(K, path.basename(u.pathname)))); }
  else if (u.pathname.startsWith('/set/')) { const s = path.basename(u.pathname); res.writeHead(200, { ...h, 'Content-Type': 'text/plain' }); res.end(fs.readFileSync(SETS[s] || path.join(K, s + '.txt'), 'latin1').split('\n').filter((l) => l.length >= 81 && l[0] !== '#').slice(0, 2000).join('\n')); }
  else if (u.pathname === '/done') { let b = ''; req.on('data', (c) => { b += c; }); req.on('end', () => { res.writeHead(200, h); res.end('ok'); finish(b); }); }
  else { res.writeHead(404, h); res.end(); }
});
await new Promise((r) => server.listen(0, '127.0.0.1', r));
const url = `http://127.0.0.1:${server.address().port}/?browser=${a.browser}&inv=${a.inv || ''}&warmms=${a.warmms || 0}&jobs=${encodeURIComponent(a.jobs)}&solvers=${encodeURIComponent(a.solvers)}`;
const prof = fs.mkdtempSync(path.join(os.tmpdir(), 'bw-'));
let bin, args;
if (a.browser === 'chromium') {
  const base = '/opt/pw-browsers';
  for (const d of fs.readdirSync(base).filter((x) => /^chromium-\d+$/.test(x)).sort().reverse()) for (const rel of ['real/chrome-linux64/chrome', 'chrome-linux64/chrome', 'chrome-linux/chrome']) { const p = path.join(base, d, rel); if (!bin && fs.existsSync(p) && fs.readFileSync(p).subarray(0, 4).toString('latin1') === '\x7fELF') bin = p; }
  args = ['--headless=new', '--no-sandbox', `--user-data-dir=${prof}`, '--no-first-run', '--no-default-browser-check', '--disable-extensions', '--disable-sync', '--disable-default-apps', '--disable-background-networking', '--disable-component-update', '--disable-domain-reliability', '--metrics-recording-only', '--disable-background-timer-throttling', '--disable-renderer-backgrounding', '--disable-backgrounding-occluded-windows', '--no-proxy-server', '--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1', url];
} else {
  bin = '/home/user/sudoku-solver-rust/third_party/firefox/firefox';
  const prefs = { 'browser.shell.checkDefaultBrowser': false, 'browser.aboutwelcome.enabled': false, 'datareporting.policy.dataSubmissionEnabled': false, 'toolkit.telemetry.enabled': false, 'app.update.enabled': false, 'extensions.update.enabled': false, 'browser.tabs.warnOnClose': false, 'browser.sessionstore.resume_from_crash': false, 'network.proxy.type': 1, 'network.proxy.http': '127.0.0.1', 'network.proxy.http_port': 9, 'network.proxy.ssl': '127.0.0.1', 'network.proxy.ssl_port': 9, 'network.proxy.no_proxies_on': '127.0.0.1', 'network.proxy.allow_hijacking_localhost': false };
  fs.writeFileSync(path.join(prof, 'user.js'), Object.entries(prefs).map(([k, v]) => `user_pref(${JSON.stringify(k)}, ${JSON.stringify(v)});`).join('\n') + '\n');
  args = ['--headless', '--no-remote', '--profile', prof, url];
}
let version = '';
try { version = execFileSync(bin, ['--version'], { encoding: 'utf8', env: { ...process.env, HOME: prof }, stdio: ['ignore', 'pipe', 'ignore'] }).trim(); } catch {}
const t0 = Date.now();
const child = spawn(bin, args, { stdio: 'ignore', env: { ...process.env, HOME: prof } });
const timer = setTimeout(() => finish(JSON.stringify({ error: 'timeout' })), +(a.timeout || 75) * 1000);
const body = await done;
clearTimeout(timer);
child.kill('SIGKILL');
server.close();
try { fs.rmSync(prof, { recursive: true, force: true }); } catch {}
for (const l of body.split('\n')) if (l) console.log(l.replace(/^\{/, `{"host":${JSON.stringify(version)},`));
console.error(`${a.inv || ''} ${a.browser} ${a.jobs} wall ${((Date.now() - t0) / 1000).toFixed(1)} s`);
process.exit(0);
