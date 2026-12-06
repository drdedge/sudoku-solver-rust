import { expect, test } from 'vitest';
import { blank, cellFromToken, decode, encode, fromGivens, givensOf } from '../src/game';
import { EXAMPLES } from '../src/examples';

test('a grid survives the trip through the URL fragment', () => {
  const cells = fromGivens(EXAMPLES[0]);
  const empty = cells.findIndex((c) => !c.v);
  cells[empty] = { v: 7, k: 'h', p: 0 };
  const noted = cells.findIndex((c) => !c.v);
  cells[noted].p = 0b100000101; // notes 1, 3 and 9
  expect(decode('#' + encode(cells))).toEqual(cells);
});

test('an empty grid has no fragment, and nonsense is refused', () => {
  expect(encode(blank())).toBe('');
  expect(decode('')).toBeNull();
  expect(decode('#g=123')).toBeNull();
});

test('a fragment with only printed numbers is enough', () => {
  const cells = decode('g=' + EXAMPLES[0].replace(/\./g, '0'));
  expect(cells && givensOf(cells)).toBe(EXAMPLES[0]);
});

test('photo tokens become squares', () => {
  expect(cellFromToken('G5')).toEqual({ v: 5, k: 'g', p: 0 });
  expect(cellFromToken('h3')).toEqual({ v: 3, k: 'h', p: 0 });
  expect(cellFromToken('P139')).toEqual({ v: 0, k: '', p: 0b100000101 });
  expect(cellFromToken('.')).toEqual({ v: 0, k: '', p: 0 });
  expect(cellFromToken('G0')).toEqual({ v: 0, k: '', p: 0 });
});
