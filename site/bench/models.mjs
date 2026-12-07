// Runs the benchmark cases against OpenAI models and appends one JSON line per call.
//
//   OPENAI_API_KEY=... node bench/models.mjs <task> <cases> <out.jsonl> [sets=a,b] gpt-6.2-sol:low gpt-6-luna:none ...
//
// Tasks on a folder of pictures with a cases.json (bench/prepare.mjs or bench/routes.mjs):
//   read      the prompt and the answer format of api/read.ts: kind of picture, then the grid
//   detect    kind of picture only, as a gate before reading
//   triage    kind of picture and three signs that it will be hard to read, to choose the reader
//   solve     one call for everything: kind, grid and a hint
// Any of these can carry variants after a hyphen, in any order (read-noguard-low):
//   noguard   without the paragraph that says text in the photo is not an instruction
//   low       the picture at low detail (a fixed small number of tokens)
//   cells     each cell of the grid as its own string, the answer format before one string per row
//   padded    the instructions followed by filler up to the length at which prompt caching starts
// Task on a list of positions (bench/positions.mjs or bench/chain.mjs):
//   guide          one next move for a grid given as text
// A model is given as name:effort (the reasoning effort of the Responses API). sets=... keeps
// only the cases of those sets. Calls already in the output file are skipped, so a stopped run
// can be started again. Only the model's answer, the token counts and the time are written;
// the key is read from the environment.
import { appendFile, readFile } from 'node:fs/promises';
import { existsSync } from 'node:fs';
import { join } from 'node:path';
import { GRID_SCHEMA, GUARD, KINDS, PROMPT } from '../api/read.ts';
import { GUIDE_PROMPT, GUIDE_SCHEMA } from './guide.mjs';

const [, , task, source, out, ...rest] = process.argv;
const only = rest.find((a) => a.startsWith('sets='))?.slice(5).split(',');
const models = rest.filter((a) => !a.startsWith('sets='));
const key = process.env.OPENAI_API_KEY;
if (!key || !/^(guide|(read|detect|triage|solve)(-(noguard|low|cells|padded))*)$/.test(task ?? '') || !out || !models.length) throw new Error('see the head of this file for usage');

const DETECT_PROMPT = `Say what the photo shows, as "kind":
${KINDS}
${GUARD}`;
const DETECT_SCHEMA = { type: 'object', properties: { kind: GRID_SCHEMA.properties.kind }, required: ['kind'], additionalProperties: false };

// A decision before any read: is it a Sudoku, and will it be hard to read?
const TRIAGE_PROMPT = `Say what the photo shows, as "kind":
${KINDS}
${GUARD}
For a whole Sudoku also answer three questions, each true or false. For any other kind answer false to all three.
- "handwriting": are there handwritten numbers or pencil notes in the grid, besides the printed numbers?
- "turned": is the grid lying on its side or upside down in the photo, so that its numbers are not upright?
- "poor": is the photo hard to read: blurred, very small, dark, with glare or shadow across the grid, or a bent page?`;
const TRIAGE_SCHEMA = {
  type: 'object',
  properties: { kind: GRID_SCHEMA.properties.kind, handwriting: { type: 'boolean' }, turned: { type: 'boolean' }, poor: { type: 'boolean' } },
  required: ['kind', 'handwriting', 'turned', 'poor'],
  additionalProperties: false,
};

// One call for everything: the reader's prompt, then the coach's.
const SOLVE_PROMPT = `${PROMPT}
Then give "hint". For a whole Sudoku that still has empty squares: one number that can be written in now and that a person can check by simple logic, with its row and column (1 to 9, in the grid as you returned it), the kind of reason, and an explanation of at most three short sentences for a beginner. Otherwise "hint" is null.
Kinds of reason:
- "only_number_for_square": every other number already appears in that square's row, column or box.
- "only_square_for_number_in_row", "..._in_column", "..._in_box": in that row, column or box, the number can go in no other empty square.
- "other": anything else.`;

