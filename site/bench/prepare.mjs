// Turns test photos into exactly what the site would send to be read: every photo goes
// through src/photo.ts (find the grid, straighten, label) in headless Chromium.
//
//   node bench/prepare.mjs <dataset folder> <out folder>
//
// <dataset folder> is a checkout of github.com/wichtounet/sudoku_dataset (200 phone photos of
// newspaper Sudoku with their digits; no licence stated, so it is fetched for local runs
// and never committed). Photos: the 40 of its official test split (printed digits only)
// and the 5 hand-filled ones that have labels. Writes <name>.jpg and cases.json (truth as
// 81 characters, 0 = empty, in the upright orientation of the puzzle).
import { createRequire } from 'node:module';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { join, basename } from 'node:path';
import { createServer } from 'vite';

const [, , dataset, out] = process.argv;
if (!dataset || !out) throw new Error('usage: node bench/prepare.mjs <dataset folder> <out folder>');
const { chromium } = createRequire(import.meta.url)('playwright');

const split = (await readFile(join(dataset, 'datasets/v2_test.desc'), 'utf8')).split('\n').map((l) => l.trim()).filter(Boolean);
const filled = ['mixed_incomplete/image1002.jpg', ...[2002, 2003, 2004, 2005].map((n) => `mixed_natural/image${n}.jpg`)];
const photos = [...split.map((p) => ({ path: p, set: 'printed' })), ...filled.map((p) => ({ path: p, set: 'filled' }))];

const server = await createServer({ root: new URL('..', import.meta.url).pathname, logLevel: 'error', server: { port: 0 } });
await server.listen();
const url = server.resolvedUrls.local[0];
const browser = await chromium.launch();
const page = await browser.newPage();
await page.goto(url + 'privacy.html');
await mkdir(out, { recursive: true });

const cases = [];
for (const { path, set } of photos) {
  const dat = (await readFile(join(dataset, path.replace(/\.jpg$/, '.dat')), 'latin1')).split('\n');
  const truth = dat.slice(2).join(' ').replace(/[^0-9]/g, '');
  if (truth.length !== 81) throw new Error(`${path}: ${truth.length} digits in its label file`);
  const b64 = (await readFile(join(dataset, path))).toString('base64');
  const r = await page.evaluate(async (b64) => {
    const { prepare } = await import('/src/photo.ts');
    const blob = await (await fetch('data:image/jpeg;base64,' + b64)).blob();
    const { blob: sent, straightened } = await prepare(blob);
    const bytes = new Uint8Array(await sent.arrayBuffer());
    let s = '';
    for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
    return { jpeg: btoa(s), straightened };
  }, b64);
  const name = basename(path, '.jpg');
  await writeFile(join(out, name + '.jpg'), Buffer.from(r.jpeg, 'base64'));
  cases.push({ name, set, camera: dat[0].trim(), size: dat[1].trim(), straightened: r.straightened, truth });
}
await writeFile(join(out, 'cases.json'), JSON.stringify(cases, null, 1));
console.log(`${cases.length} photos, grid found and straightened in ${cases.filter((c) => c.straightened).length}`);
await browser.close();
await server.close();
