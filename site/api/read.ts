// POST /api/read: the only server code. It passes one straightened photo of a Sudoku to
// Claude and returns what is written in each square. Nothing is stored and nothing about
// the photo is logged; the only state is a short in-memory list of recent request times
// per address, used to limit how often one visitor can ask.
//
// Request:  { "image": "<base64>", "mediaType": "image/jpeg" | "image/png" | "image/webp" }
// Response: { "rows": [[token x 9] x 9], "unsure": [[row, column], ...] }   (1-based)
// Tokens:   "G5" printed 5, "H5" handwritten 5, "P139" pencil notes 1 3 9, "." empty
// Errors:   { "error": "bad_request" | "forbidden" | "too_large" | "daily_limit" | "busy"
//                      | "unreadable" | "unavailable" }
//
// This file imports nothing from ../src, so Vercel can build it on its own.

import Anthropic from '@anthropic-ai/sdk';

const MODEL = process.env.CLAUDE_MODEL || 'claude-opus-5-5';
const READS_PER_DAY = Number(process.env.READS_PER_DAY) || 5;
const READS_PER_MINUTE = 2;
const MAX_BODY_BYTES = 3_000_000;
const MEDIA_TYPES = ['image/jpeg', 'image/png', 'image/webp'] as const;
type MediaType = (typeof MEDIA_TYPES)[number];

export const PROMPT = `You are reading a photo of a 9x9 Sudoku that a person may be part-way through.
For every cell, decide its content:
- "G5": a PRINTED given digit (uniform typeface, usually bold, centred).
- "H5": a HANDWRITTEN full-size digit the solver wrote in (pen or pencil, irregular strokes).
- "P139": only small handwritten pencil-mark candidates (here 1, 3 and 9), usually in corners or edges.
- ".": empty.
If the image has red labels, rows are lettered A-I down the left and columns numbered 1-9 across the top: use them to keep every digit in its own cell. Work row by row, exactly 9 cells per row; do not shift digits between cells.
Return "rows" as 9 rows of 9 cells, and "unsure" as [row, column] pairs, counted from 1, for the cells you are not confident about.`;

export const GRID_SCHEMA = {
  type: 'object',
  properties: {
    rows: { type: 'array', items: { type: 'array', items: { type: 'string' } } },
    unsure: { type: 'array', items: { type: 'array', items: { type: 'integer' } } },
  },
  required: ['rows', 'unsure'],
  additionalProperties: false,
};

const TOKEN = /^(?:[GH][1-9]|P[1-9]{1,9}|\.)$/;

export interface Grid {
  rows: string[][];
  unsure: [number, number][];
}

const reply = (status: number, body: unknown): Response =>
  new Response(JSON.stringify(body), {
    status,
    headers: { 'content-type': 'application/json; charset=utf-8', 'cache-control': 'no-store' },
  });

// Best-effort limit. It lives in this instance's memory only: it is never written anywhere,
// and it starts empty whenever the platform starts a new instance. The spending cap on the
// API key is the hard limit (see README.md).
const recent = new Map<string, number[]>();
const MINUTE = 60_000;
const DAY = 24 * 60 * MINUTE;

function limited(address: string, now: number): 'daily_limit' | 'busy' | null {
  const times = (recent.get(address) ?? []).filter((t) => now - t < DAY);
  if (times.length >= READS_PER_DAY) return 'daily_limit';
  if (times.filter((t) => now - t < MINUTE).length >= READS_PER_MINUTE) return 'busy';
  times.push(now);
  if (recent.size > 5000) recent.clear();
  recent.set(address, times);
  return null;
}

function sameSite(request: Request): boolean {
  const site = request.headers.get('sec-fetch-site');
  if (site && site !== 'same-origin' && site !== 'none') return false;
  const origin = request.headers.get('origin');
  if (!origin) return true;
  try {
    return new URL(origin).host === (request.headers.get('x-forwarded-host') ?? request.headers.get('host'));
  } catch {
    return false;
  }
}

