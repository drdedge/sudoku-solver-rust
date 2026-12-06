// Runs the benchmark cases against OpenAI models and appends one JSON line per call.
//
//   OPENAI_API_KEY=... node bench/models.mjs read  <prepared folder> <out.jsonl> gpt-6.2-sol:low gpt-6-luna:none ...
//   OPENAI_API_KEY=... node bench/models.mjs guide <positions.json>  <out.jsonl> gpt-6.2-sol:low ...
//
// "read" sends each prepared photo with the prompt and the answer format of api/read.ts.
// "guide" asks for one next move on each position (bench/positions.mjs writes them).
// A model is given as name:effort (the reasoning effort of the Responses API). Calls already
// in the output file are skipped, so a stopped run can be started again. Only the model's
// answer, the token counts and the time are written; the key is read from the environment.
import { appendFile, readFile } from 'node:fs/promises';
import { existsSync } from 'node:fs';
import { join } from 'node:path';
import { GRID_SCHEMA, PROMPT } from '../api/read.ts';

const [, , task, source, out, ...models] = process.argv;
const key = process.env.OPENAI_API_KEY;
if (!key || !['read', 'guide'].includes(task) || !out || !models.length) throw new Error('see the head of this file for usage');

export const GUIDE_PROMPT = `You are coaching someone who is solving a Sudoku on paper.
The grid is given as nine rows of nine characters, row 1 at the top, column 1 on the left; "." is an empty square.
Find one number that can be written in now and that a person can check by simple logic, and say why.
Give the row and column (1 to 9), the number, the kind of reason, and an explanation of at most three short sentences for a beginner.
Kinds of reason:
- "only_number_for_square": every other number already appears in that square's row, column or box.
- "only_square_for_number_in_row", "..._in_column", "..._in_box": in that row, column or box, the number can go in no other empty square.
- "other": anything else.`;

const GUIDE_SCHEMA = {
  type: 'object',
  properties: {
    row: { type: 'integer' },
    column: { type: 'integer' },
    number: { type: 'integer' },
    reason: {
      type: 'string',
      enum: ['only_number_for_square', 'only_square_for_number_in_row', 'only_square_for_number_in_column', 'only_square_for_number_in_box', 'other'],
    },
    explanation: { type: 'string' },
  },
  required: ['row', 'column', 'number', 'reason', 'explanation'],
  additionalProperties: false,
};

async function cases() {
  if (task === 'guide') {
    return JSON.parse(await readFile(source, 'utf8')).map((c) => ({
      name: c.name,
      body: {
        instructions: GUIDE_PROMPT,
        input: [{ role: 'user', content: [{ type: 'input_text', text: c.position.match(/.{9}/g).join('\n') }] }],
        text: { format: { type: 'json_schema', name: 'move', schema: GUIDE_SCHEMA, strict: true } },
      },
    }));
  }
  const list = JSON.parse(await readFile(join(source, 'cases.json'), 'utf8'));
  return Promise.all(
    list.map(async (c) => ({
      name: c.name,
      body: {
        instructions: PROMPT,
        input: [
          {
            role: 'user',
            content: [
              { type: 'input_image', image_url: 'data:image/jpeg;base64,' + (await readFile(join(source, c.name + '.jpg'))).toString('base64'), detail: 'high' },
              { type: 'input_text', text: 'Read this Sudoku.' },
            ],
          },
        ],
        text: { format: { type: 'json_schema', name: 'grid', schema: GRID_SCHEMA, strict: true } },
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
