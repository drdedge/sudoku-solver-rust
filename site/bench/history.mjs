// What it costs to let the provider keep the history of a puzzle: the photo is read with the
// response stored, then a hint is asked for as a second turn that points at the first
// (previous_response_id), and the stored responses are deleted again.
//
//   OPENAI_API_KEY=... node bench/history.mjs <folder with cases.json> <out.jsonl> <model:effort> [photos, default 10]
//
// For comparison the same hint is asked for without history, from the grid as text. Each
// line of the output is one photo: tokens, cached tokens and seconds of the three calls.
import { appendFile, readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { GRID_SCHEMA, PROMPT } from '../api/read.ts';
import { GUIDE_PROMPT, GUIDE_SCHEMA } from './guide.mjs';

const [, , source, out, setting, n = '10'] = process.argv;
const key = process.env.OPENAI_API_KEY;
if (!key || !out || !setting) throw new Error('see the head of this file for usage');
const [model, effort] = setting.split(':');
const api = async (path, body, method = 'POST') => {
  const t = performance.now();
  const r = await fetch('https://api.openai.com/v1/' + path, { method, headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' }, body: body && JSON.stringify({ model, reasoning: { effort }, max_output_tokens: 16000, ...body }) });
  const j = await r.json();
  if (!r.ok) throw new Error(`${path}: ${r.status} ${j.error?.message}`);
  const text = (j.output ?? []).flatMap((o) => (o.type === 'message' ? o.content : [])).find((c) => c.type === 'output_text')?.text;
  return { id: j.id, answer: text && JSON.parse(text), seconds: +((performance.now() - t) / 1000).toFixed(2), input_tokens: j.usage?.input_tokens, cached_tokens: j.usage?.input_tokens_details?.cached_tokens, output_tokens: j.usage?.output_tokens };
};
const format = (name, schema) => ({ format: { type: 'json_schema', name, schema, strict: true } });
const ASK = 'The person is stuck on this puzzle and asks for help. ' + GUIDE_PROMPT.split('\n').slice(2).join('\n');

const cases = JSON.parse(await readFile(join(source, 'cases.json'), 'utf8')).filter((c) => c.set === 'whole' && c.truth.includes('0')).slice(0, +n);
for (const c of cases) {
  const image = 'data:image/jpeg;base64,' + (await readFile(join(source, c.name + '.jpg'))).toString('base64');
  const read = await api('responses', { store: true, instructions: PROMPT, input: [{ role: 'user', content: [{ type: 'input_image', image_url: image, detail: 'high' }, { type: 'input_text', text: 'Here is the photo.' }] }], text: format('answer', GRID_SCHEMA) });
  const again = await api('responses', { store: true, previous_response_id: read.id, instructions: PROMPT, input: [{ role: 'user', content: [{ type: 'input_text', text: ASK }] }], text: format('move', GUIDE_SCHEMA) });
  const grid = (read.answer?.rows ?? []).map((r) => r.split(/\s+/).map((t) => (/^[GH]/.test(t) ? t[1] : '.')).join('')).join('\n');
  const fresh = await api('responses', { store: false, instructions: GUIDE_PROMPT, input: [{ role: 'user', content: [{ type: 'input_text', text: grid }] }], text: format('move', GUIDE_SCHEMA) });
  for (const id of [read.id, again.id]) await api('responses/' + id, null, 'DELETE');
  await appendFile(out, JSON.stringify({ case: c.name, model, effort, date: new Date().toISOString(), read, with_history: again, without_history: fresh }) + '\n');
}
console.log(`${cases.length} photos`);
