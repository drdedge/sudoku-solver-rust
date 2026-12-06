// What the coach says and shades. No DOM here: every method takes the grid and returns a
// Turn, which main.ts draws. Help always starts small and only grows when asked:
//   check: how many slips -> which rows -> which squares (never the right number)
//   hint:  a nudge -> where to look -> the answer with its reasoning -> how to spot it

import { currentOf, givensOf, isEmpty, type Cells } from '../game';
import { lessonFor } from '../lessons';
import { SudokuEngine, type Step } from './engine.js';

const W = SudokuEngine.words;

export type Action = 'hint' | 'check' | 'why' | 'help';

export interface Say {
  title: string;
  body?: string[];
  steps?: string[];
  after?: string[];
  /** Somewhere to read more, shown as a link under the message. */
  link?: { label: string; href: string };
  /** The one follow-up the person can ask for, shown as a button under the message. */
  next?: { label: string; action: Action };
}

/** Shading per square: 'unit' (shaded blue), 'why' (ringed), 'spot' (shaded orange), 'target', 'bad'. */
export type Marks = Record<number, string>;

export interface Turn {
  say: Say;
  marks: Marks;
  /** Pencil notes the coach shows in empty squares, as bit masks. */
  ghost: Record<number, number>;
  /** A number the coach has just written in for the person. */
  place?: { cell: number; digit: number };
}

export type Solve = (puzzle: string) => { solution: string | null; count: number };
type Puzzle = { solution: string; error?: undefined } | { error: string; solution?: undefined };

const lessonKey = (s: Step): string =>
  s.ev.key || `${s.ev.type}|${s.ev.digit}|${s.ev.box}|${s.ev.line && s.ev.line.kind + s.ev.line.index}`;

function mark(marks: Marks, cells: number[] | undefined, cls: string): void {
  for (const c of cells ?? []) {
    const have = marks[c] ? marks[c].split(' ') : [];
    if (!have.includes(cls)) marks[c] = [...have, cls].join(' ');
  }
}

const turn = (say: Say, marks: Marks = {}, ghost: Record<number, number> = {}): Turn => ({ say, marks, ghost });

export class Coach {
  private puzzle: Puzzle | null = null;
  private hintStage = 0;
  private hintStep: Step | null = null;
  private checkStage = 0;
  private seen = new Set<string>();
  private lesson: Step | null = null;

  constructor(private readonly solve: Solve) {}

  /** The grid changed: the next request for help starts small again. */
  changed(): void {
    this.puzzle = null;
    this.hintStage = 0;
    this.checkStage = 0;
  }

  /** A different puzzle: forget which lessons were already given. */
  reset(): void {
    this.changed();
    this.hintStep = null;
    this.lesson = null;
    this.seen = new Set();
  }

  /**
   * The answer to the puzzle, or a kind explanation of why there isn't one. The printed
   * numbers decide it. When they alone do not (a photo can take a printed number for a
   * written one, and people type a puzzle in with the pen), every number on the grid is
   * tried together before giving up.
   */
  solved(cells: Cells): Puzzle {
    if (this.puzzle) return this.puzzle;
    const printed = givensOf(cells);
    const n = (printed.match(/\d/g) || []).length;
    const r = n >= 17 ? this.solve(printed) : null;
    if (r?.count === 1 && r.solution) return (this.puzzle = { solution: r.solution });

    const all = currentOf(cells);
    if (all !== printed && (all.match(/\d/g) || []).length >= 17) {
      const together = this.solve(all);
      if (together.count === 1 && together.solution) return (this.puzzle = { solution: together.solution });
    }
    return (this.puzzle = {
      error: !r
        ? `There are only ${n} printed numbers. A proper Sudoku needs at least 17, so some may be missing.`
        : r.count === 0
          ? 'These printed numbers have no answer, so one was probably misread. Please compare them with your puzzle.'
          : 'These printed numbers allow more than one answer. A number is probably missing or misread. Please compare them with your puzzle.',
    });
  }

  private static unsolvable(error: string): Turn {
    return turn({ title: "Let's check the printed numbers first", body: [error] });
  }

  private static empty(): Turn {
    return turn({
      title: "Let's get your puzzle in first",
      body: ['Take a photo of it, or tap a square and type in the printed numbers.'],
      next: { label: 'How it works', action: 'help' },
    });
  }

