#!/usr/bin/env node
// Collects the npm "Sudoku solver" candidate field: registry search + last-month download counts.
// Read-only HTTP GETs via curl (curl honours HTTPS_PROXY / CA env in this sandbox; Node's fetch does not).
// Never installs or executes any package. Output: bench/web/competitors_raw.json
import { execFileSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const out = path.resolve(here, '../web/competitors_raw.json');
const TERMS = ['sudoku', 'sudoku solver', 'sudoku-solver', 'sudoku wasm', 'tdoku', 'fast sudoku',
  'sudoku rust', 'sudoku dlx', 'sudoku webassembly', 'sudoku generator', 'keywords:sudoku'];
const get = (url) => JSON.parse(execFileSync('curl', ['-sS', '--fail', '--max-time', '60', url],
  { encoding: 'utf8', maxBuffer: 256 << 20 }));

const pkgs = new Map();
const perTerm = {};
for (const term of TERMS) {
  let from = 0, total = Infinity, got = 0;
  while (from < total && from < 1000) {
    const r = get(`https://registry.npmjs.org/-/v1/search?text=${encodeURIComponent(term)}&size=250&from=${from}`);
    total = r.total;
    if (!r.objects.length) break;
    for (const o of r.objects) {
      const p = o.package;
      got++;
      if (!pkgs.has(p.name)) pkgs.set(p.name, {
        name: p.name, version: p.version, description: p.description || '', keywords: p.keywords || [],
        date: p.date, links: p.links || {}, license: p.license ?? null, foundBy: [],
        searchDownloadsMonthly: o.downloads?.monthly ?? null,
      });
      pkgs.get(p.name).foundBy.push(term);
    }
    from += r.objects.length;
  }
  perTerm[term] = { total, fetched: got };
  console.error(`${term}: total=${total} fetched=${got} unique so far=${pkgs.size}`);
}

// keep packages that mention sudoku/tdoku in name, description or keywords
const rel = [...pkgs.values()].filter(p =>
  /sudoku|tdoku/i.test(p.name + ' ' + p.description + ' ' + p.keywords.join(' ')));
console.error(`relevant: ${rel.length} of ${pkgs.size}`);

// download counts: bulk endpoint for unscoped names (max 128 per call), single calls for scoped
const dl = {};
const unscoped = rel.filter(p => !p.name.startsWith('@')).map(p => p.name);
for (let i = 0; i < unscoped.length; i += 100) {
  const chunk = unscoped.slice(i, i + 100);
  const r = chunk.length === 1
    ? { [chunk[0]]: get(`https://api.npmjs.org/downloads/point/last-month/${chunk[0]}`) }
    : get(`https://api.npmjs.org/downloads/point/last-month/${chunk.join(',')}`);
  for (const [k, v] of Object.entries(r)) if (v) dl[k] = v;
}
for (const p of rel.filter(p => p.name.startsWith('@'))) {
  try { dl[p.name] = get(`https://api.npmjs.org/downloads/point/last-month/${p.name}`); }
  catch (e) { dl[p.name] = null; }
}
for (const p of rel) {
  const d = dl[p.name];
  p.downloadsLastMonth = d ? d.downloads : null;
  p.downloadsWindow = d ? `${d.start}..${d.end}` : null;
}
rel.sort((a, b) => (b.downloadsLastMonth ?? -1) - (a.downloadsLastMonth ?? -1));
writeFileSync(out, JSON.stringify({
  fetchedAt: new Date().toISOString(),
  sources: ['https://registry.npmjs.org/-/v1/search', 'https://api.npmjs.org/downloads/point/last-month/<pkg>'],
  terms: perTerm, uniquePackagesSeen: pkgs.size, relevant: rel.length, packages: rel,
}, null, 1));
console.error('wrote', out);
for (const p of rel.slice(0, 70))
  console.log(String(p.downloadsLastMonth).padStart(8), p.name.padEnd(40), p.version.padEnd(10), (p.description || '').slice(0, 90));
