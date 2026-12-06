// Times the WebAssembly build of Tesseract (tesseract.js), which is what a browser would
// run, on the straightened photos of bench/prepare.mjs. The method is the "glyph" row of
// bench/local_ocr.py: a square with ink in its middle is cut to its inner 70%, made black
// and white, reduced to the ink shapes that reach its middle, centred on white and read as
// one character out of 123456789. Scoring is that of bench/score.mjs.
//
//   npm install --prefix <folder> tesseract.js @tesseract.js-data/eng sharp   # not in package.json
//   cd <folder> && node <site>/bench/local_ocr.mjs <prepared folder> [<out.jsonl>] [<folder with eng.traineddata>]
//
// The three packages are looked up from the folder the command is run in. Without the last
// argument the language data is `4.0.0_best_int` of @tesseract.js-data/eng; with it, an
// unpacked eng.traineddata, for example the one of the tesseract-ocr-eng package in
// /usr/share/tesseract-ocr/5/tessdata, so that only the engine differs from local_ocr.py.
// Seconds are per photo in one worker that is already started, from opening the JPEG to 81
// answers; the start of the worker is printed apart.
import { createRequire } from 'node:module';
import { readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { fit, rotate } from './board.mjs';

const [, , folder, outFile, dataFolder] = process.argv;
if (!folder) throw new Error('usage: node bench/local_ocr.mjs <prepared folder> [<out.jsonl>] [<folder with eng.traineddata>]');
const require = createRequire(join(process.cwd(), 'package.json'));
const sharp = require('sharp');
const { createWorker, OEM, PSM } = require('tesseract.js');

const M = 56, CELL = 128;

/** The grid of a straightened photo as grey levels, 1152 x 1152, without the margin. */
async function gridOf(name) {
  const { data, info } = await sharp(join(folder, name + '.jpg')).removeAlpha().raw().toBuffer({ resolveWithObject: true });
  const N = 9 * CELL, grey = new Uint8Array(N * N);
  for (let y = 0; y < N; y++) {
    for (let x = 0; x < N; x++) {
      const k = ((y + M) * info.width + x + M) * info.channels;
      grey[y * N + x] = (19595 * data[k] + 38470 * data[k + 1] + 7471 * data[k + 2] + 32768) >> 16;
    }
  }
  return grey;
}

/** The middle `share` of square i, and which of its pixels are ink (darker than 78% of the paper, its 80th percentile). */
function square(grid, i, share) {
  const m = Math.round((CELL * (1 - share)) / 2), w = CELL - 2 * m, g = new Uint8Array(w * w);
  const y0 = Math.floor(i / 9) * CELL + m, x0 = (i % 9) * CELL + m;
  for (let y = 0; y < w; y++) for (let x = 0; x < w; x++) g[y * w + x] = grid[(y0 + y) * 9 * CELL + x0 + x];
  const sorted = [...g].sort((a, b) => a - b), at = 0.8 * (sorted.length - 1), lo = Math.floor(at);
  const paper = sorted[lo] + (sorted[Math.min(lo + 1, sorted.length - 1)] - sorted[lo]) * (at - lo);
  return { w, ink: g.map((v) => (v < paper * 0.78 ? 1 : 0)) };
}

/** The check of bench/straighten.mjs: more than 4% ink in the middle half of the square. */
const hasInk = (grid, i) => {
  const { ink } = square(grid, i, 0.5);
  return ink.reduce((a, b) => a + b, 0) / ink.length > 0.04;
};

/** The square as Tesseract gets it: a PNG of the ink shapes that reach its middle, 48 pixels high, 20 of white around. */
async function glyph(grid, i) {
  const { w, ink } = square(grid, i, 0.7);
  const label = new Int32Array(w * w), q = Math.floor(w / 4), keep = new Set();
  let id = 0;
  for (let p = 0; p < w * w; p++) {
    if (!ink[p] || label[p]) continue;
    label[p] = ++id;
    const stack = [p];
    while (stack.length) {
      const s = stack.pop(), x = s % w, y = (s / w) | 0;
      if (x >= q && x < w - q && y >= q && y < w - q) keep.add(id);
      for (const [nx, ny] of [[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]]) {
        const n = ny * w + nx;
        if (nx >= 0 && ny >= 0 && nx < w && ny < w && ink[n] && !label[n]) {
          label[n] = id;
          stack.push(n);
        }
      }
    }
  }
  let x0 = w, x1 = -1, y0 = w, y1 = -1;
  for (let p = 0; p < w * w; p++) {
    if (!keep.has(label[p])) continue;
    x0 = Math.min(x0, p % w), x1 = Math.max(x1, p % w), y0 = Math.min(y0, (p / w) | 0), y1 = Math.max(y1, (p / w) | 0);
  }
  if (x1 < 0) [x0, x1, y0, y1] = [0, w - 1, 0, w - 1];
  const bw = x1 - x0 + 1, bh = y1 - y0 + 1, cut = Buffer.alloc(bw * bh);
  for (let y = 0; y < bh; y++) for (let x = 0; x < bw; x++) cut[y * bw + x] = keep.has(label[(y0 + y) * w + x0 + x]) ? 0 : 255;
  return sharp(cut, { raw: { width: bw, height: bh, channels: 1 } })
    .resize(Math.max(1, Math.round((bw * 48) / bh)), 48, { fit: 'fill', kernel: 'lanczos3' })
    .extend({ top: 20, bottom: 20, left: 20, right: 20, background: '#fff' })
    .png()
    .toBuffer();
}

const cases = JSON.parse(await readFile(join(folder, 'cases.json'), 'utf8'));
const data = dataFolder ? { langPath: dataFolder, gzip: false } : { langPath: join(require.resolve('@tesseract.js-data/eng'), '..', '4.0.0_best_int'), gzip: true };
let started = performance.now();
const worker = await createWorker('eng', OEM.LSTM_ONLY, { ...data, cacheMethod: 'none' });
await worker.setParameters({ tessedit_pageseg_mode: PSM.SINGLE_CHAR, tessedit_char_whitelist: '123456789' });
console.log(`tesseract.js ${require('tesseract.js/package.json').version}, core ${require('tesseract.js-core/package.json').version}, data ${data.langPath}; worker started in ${((performance.now() - started) / 1000).toFixed(2)} s`);

const rows = [];
for (const c of cases) {
  started = performance.now();
  const grid = await gridOf(c.name);
  let read = '';
  const inked = [];
  for (let i = 0; i < 81; i++) {
    inked.push(hasInk(grid, i));
    read += inked[i] ? ((await worker.recognize(await glyph(grid, i))).data.text.match(/[1-9]/)?.[0] ?? '0') : '0';
  }
  const seconds = (performance.now() - started) / 1000;
  const best = fit(read, c.truth);
  let ink = 0; // as in bench/straighten.mjs: squares whose ink agrees with the label, best of four turns
  for (let k = 0, t = c.truth; k < 4; k++, t = rotate(t)) ink = Math.max(ink, [...t].filter((ch, i) => (ch !== '0') === inked[i]).length);
  const wrong = (test) => [...best.truth].filter((t, i) => test(t, read[i])).length;
  rows.push({
    candidate: 'tesseract.js, glyph', case: c.name, set: c.set, read, seconds: +seconds.toFixed(3), right: best.right, turn: best.turn, straightened_right: ink >= 77,
    empty_as_digit: wrong((t, r) => t === '0' && r !== '0'), digit_as_empty: wrong((t, r) => t !== '0' && r === '0'), digit_as_other: wrong((t, r) => t !== '0' && r !== '0' && t !== r),
  });
}
await worker.terminate();
if (outFile) await writeFile(outFile, rows.map((r) => JSON.stringify(r)).join('\n') + '\n');

const quantile = (a, q) => [...a].sort((x, y) => x - y)[Math.min(a.length - 1, Math.floor(q * a.length))];
const sum = (rs, key) => rs.reduce((a, r) => a + r[key], 0);
for (const [title, kept] of [['All photos', rows], ['Only the photos straightened right by the ink check', rows.filter((r) => r.straightened_right)]]) {
  console.log(`\n### ${title}\n`);
  console.log('| reader | photos | squares right | photos with all 81 right | empty read as a number | number read as empty | number read as another | median s | 90% within s |');
  console.log('|---|--:|--:|--:|--:|--:|--:|--:|--:|');
  for (const set of [...new Set(cases.map((c) => c.set)), 'all']) {
    const rs = kept.filter((r) => set === 'all' || r.set === set);
    if (!rs.length) continue;
    const s = rs.map((r) => r.seconds);
    console.log(`| ${rs[0].candidate} | ${set}, ${rs.length} | ${sum(rs, 'right')} of ${81 * rs.length} (${((100 * sum(rs, 'right')) / (81 * rs.length)).toFixed(2)}%) | ${rs.filter((r) => r.right === 81).length} | ` +
      `${sum(rs, 'empty_as_digit')} | ${sum(rs, 'digit_as_empty')} | ${sum(rs, 'digit_as_other')} | ${quantile(s, 0.5).toFixed(2)} | ${quantile(s, 0.9).toFixed(2)} |`);
  }
}
console.log('\nPhotos not read without error: ' + (rows.filter((r) => r.right < 81).map((r) => `${r.case} ${r.right}`).join(', ') || 'none'));
