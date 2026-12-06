import { expect, test } from 'vitest';
import { firstLesson } from '../scripts/lesson-pages';
import { SudokuEngine } from '../src/coach/engine.js';
import { decode, givensOf } from '../src/game';
import { LESSONS, lessonFor } from '../src/lessons';

test('every trick page has an example where that trick is the coach\'s first hint', () => {
  for (const lesson of LESSONS) {
    const cells = decode(lesson.example)!;
    expect(SudokuEngine.solve(givensOf(cells), { limit: 2 }).count, lesson.slug).toBe(1);
    const { type, steps } = firstLesson(lesson);
    expect(lessonFor(type)?.slug, `${lesson.slug} starts with ${type}`).toBe(lesson.slug);
    expect(steps.length).toBeGreaterThan(1);
  }
});

test('slugs are unique and safe in an address', () => {
  const slugs = LESSONS.map((l) => l.slug);
  expect(new Set(slugs).size).toBe(slugs.length);
  for (const s of slugs) expect(s).toMatch(/^[a-z][a-z-]*$/);
});

test('every trick the coach can name has a page', () => {
  const types = ['full house', 'naked single', 'hidden single', 'pointing', 'box-line', 'naked pair', 'naked triple',
    'naked quad', 'hidden pair', 'hidden triple', 'hidden quad', 'X-Wing', 'Swordfish', 'Jellyfish', 'XY-Wing', 'XYZ-Wing',
    'Unique rectangle', 'Chain of 4s', 'XY-Chain', 'What if'];
  for (const t of types) expect(lessonFor(t), t).toBeDefined();
  expect(lessonFor('gift')).toBeUndefined();
});
