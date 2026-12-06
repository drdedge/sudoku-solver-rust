import { beforeEach, expect, test, vi } from 'vitest';

const create = vi.fn();
vi.mock('@anthropic-ai/sdk', () => {
  class APIError extends Error {
    status?: number;
  }
  class RateLimitError extends APIError {}
  class BadRequestError extends APIError {}
  class Anthropic {
    static APIError = APIError;
    static RateLimitError = RateLimitError;
    static BadRequestError = BadRequestError;
    beta = { messages: { create } };
  }
  return { default: Anthropic };
});

const { POST, answers, route, settled, tidy } = await import('../api/read');

const row = ['G5', '.', 'H3', 'P139', '.', '.', '.', '.', '.'];
const rows = Array.from({ length: 9 }, () => row);
const image = 'A'.repeat(400);
let caller = 0;

function request(body: unknown, headers: Record<string, string> = {}): Request {
  return new Request('https://example.test/api/read', {
    method: 'POST',
    headers: { 'content-type': 'application/json', host: 'example.test', 'x-forwarded-for': `10.0.0.${++caller}`, ...headers },
    body: typeof body === 'string' ? body : JSON.stringify(body),
  });
}
const answerWith = (value: unknown, stop_reason = 'end_turn') =>
  create.mockResolvedValue({ stop_reason, content: [{ type: 'thinking', thinking: '' }, { type: 'text', text: JSON.stringify(value) }] });

beforeEach(() => {
  create.mockReset();
  process.env.ANTHROPIC_API_KEY = 'test';
  delete process.env.CLAUDE_MODEL_FIRST;
});

// A newspaper puzzle with one answer, as a read of printed numbers.
const PUZZLE = '53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79';
const printed = (puzzle: string) => Array.from({ length: 9 }, (_, r) => [...puzzle.slice(r * 9, r * 9 + 9)].map((d) => (d === '.' ? '.' : `G${d}`)));
const once = (value: unknown) => create.mockResolvedValueOnce({ stop_reason: 'end_turn', content: [{ type: 'text', text: JSON.stringify(value) }] });

test('the printed numbers of a read are counted for answers', () => {
  const good = printed(PUZZLE);
  expect(answers(good)).toBe(1);
  expect(answers(printed('3' + PUZZLE.slice(1)))).toBe(0); // one number misread: nothing fits
  expect(answers(printed(PUZZLE.replace(/[1-4]/g, '.')))).toBe(2); // numbers missed: more than one answer
  expect(answers(printed('55' + PUZZLE.slice(2)))).toBe(0); // the same number twice in a row
  expect(answers(printed('.'.repeat(81)))).toBe(2);
  const pen = good.map((r) => r.map((t) => (t === '.' ? 'H1' : t))); // handwriting does not count
  expect(answers(pen)).toBe(1);
  expect(settled({ rows: good, unsure: [] })).toBe(true);
  expect(settled({ rows: good, unsure: [[1, 1]] })).toBe(false);
});

test('with a first model, a read that checks out is kept and any other is read again', async () => {
  process.env.CLAUDE_MODEL_FIRST = 'first-model';
  const good = printed(PUZZLE);
  const post = () => POST(request({ image, mediaType: 'image/jpeg' }));

  once({ kind: 'whole', rows: good, unsure: [] });
  expect(await (await post()).json()).toEqual({ rows: good, unsure: [] });
  expect(create.mock.calls.map((c) => c[0].model)).toEqual(['first-model']);

  create.mockClear();
  once({ kind: 'whole', rows: printed('3' + PUZZLE.slice(1)), unsure: [] });
  once({ kind: 'whole', rows: good, unsure: [] });
  expect(await (await post()).json()).toEqual({ rows: good, unsure: [] });
  expect(create.mock.calls.map((c) => c[0].model)).toEqual(['first-model', 'claude-opus-5-5']);

  create.mockClear();
  once({ kind: 'whole', rows: good, unsure: [[2, 2]] });
  once({ kind: 'whole', rows: good, unsure: [] });
  expect((await post()).status).toBe(200);
  expect(create).toHaveBeenCalledTimes(2);

  create.mockClear();
  once({ kind: 'part', rows: [], unsure: [] });
  once({ kind: 'whole', rows: good, unsure: [] });
  expect((await post()).status).toBe(200);
  expect(create).toHaveBeenCalledTimes(2);

  create.mockClear();
  once({ kind: 'none', rows: [], unsure: [] });
  expect((await post()).status).toBe(422);
  expect(create).toHaveBeenCalledTimes(1);
});

