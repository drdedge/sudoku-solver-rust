import { expect, test } from 'vitest';
import { Coach, type Turn } from '../src/coach/coach';
import { SudokuEngine } from '../src/coach/engine.js';
import { EXAMPLES } from '../src/examples';
import { blank, fromGivens } from '../src/game';

const solve = (p: string) => SudokuEngine.solve(p, { limit: 2 });
const puzzle = EXAMPLES[0];
const answer = solve(puzzle).solution!;

test('too few or contradictory printed numbers are explained, not solved', () => {
  const coach = new Coach(solve);
  const few = blank();
  few[0] = { v: 5, k: 'g', p: 0 };
  expect(coach.hint(few).say.title).toBe("Let's check the printed numbers first");
  const clash = fromGivens(puzzle);
  const [a, b] = [0, 1, 2, 3, 4, 5, 6, 7, 8].filter((i) => !clash[i].v);
  clash[a] = { v: 5, k: 'g', p: 0 };
  clash[b] = { v: 5, k: 'g', p: 0 };
  expect(new Coach(solve).check(clash).say.body?.[0]).toMatch(/no answer|more than one answer/);
});

test('checking starts with how many slips, then the row, then the square, and never the right number', () => {
  const coach = new Coach(solve);
  const cells = fromGivens(puzzle);
  const i = cells.findIndex((c) => !c.v);
  const wrong = (Number(answer[i]) % 9) + 1;
  cells[i] = { v: wrong, k: 'h', p: 0 };

  const first = coach.check(cells);
  expect(first.say.title).toBe('Worth a second look');
  expect(first.marks).toEqual({});
  expect(first.say.next).toEqual({ label: 'Which row?', action: 'check' });

  const second = coach.check(cells);
  expect(Object.keys(second.marks)).toHaveLength(9);
  expect(second.marks[i]).toBe('unit');

  const third = coach.check(cells);
  expect(third.marks).toEqual({ [i]: 'bad' });
  expect(JSON.stringify(third.say)).not.toContain(`${answer[i]}.`);
  expect(third.say.next).toBeUndefined();
});

test('a correct grid is told so', () => {
  const cells = fromGivens(puzzle);
  const i = cells.findIndex((c) => !c.v);
  cells[i] = { v: Number(answer[i]), k: 'h', p: 0 };
  expect(new Coach(solve).check(cells).say.title).toBe('All looking good');
});

test('a hint is a nudge, then where to look, then the answer, then the lesson', () => {
  const coach = new Coach(solve);
  const cells = fromGivens(puzzle);

  const nudge = coach.hint(cells);
  expect(nudge.say.title).toBe('A gentle nudge');
  expect(nudge.marks).toEqual({});
  expect(nudge.place).toBeUndefined();

  const look = coach.hint(cells);
  expect(look.say.title).toBe('Where to look');
  expect(Object.keys(look.marks).length).toBeGreaterThan(0);
  expect(look.place).toBeUndefined();

  const given = coach.hint(cells);
  expect(given.place).toBeDefined();
  expect(answer[given.place!.cell]).toBe(String(given.place!.digit));
  expect(given.say.next?.action).toBe('why');
  expect(coach.why()?.steps?.length).toBeGreaterThan(0);
});

test('no hint while a number on the grid is wrong', () => {
  const cells = fromGivens(puzzle);
  const i = cells.findIndex((c) => !c.v);
  cells[i] = { v: (Number(answer[i]) % 9) + 1, k: 'h', p: 0 };
  const t = new Coach(solve).hint(cells);
  expect(t.say.title).toBe("Let's fix one thing first");
  expect(t.say.next?.action).toBe('check');
});

test('a puzzle typed with the pen, or printed numbers read as handwriting, still gets hints', () => {
  const cells = fromGivens(puzzle).map((c) => (c.v ? { ...c, k: 'h' as const } : c));
  const t = new Coach(solve).hint(cells);
  expect(t.say.title).toBe('A gentle nudge');
  expect(new Coach(solve).check(cells).say.title).toBe('All looking good');

  const some = fromGivens(puzzle);
  const i = some.findIndex((c) => c.v);
  some[i] = { ...some[i], k: 'h' };
  expect(new Coach(solve).hint(some).say.title).toBe('A gentle nudge');
});

test('an empty grid is asked for a puzzle, with the way to the help', () => {
  for (const t of [new Coach(solve).hint(blank()), new Coach(solve).check(blank())]) {
    expect(t.say.title).toBe("Let's get your puzzle in first");
    expect(t.say.next).toEqual({ label: 'How it works', action: 'help' });
  }
});

// Every highlight a hint's words name must be on the grid when those words are shown.
const NAMED: [RegExp, (t: Turn) => boolean][] = [
  [/shaded blue/, (t) => Object.values(t.marks).some((m) => m.includes('unit'))],
  [/shaded orange|orange squares/, (t) => Object.values(t.marks).some((m) => m.includes('spot'))],
  [/ringed/, (t) => Object.values(t.marks).some((m) => m.includes('why'))],
  [/outlined in orange/, (t) => Object.values(t.marks).some((m) => m.includes('target'))],
  [/in grey/, (t) => Object.keys(t.ghost).length > 0],
];
const COLOUR = /\b(blue|orange|grey|gray|green|yellow|red|purple|pink)\b/g;
const KNOWN = /shaded blue|shaded orange|orange squares|outlined in orange|in grey/g;

function expectWordsMatchGrid(t: Turn): void {
  const words = [...(t.say.body ?? []), ...(t.say.steps ?? []), ...(t.say.after ?? [])].join(' ');
  expect(words.replace(KNOWN, '').match(COLOUR), words).toBeNull();
  for (const [named, shown] of NAMED) if (named.test(words)) expect(shown(t), `${named}: ${words}`).toBe(true);
}

test('hints alone finish every example puzzle', () => {
  for (const p of EXAMPLES) {
    const coach = new Coach(solve);
    const cells = fromGivens(p);
    const want = solve(p).solution!;
    for (let guard = 0; guard < 2000 && cells.some((c) => !c.v); guard++) {
      const t = coach.hint(cells);
      expectWordsMatchGrid(t);
      if (t.place) {
        expect(want[t.place.cell]).toBe(String(t.place.digit));
        cells[t.place.cell] = { v: t.place.digit, k: 'h', p: 0 };
        coach.changed();
      }
    }
    expect(cells.every((c, i) => String(c.v) === want[i])).toBe(true);
  }
}, 120_000);
