// Copies a folder of test pictures with every picture shrunk so that its longer side is at
// most <max> pixels, to measure what picture size costs and what it does to reading.
//
//   node bench/resize.mjs <folder with cases.json> <out folder> <max> [sets=a,b]
import { createRequire } from 'node:module';
import { copyFile, mkdir, readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';

const [, , source, out, max, sets] = process.argv;
if (!source || !out || !(+max > 0)) throw new Error('usage: node bench/resize.mjs <folder> <out folder> <max> [sets=a,b]');
const only = sets?.replace('sets=', '').split(',');
const { chromium } = createRequire(import.meta.url)('playwright');
const browser = await chromium.launch();
const page = await browser.newPage();
await mkdir(out, { recursive: true });
const cases = JSON.parse(await readFile(join(source, 'cases.json'), 'utf8')).filter((c) => !only || only.includes(c.set));
for (const c of cases) {
  const jpeg = await page.evaluate(async ([url, max]) => {
    const bitmap = await createImageBitmap(await (await fetch(url)).blob());
    const k = Math.min(1, max / Math.max(bitmap.width, bitmap.height));
    if (k === 1) return null;
    const canvas = document.createElement('canvas');
    canvas.width = Math.round(bitmap.width * k);
    canvas.height = Math.round(bitmap.height * k);
    const ctx = canvas.getContext('2d');
    ctx.imageSmoothingQuality = 'high';
    ctx.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
    return canvas.toDataURL('image/jpeg', 0.9).split(',')[1];
  }, ['data:image/jpeg;base64,' + (await readFile(join(source, c.name + '.jpg'))).toString('base64'), +max]);
  if (jpeg) await writeFile(join(out, c.name + '.jpg'), Buffer.from(jpeg, 'base64'));
  else await copyFile(join(source, c.name + '.jpg'), join(out, c.name + '.jpg'));
}
await writeFile(join(out, 'cases.json'), JSON.stringify(cases, null, 1));
console.log(`${cases.length} pictures, longer side at most ${max}`);
await browser.close();