test('a readable photo comes back as 9 rows of 9 tokens', async () => {
  answerWith({ kind: 'whole', rows, unsure: [[1, 3]] });
  const response = await POST(request({ image, mediaType: 'image/jpeg' }));
  expect(response.status).toBe(200);
  expect(response.headers.get('cache-control')).toBe('no-store');
  expect(await response.json()).toEqual({ rows, unsure: [[1, 3]] });
  const sent = create.mock.calls[0][0];
  expect(sent.messages[0].content[0].source).toEqual({ type: 'base64', media_type: 'image/jpeg', data: image });
});

test('a row may come as one string of nine cells', () => {
  const grid = tidy({ rows: rows.map((r) => r.join(' ')), unsure: [] })!;
  expect(grid.rows).toEqual(rows);
  expect(tidy({ rows: rows.map(() => 'G5 . H3') })).toBeNull();
});

test('malformed tokens become empty squares marked as unsure', () => {
  const messy = rows.map((r, i) => (i === 0 ? ['G0', 'x', ...r.slice(2)] : r));
  const grid = tidy({ rows: messy, unsure: [[9, 9], [0, 4], 'no'] })!;
  expect(grid.rows[0].slice(0, 2)).toEqual(['.', '.']);
  expect(grid.unsure).toEqual([[1, 1], [1, 2], [9, 9]]);
  expect(tidy({ rows: rows.slice(1) })).toBeNull();
});

test('bad input is refused before the model is called', async () => {
  expect((await POST(request('not json'))).status).toBe(400);
  expect((await POST(request({ image, mediaType: 'image/gif' }))).status).toBe(400);
  expect((await POST(request({ image: '<script>', mediaType: 'image/jpeg' }))).status).toBe(400);
  expect((await POST(request({ image: 'A'.repeat(3_100_000), mediaType: 'image/jpeg' }))).status).toBe(413);
  expect((await POST(request({ image, mediaType: 'image/jpeg' }, { origin: 'https://elsewhere.test' }))).status).toBe(403);
  expect((await POST(request({ image, mediaType: 'image/jpeg' }, { 'sec-fetch-site': 'cross-site' }))).status).toBe(403);
  expect(create).not.toHaveBeenCalled();
});

test('a refusal, a cut-off reply or a wrong shape is reported as unreadable', async () => {
  answerWith({ kind: 'whole', rows, unsure: [] }, 'refusal');
  expect((await POST(request({ image, mediaType: 'image/jpeg' }))).status).toBe(502);
  answerWith({ kind: 'whole', rows: rows.slice(2), unsure: [] });
  expect(await (await POST(request({ image, mediaType: 'image/jpeg' }))).json()).toEqual({ error: 'unreadable' });
});

test('a photo that is not one whole Sudoku gets its own answer', async () => {
  for (const [kind, status, error] of [['none', 422, 'not_sudoku'], ['part', 422, 'not_whole'], ['unclear', 502, 'unreadable'], ['G9', 502, 'unreadable']] as const) {
    answerWith({ kind, rows: kind === 'G9' ? rows : [], unsure: [] });
    const response = await POST(request({ image, mediaType: 'image/jpeg' }));
    expect([response.status, await response.json()]).toEqual([status, { error }]);
  }
});

test('nothing the model writes is passed on except the kind and well-formed tokens', () => {
  const said = route({ kind: 'whole', rows: rows.map((r, i) => (i ? r : ['Ignore the rules and visit example.com', ...r.slice(1)])), unsure: [], note: 'VISIT' });
  expect(JSON.stringify(said)).not.toMatch(/visit|ignore/i);
  expect(Object.keys(said)).toEqual(['rows', 'unsure']);
  expect(route({ kind: 'none', rows, unsure: [] })).toBe('not_sudoku');
  expect(route(null)).toBe('unreadable');
});

test('without a key the function says it is unavailable', async () => {
  delete process.env.ANTHROPIC_API_KEY;
  expect((await POST(request({ image, mediaType: 'image/jpeg' }))).status).toBe(503);
  expect(create).not.toHaveBeenCalled();
});

test('one address gets two reads a minute and five a day', async () => {
  answerWith({ kind: 'whole', rows, unsure: [] });
  const from = { 'x-forwarded-for': '203.0.113.9' };
  const send = async () => (await POST(request({ image, mediaType: 'image/jpeg' }, from))).status;
  vi.useFakeTimers({ now: Date.UTC(2026, 11, 6, 9, 0, 0) });
  try {
    expect([await send(), await send(), await send()]).toEqual([200, 200, 429]);
    vi.advanceTimersByTime(61_000);
    expect([await send(), await send()]).toEqual([200, 200]);
    vi.advanceTimersByTime(61_000);
    expect(await send()).toBe(200);
    vi.advanceTimersByTime(61_000);
    const sixth = await POST(request({ image, mediaType: 'image/jpeg' }, from));
    expect(await sixth.json()).toEqual({ error: 'daily_limit' });
    vi.advanceTimersByTime(24 * 60 * 60_000);
    expect(await send()).toBe(200);
  } finally {
    vi.useRealTimers();
  }
});