  check(cells: Cells): Turn {
    if (isEmpty(cells)) return Coach.empty();
    const r = this.solved(cells);
    if (r.error !== undefined) return Coach.unsolvable(r.error);
    const wrong: number[] = [];
    const notes: number[] = [];
    cells.forEach((c, i) => {
      if (c.v && c.k !== 'g' && String(c.v) !== r.solution[i]) wrong.push(i);
      if (!c.v && c.p && !((c.p >> (Number(r.solution[i]) - 1)) & 1)) notes.push(i);
    });
    const n = wrong.length;
    const m = notes.length;

    if (!n && !m) {
      this.checkStage = 0;
      const mine = cells.filter((c) => c.v && c.k !== 'g').length;
      const pencil = cells.some((c) => !c.v && c.p);
      return turn({
        title: 'All looking good',
        body: [
          mine
            ? `I've checked your ${mine === 1 ? 'number' : mine + ' numbers'}, and ${mine === 1 ? "it's" : "they're all"} right.`
            : "You haven't filled in any squares yet, so there's nothing wrong.",
          pencil ? 'Your pencil notes are fine too.' : '',
          'Keep going!',
        ],
      });
    }

    this.checkStage = Math.min(this.checkStage + 1, 3);
    if (this.checkStage === 1) {
      return turn({
        title: 'Worth a second look',
        body: [
          n
            ? (n === 1 ? "One of your numbers isn't quite right." : `${n} of your numbers aren't quite right.`) +
              " It's an easy slip, because nothing clashes yet."
            : '',
          m
            ? (m === 1
                ? 'In one square, your pencil notes leave out the number that belongs there.'
                : `In ${m} squares, your pencil notes leave out the number that belongs there.`) +
              ' That can lead you astray later.'
            : '',
        ],
        next: { label: 'Which row?', action: 'check' },
      });
    }

    const marks: Marks = {};
    if (this.checkStage === 2) {
      const rows = [...new Set([...wrong, ...notes].map((i) => Math.floor(i / 9)))].sort((a, b) => a - b);
      for (const row of rows) for (let k = 0; k < 9; k++) marks[row * 9 + k] = 'unit';
      return turn(
        {
          title: 'Getting closer',
          body: [`Have a look along ${W.andList(rows.map(W.rowName))}. I've shaded ${rows.length === 1 ? 'it' : 'them'} blue.`],
          next: { label: n + m === 1 ? 'Which square?' : 'Which squares?', action: 'check' },
        },
        marks,
      );
    }

    for (const i of [...wrong, ...notes]) marks[i] = 'bad';
    return turn(
      {
        title: n + m === 1 ? 'Here it is' : 'Here they are',
        body: [
          ...wrong.map((i) => `In ${W.squareName(i)} ${W.ref(i)}, you've put ${cells[i].v}. That one doesn't belong there.`),
          ...notes.map((i) => `In ${W.squareName(i)} ${W.ref(i)}, your pencil notes are missing the right number.`),
        ],
        after: [
          n ? 'Rub it out and have another go. Everyone makes slips like this.' : '',
          m ? 'Count again which numbers could still fit there.' : '',
          n + m === 1 ? 'The square is marked in orange.' : 'The squares are marked in orange.',
        ],
      },
      marks,
    );
  }

  hint(cells: Cells): Turn {
    if (isEmpty(cells)) return Coach.empty();
    const r = this.solved(cells);
    if (r.error !== undefined) return Coach.unsolvable(r.error);
    if (cells.some((c, i) => c.v && c.k !== 'g' && String(c.v) !== r.solution[i])) {
      return turn({
        title: "Let's fix one thing first",
        body: ["One of your numbers isn't quite right, so a hint now might lead you the wrong way."],
        next: { label: 'Help me find it', action: 'check' },
      });
    }
    if (!cells.some((c) => !c.v)) {
      return turn({ title: 'All done!', body: ['Every square is filled in and correct. Well done!'] });
    }

    if (this.hintStage === 0 || !this.hintStep) {
      this.hintStep = this.pick(SudokuEngine.explain(currentOf(cells), { solution: r.solution, untilPlacement: true }));
    }
    const s = this.hintStep;
    if (!s) {
      this.hintStage = 0;
      return turn({
        title: 'A tricky spot',
        body: [
          'Well done for getting this far.',
          'The next move needs a cleverer trick than I can teach just yet.',
          'You could pencil in every number that might fit in each empty square, then look for patterns.',
        ],
      });
    }

    this.hintStage = Math.min(this.hintStage + 1, 3);
    const f = s.focus;
    const marks: Marks = {};
    const ghost: Record<number, number> = {};
    if (this.hintStage === 1) {
      return turn({ title: 'A gentle nudge', body: s.text.nudge, next: { label: 'Where should I look?', action: 'hint' } });
    }
    for (const [c, m] of f.notes ?? []) ghost[c] = m;
    if (this.hintStage === 2) {
      mark(marks, f.area, 'unit');
      mark(marks, f.why, 'why');
      if (s.ev.key) mark(marks, f.spots, 'spot');
      if (s.ev.type === 'naked single' || s.ev.type === 'full house') mark(marks, f.target, 'target');
      return turn({ title: 'Where to look', body: s.text.look, next: { label: 'Show me the answer', action: 'hint' } }, marks, ghost);
    }

    mark(marks, f.area, 'unit');
    mark(marks, f.spots, 'spot');
    mark(marks, f.why, 'why');
    mark(marks, f.target, 'target');
    mark(marks, f.ruled, 'target');
    const out = turn(
      { title: s.text.title, steps: s.text.answer, after: [s.text.name], next: { label: 'How to spot it next time', action: 'why' } },
      marks,
      ghost,
    );
    if (s.digit) out.place = { cell: s.cell, digit: s.digit };
    else this.seen.add(lessonKey(s));
    this.lesson = s;
    this.hintStage = 0;
    return out;
  }

  /** The general lesson behind the last answer. Null when there is none to explain. */
  why(): Say | null {
    if (!this.lesson) return null;
    const page = lessonFor(this.lesson.ev.type);
    return {
      title: 'How to spot it next time',
      steps: this.lesson.text.lesson,
      after: [this.lesson.text.name],
      link: page && { label: 'More about this trick', href: `/learn/${page.slug}` },
    };
  }

  // The next thing worth teaching: the first lesson the coming placement relies on that
  // has not been given yet, otherwise the placement itself.
  private pick(steps: Step[]): Step | null {
    const placeAt = steps.findIndex((s) => s.digit);
    if (placeAt < 0) return steps.find((s) => !this.seen.has(lessonKey(s))) ?? null;
    const need = new Set<number>();
    const todo = [...steps[placeAt].needs];
    while (todo.length) {
      const k = todo.pop()!;
      if (!need.has(k)) {
        need.add(k);
        todo.push(...steps[k].needs);
      }
    }
    const first = [...need].sort((a, b) => a - b).find((k) => !this.seen.has(lessonKey(steps[k])));
    return first !== undefined ? steps[first] : steps[placeAt];
  }
}
