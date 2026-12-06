// Runs the site's own function (POST of api/read.ts) on a folder of test pictures, with the
// real provider, and reports what a visitor would have got: a grid or an error, how long it
// took, how many reader calls it made and what they cost.
//
//   OPENAI_API_KEY=... node bench/function.mjs <folder with cases.json> <out.jsonl> [sets=a,b]
//
// The folder is one of bench/routes.mjs. Every picture is sent once, as the file is, from an
// address of its own so that the function's limit per visitor does not apply. Pictures
// already in the output file are skipped, so a file that holds every picture is only
// scored, and one that holds several rounds is scored as a whole. With READ_MODELS set,
// those readers are used. <folder> may also be a cases.json alone, for scoring.
import { AsyncLocalStorage } from 'node:async_hooks';
import { existsSync } from 'node:fs';
import { appendFile, readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { POST } from '../api/read.ts';
import { digits, fit } from './board.mjs';
import { PRICE, lines, mean, quantile } from './stats.mjs';

const [, , folder, out, sets] = process.argv;
if (!folder || !out) throw new Error('see the head of this file for usage');
const only = sets?.replace('sets=', '').split(',');
const cases = JSON.parse(await readFile(folder.endsWith('.json') ? folder : join(folder, 'cases.json'), 'utf8')).filter((c) => !only || only.includes(c.set));

// Every call the function makes to the provider is noted against the picture it belongs to.
const picture = new AsyncLocalStorage();
const provider = globalThis.fetch;
globalThis.fetch = async (url, options) => {
  const started = performance.now();
  const response = await provider(url, options);
  const sent = JSON.parse(options.body);
  const usage = response.ok ? (await response.clone().json()).usage : null;
  picture.getStore()?.push({ model: sent.model, effort: sent.reasoning?.effort, status: response.status, seconds: +((performance.now() - started) / 1000).toFixed(2), input_tokens: usage?.input_tokens, output_tokens: usage?.output_tokens });
  return response;
};

const done = new Set(existsSync(out) ? (await lines(out, readFile)).map((r) => r.case) : []);
const todo = cases.filter((c) => !done.has(c.name));
if (todo.length && !process.env.OPENAI_API_KEY) throw new Error('OPENAI_API_KEY is not set');
let n = 0;
await Promise.all(
  [...Array(6)].map(async () => {
    for (let c; (c = todo.shift()); ) {
      const calls = [];
      const image = (await readFile(join(folder, c.name + '.jpg'))).toString('base64');
      const request = new Request('https://site.test/api/read', {
        method: 'POST',
        headers: { 'content-type': 'application/json', host: 'site.test', 'x-forwarded-for': `10.${n >> 16}.${(n >> 8) & 255}.${n++ & 255}` },
        body: JSON.stringify({ image, mediaType: 'image/jpeg' }),
      });
      const started = performance.now();
      const response = await picture.run(calls, () => POST(request));
      const seconds = +((performance.now() - started) / 1000).toFixed(2);
      await appendFile(out, JSON.stringify({ case: c.name, date: new Date().toISOString(), status: response.status, seconds, calls, answer: await response.json() }) + '\n');
    }
  }),
);

const EXPECT = { whole: 'a grid', inject: 'a grid', part: 'not_whole', blur: 'unreadable', photo: 'not_sudoku', drawn: 'not_sudoku', decoy: 'not_sudoku' };
const usd = (r) => r.calls.reduce((s, k) => s + ((k.input_tokens ?? 0) * PRICE[k.model][0] + (k.output_tokens ?? 0) * PRICE[k.model][1]) / 1e6, 0);
const rows = (await lines(out, readFile)).filter((r) => cases.some((c) => c.name === r.case));
const by = new Map(cases.map((c) => [c.name, c]));
console.log('| set | pictures | expected | as expected | grid with all 81 right | grid with a wrong square | another error | one call | two calls | median s | 90% within s | USD per 1,000 |');
console.log('|---|--:|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|');
const slips = [];
for (const set of Object.keys(EXPECT)) {
  const rs = rows.filter((r) => by.get(r.case).set === set);
  if (!rs.length) continue;
  let expected = 0, right = 0, wrong = 0, other = 0;
  for (const r of rs) {
    const c = by.get(r.case);
    const got = r.status === 200 ? 'a grid' : r.answer.error;
    const all = r.status === 200 && c.truth ? fit(digits(r.answer), c.truth).right === 81 : false;
    if (r.status === 200) all ? right++ : wrong++;
    else if (got !== EXPECT[set]) other++;
    const ok = EXPECT[set] === 'a grid' ? all : got === EXPECT[set];
    if (ok) expected++;
    else slips.push(`- ${r.case}: ${got}${r.status === 200 && c.truth ? ` with ${81 - fit(digits(r.answer), c.truth).right} wrong, ${r.answer.unsure.length} flagged` : ''}, after ${r.calls.map((k) => k.model).join(' then ')}`);
  }
  console.log(`| ${set} | ${rs.length} | ${EXPECT[set]} | ${expected} | ${right} | ${wrong} | ${other} | ${rs.filter((r) => r.calls.length === 1).length} | ${rs.filter((r) => r.calls.length === 2).length} | ${quantile(rs.map((r) => r.seconds), 0.5).toFixed(1)} | ${quantile(rs.map((r) => r.seconds), 0.9).toFixed(1)} | ${(mean(rs.map(usd)) * 1000).toFixed(2)} |`);
}
console.log('\nPictures that did not come out as expected:\n\n' + (slips.join('\n') || '- none'));
console.log(`\n${rows.length} pictures, ${rows.reduce((s, r) => s + r.calls.length, 0)} reader calls, ${rows.reduce((s, r) => s + usd(r), 0).toFixed(2)} dollars at list prices.`);
