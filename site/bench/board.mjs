// The little Sudoku logic the benchmark needs to check a model's answer: which numbers a
// square can still take by its row, column and box alone, and the two kinds of single.
export const rc = (i) => [Math.floor(i / 9), i % 9];
const boxOf = (r, c) => Math.floor(r / 3) * 3 + Math.floor(c / 3);
export const UNITS = { row: [], column: [], box: [] };
for (let u = 0; u < 9; u++) {
  UNITS.row.push([...Array(9)].map((_, k) => u * 9 + k));
  UNITS.column.push([...Array(9)].map((_, k) => k * 9 + u));
  UNITS.box.push([...Array(81).keys()].filter((i) => boxOf(...rc(i)) === u));
}

/** For each square, the set of numbers not yet in its row, column or box (empty set if filled). */
export function candidates(position) {
  return [...position].map((ch, i) => {
    if (ch !== '.') return new Set();
    const [r, c] = rc(i);
    const seen = new Set([...UNITS.row[r], ...UNITS.column[c], ...UNITS.box[boxOf(r, c)]].map((j) => position[j]));
    return new Set('123456789'.split('').filter((d) => !seen.has(d)));
  });
}

/** Every single on the board: { i, d, reason } with the reason names of the guidance task. */
export function singles(position) {
  const cand = candidates(position);
  const found = [];
  cand.forEach((s, i) => {
    if (s.size === 1) found.push({ i, d: [...s][0], reason: 'only_number_for_square' });
  });
  for (const [kind, units] of Object.entries(UNITS)) {
    for (const unit of units) {
      for (const d of '123456789') {
        const where = unit.filter((i) => cand[i].has(d));
        if (where.length === 1) found.push({ i: where[0], d, reason: `only_square_for_number_in_${kind}` });
      }
    }
  }
  return found;
}

/** Does the stated reason hold for writing d in square i? */
export const holds = (position, i, d, reason) => singles(position).some((s) => s.i === i && s.d === String(d) && s.reason === reason);

export const rotate = (g) => [...Array(81)].map((_, i) => g[(8 - (i % 9)) * 9 + Math.floor(i / 9)]).join('');

/** The 81 characters a reader's grid shows as full-size numbers, "0" for anything else. */
export const digits = (grid) => grid.rows.flat().map((t) => (/^[GH]/.test(t) ? t[1] : '0')).join('');

/** Fits what was read to the label turned each of four ways: squares that agree, and the label turned that way. */
export function fit(read, truth) {
  let best = { right: -1 };
  for (let turn = 0, t = truth; turn < 4; turn++, t = rotate(t)) {
    const right = [...t].filter((ch, i) => ch === read[i]).length;
    if (right > best.right) best = { right, turn, truth: t };
  }
  return best;
}
