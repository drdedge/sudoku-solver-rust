// Checks the site's own straightening (bench/straightening.ts) on every labelled photo of the dataset,
// without any model: after straightening, the squares that hold a number according to the
// label must be the squares with ink in their middle.
//
//   node bench/straighten.mjs <dataset folder>
//
// Prints, per photo, the share of the 81 squares whose ink agrees with the label (best of
// the four ways the photo can be turned), and counts the photos at 95% or more.
import { createRequire } from 'node:module';
import { readFile, readdir } from 'node:fs/promises';
import { join } from 'node:path';
import { createServer } from 'vite';
import { rotate } from './board.mjs';

const dataset = process.argv[2];
const { chromium } = createRequire(import.meta.url)('playwright');
const photos = [];
for (const dir of ['images', 'mixed_incomplete', 'mixed_natural']) {
  for (const f of (await readdir(join(dataset, dir))).filter((f) => f.endsWith('.dat')).sort()) photos.push(join(dir, f.replace('.dat', '.jpg')));
}
const server = await createServer({ root: new URL('..', import.meta.url).pathname, logLevel: 'error', server: { port: 0 } });
await server.listen();
const browser = await chromium.launch();
const page = await browser.newPage();
await page.goto(server.resolvedUrls.local[0] + 'privacy.html');

let good = 0, found = 0;
const bad = [];
for (const path of photos) {
  const truth = (await readFile(join(dataset, path.replace('.jpg', '.dat')), 'latin1')).split('\n').slice(2).join(' ').replace(/[^0-9]/g, '');
  if (truth.length !== 81) continue;
  const b64 = (await readFile(join(dataset, path))).toString('base64');
  const r = await page.evaluate(async (b64) => {
    const { prepare } = await import('/bench/straightening.ts');
    const { blob, straightened } = await prepare(await (await fetch('data:image/jpeg;base64,' + b64)).blob());
    if (!straightened) return { straightened, ink: null };
    const bitmap = await createImageBitmap(blob);
    const canvas = new OffscreenCanvas(bitmap.width, bitmap.height);
    const ctx = canvas.getContext('2d');
    ctx.drawImage(bitmap, 0, 0);
    const M = 56, N = bitmap.width - 2 * M, cell = N / 9, ink = [];
    for (let i = 0; i < 81; i++) {
      const x = Math.round(M + (i % 9) * cell + cell * 0.25), y = Math.round(M + Math.floor(i / 9) * cell + cell * 0.25), w = Math.round(cell * 0.5);
      const d = ctx.getImageData(x, y, w, w).data;
      const grey = [];
      for (let k = 0; k < d.length; k += 4) grey.push(d[k] * 0.299 + d[k + 1] * 0.587 + d[k + 2] * 0.114);
      const sorted = [...grey].sort((a, b) => a - b);
      const paper = sorted[Math.floor(sorted.length * 0.8)];
      ink.push(grey.filter((g) => g < paper * 0.78).length / grey.length);
    }
    return { straightened, ink };
  }, b64);
  if (!r.straightened) { bad.push(`${path}: no grid found`); continue; }
  found++;
  const read = r.ink.map((f) => (f > 0.04 ? 1 : 0));
  let best = 0;
  for (let k = 0, t = truth; k < 4; k++, t = rotate(t)) best = Math.max(best, [...t].filter((ch, i) => (ch !== '0') === !!read[i]).length);
  if (best >= 77) good++;
  else bad.push(`${path}: ${best} of 81 squares agree`);
}
console.log(`${photos.length} photos; a grid was found in ${found}; straightened correctly (95% of squares agree with the label) in ${good}`);
console.log(bad.join('\n'));
await browser.close();
await server.close();