/** Keeps only well-formed tokens; anything else becomes an empty square marked as unsure. */
export function tidy(value: unknown): Grid | null {
  const v = value as { rows?: unknown; unsure?: unknown };
  if (!Array.isArray(v?.rows) || v.rows.length !== 9) return null;
  const unsure: [number, number][] = [];
  const rows: string[][] = [];
  for (let r = 0; r < 9; r++) {
    const row = v.rows[r];
    if (!Array.isArray(row) || row.length !== 9) return null;
    rows.push(
      row.map((cell, c) => {
        const token = String(cell).trim().toUpperCase();
        if (TOKEN.test(token)) return token;
        unsure.push([r + 1, c + 1]);
        return '.';
      }),
    );
  }
  for (const pair of Array.isArray(v.unsure) ? v.unsure : []) {
    if (!Array.isArray(pair)) continue;
    const [r, c] = pair.map(Number);
    if (r >= 1 && r <= 9 && c >= 1 && c <= 9 && !unsure.some(([a, b]) => a === r && b === c)) unsure.push([r, c]);
  }
  return { rows, unsure };
}

let client: Anthropic | null = null;

async function readGrid(image: string, mediaType: MediaType): Promise<Grid | null> {
  client ??= new Anthropic({ timeout: 50_000 });
  const response = await client.beta.messages.create({
    model: MODEL,
    max_tokens: 8000,
    // If the model declines a request, the API retries it once on Anthropic's default
    // fallback model inside the same call.
    betas: ['server-side-fallback-2026-07-01'],
    fallbacks: 'default',
    output_config: { effort: 'low', format: { type: 'json_schema', schema: GRID_SCHEMA } },
    system: PROMPT,
    messages: [
      {
        role: 'user',
        content: [
          { type: 'image', source: { type: 'base64', media_type: mediaType, data: image } },
          { type: 'text', text: 'Read this Sudoku.' },
        ],
      },
    ],
  });
  if (response.stop_reason !== 'end_turn') return null; // refusal or cut off
  for (const block of response.content) {
    if (block.type !== 'text') continue;
    try {
      return tidy(JSON.parse(block.text));
    } catch {
      return null;
    }
  }
  return null;
}

export async function POST(request: Request): Promise<Response> {
  if (!sameSite(request)) return reply(403, { error: 'forbidden' });
  if (Number(request.headers.get('content-length')) > MAX_BODY_BYTES) return reply(413, { error: 'too_large' });

  let image: unknown, mediaType: unknown;
  try {
    const text = await request.text();
    if (text.length > MAX_BODY_BYTES) return reply(413, { error: 'too_large' });
    ({ image, mediaType } = JSON.parse(text));
  } catch {
    return reply(400, { error: 'bad_request' });
  }
  if (
    typeof image !== 'string' ||
    image.length < 100 ||
    !/^[A-Za-z0-9+/]+={0,2}$/.test(image) ||
    !MEDIA_TYPES.includes(mediaType as MediaType)
  ) {
    return reply(400, { error: 'bad_request' });
  }

  if (!process.env.ANTHROPIC_API_KEY) {
    console.error('read: ANTHROPIC_API_KEY is not set');
    return reply(503, { error: 'unavailable' });
  }

  const address = (request.headers.get('x-forwarded-for') ?? '').split(',')[0].trim() || 'local';
  const limit = limited(address, Date.now());
  if (limit) return reply(429, { error: limit });

  try {
    const grid = await readGrid(image, mediaType as MediaType);
    return grid ? reply(200, grid) : reply(502, { error: 'unreadable' });
  } catch (error) {
    // Log the kind of failure only: never the photo, the reply or the address.
    if (error instanceof Anthropic.RateLimitError) {
      console.error('read: provider rate limit');
      return reply(429, { error: 'busy' });
    }
    if (error instanceof Anthropic.BadRequestError) {
      console.error('read: provider rejected the request');
      return reply(502, { error: 'unreadable' });
    }
    if (error instanceof Anthropic.APIError) {
      console.error(`read: provider error ${error.status ?? 'connection'}`);
      return reply(503, { error: 'unavailable' });
    }
    console.error('read: unexpected failure');
    return reply(503, { error: 'unavailable' });
  }
}