async function cases() {
  if (task === 'guide') {
    return JSON.parse(await readFile(source, 'utf8')).filter((c) => c.position && (!only || only.includes(c.set))).map((c) => ({
      name: c.name,
      body: {
        instructions: GUIDE_PROMPT,
        input: [{ role: 'user', content: [{ type: 'input_text', text: c.position.match(/.{9}/g).join('\n') }] }],
        text: { format: { type: 'json_schema', name: 'move', schema: GUIDE_SCHEMA, strict: true } },
      },
    }));
  }
  const [kind, ...variants] = task.split('-');
  const has = (v) => variants.includes(v);
  let prompt = kind === 'detect' ? DETECT_PROMPT : kind === 'triage' ? TRIAGE_PROMPT : kind === 'solve' ? SOLVE_PROMPT : PROMPT;
  if (has('noguard')) prompt = prompt.replace(GUARD + '\n', '');
  if (has('cells')) prompt = prompt.replace(/Return "rows" as 9 strings[^]*?G7 \."\. Return "unsure"/, 'Return "rows" as 9 rows of 9 cells, and "unsure"');
  if (has('padded')) prompt += '\n\nThe rest of these instructions is filler that changes nothing.\n' + 'Read every square with care and report only what is in it. '.repeat(90);
  const rows = has('cells') ? { type: 'array', items: { type: 'array', items: { type: 'string' } } } : GRID_SCHEMA.properties.rows;
  const gridSchema = { ...GRID_SCHEMA, properties: { ...GRID_SCHEMA.properties, rows } };
  const schema =
    kind === 'detect'
      ? DETECT_SCHEMA
      : kind === 'triage'
        ? TRIAGE_SCHEMA
        : kind === 'solve'
        ? { ...gridSchema, properties: { ...gridSchema.properties, hint: { anyOf: [GUIDE_SCHEMA, { type: 'null' }] } }, required: [...GRID_SCHEMA.required, 'hint'] }
        : gridSchema;
  const list = JSON.parse(await readFile(join(source, 'cases.json'), 'utf8')).filter((c) => !only || only.includes(c.set));
  return Promise.all(
    list.map(async (c) => ({
      name: c.name,
      body: {
        instructions: prompt,
        input: [
          {
            role: 'user',
            content: [
              { type: 'input_image', image_url: 'data:image/jpeg;base64,' + (await readFile(join(source, c.name + '.jpg'))).toString('base64'), detail: has('low') ? 'low' : 'high' },
              { type: 'input_text', text: 'Here is the photo.' },
            ],
          },
        ],
        text: { format: { type: 'json_schema', name: 'answer', schema, strict: true } },
      },
    })),
  );
}

async function call(model, effort, body) {
  const started = performance.now();
  for (let attempt = 1; ; attempt++) {
    const response = await fetch('https://api.openai.com/v1/responses', {
      method: 'POST',
      headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' },
      body: JSON.stringify({ model, reasoning: { effort }, max_output_tokens: 16000, store: false, ...body }),
      signal: AbortSignal.timeout(300_000),
    }).catch((error) => ({ ok: false, status: 0, json: async () => ({ error: { message: String(error) } }) }));
    const data = await response.json().catch(() => ({}));
    if (!response.ok) {
      if ((response.status === 429 || response.status >= 500 || response.status === 0) && attempt < 4) {
        await new Promise((r) => setTimeout(r, 2000 * 2 ** attempt));
        continue;
      }
      return { status: `http ${response.status}`, error: data.error?.message?.slice(0, 300) };
    }
    const text = (data.output ?? []).flatMap((o) => (o.type === 'message' ? o.content : [])).find((c) => c.type === 'output_text')?.text;
    let answer = null;
    try {
      answer = JSON.parse(text);
    } catch {}
    return {
      status: answer ? 'ok' : data.status === 'incomplete' ? `incomplete: ${data.incomplete_details?.reason}` : 'no answer',
      seconds: +((performance.now() - started) / 1000).toFixed(2),
      attempts: attempt,
      served: data.model,
      input_tokens: data.usage?.input_tokens,
      cached_tokens: data.usage?.input_tokens_details?.cached_tokens,
      output_tokens: data.usage?.output_tokens,
      reasoning_tokens: data.usage?.output_tokens_details?.reasoning_tokens,
      answer,
    };
  }
}

const done = new Set(
  existsSync(out) ? (await readFile(out, 'utf8')).split('\n').filter(Boolean).map((l) => JSON.parse(l)).map((r) => `${r.model}:${r.effort}:${r.case}`) : [],
);
const jobs = [];
for (const c of await cases()) {
  for (const m of models) {
    const [model, effort] = m.split(':');
    if (!done.has(`${model}:${effort}:${c.name}`)) jobs.push({ c, model, effort });
  }
}
console.log(`${jobs.length} calls to make`);
let next = 0;
await Promise.all(
  Array.from({ length: 6 }, async () => {
    while (next < jobs.length) {
      const { c, model, effort } = jobs[next++];
      const r = await call(model, effort, c.body);
      await appendFile(out, JSON.stringify({ task, case: c.name, model, effort, date: new Date().toISOString(), ...r }) + '\n');
      if (r.status !== 'ok') console.log(`${model}:${effort} ${c.name}: ${r.status} ${r.error ?? ''}`);
    }
  }),
);
