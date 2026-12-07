// Turns test photos into what the site sent to be read until 2026-12-06: every photo goes
// through bench/straightening.ts (find the grid, straighten, label) in headless Chromium.
//
//   node bench/prepare.mjs <dataset folder> <out folder> [datasets/v2_train.desc]
//
// Photos: see bench/photos.mjs; with a third argument, the photos of that list of the
// dataset instead (the training photos of bench/local_ocr.py). Writes <name>.jpg and cases.json (truth as 81 characters,
// 0 = empty, in the upright orientation of the puzzle).
import { createRequire } from 'node:module';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { photos } from './photos.mjs';
import { createServer } from 'vite';

const [, , dataset, out, list] = process.argv;
if (!dataset || !out) throw new Error('usage: node bench/prepare.mjs <dataset folder> <out folder> [list file of the dataset]');
const { chromium } = createRequire(import.meta.url)('playwright');

const server = await createServer({ root: new URL('..', import.meta.url).pathname, logLevel: 'error', server: { port: 0 } });
await server.listen();
const url = server.resolvedUrls.local[0];
const browser = await chromium.launch();
const page = await browser.newPage();
await page.goto(url + 'privacy.html');
await mkdir(out, { recursive: true });

const cases = [];
for (const { name, set, camera, size, truth, file } of await photos(dataset, list)) {
  const b64 = (await readFile(file)).toString('base64');
  const r = await page.evaluate(async (b64) => {
    const { prepare } = await import('/bench/straightening.ts');
    const blob = await (await fetch('data:image/jpeg;base64,' + b64)).blob();
    const { blob: sent, straightened } = await prepare(blob);
    const bytes = new Uint8Array(await sent.arrayBuffer());
    let s = '';
    for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
    return { jpeg: btoa(s), straightened };
  }, b64);
  await writeFile(join(out, name + '.jpg'), Buffer.from(r.jpeg, 'base64'));
  cases.push({ name, set, camera, size, straightened: r.straightened, truth });
}
await writeFile(join(out, 'cases.json'), JSON.stringify(cases, null, 1));
console.log(`${cases.length} photos, grid found and straightened in ${cases.filter((c) => c.straightened).length}`);
await browser.close();
await server.close();
