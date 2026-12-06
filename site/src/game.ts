// The grid as the person sees it: printed numbers, their own entries, their pencil notes.
// No DOM here. The whole state fits in the URL fragment, which never leaves the device.

/** 'g' = printed (given), 'h' = written in by the solver, '' = empty. */
export type Kind = 'g' | 'h' | '';

export interface Cell {
  /** The number in the square, 0 when empty. */
  v: number;
  k: Kind;
  /** Pencil notes as a bit mask: bit d-1 set means the note d is written. */
  p: number;
}

export type Cells = Cell[];

export const blank = (): Cells => Array.from({ length: 81 }, () => ({ v: 0, k: '', p: 0 }));

/** Printed numbers only, '.' for everything else. */
export const givensOf = (cells: Cells): string => cells.map((c) => (c.k === 'g' ? c.v : '.')).join('');

/** Every number on the grid, printed or written, '.' for empty squares. */
export const currentOf = (cells: Cells): string => cells.map((c) => (c.v ? c.v : '.')).join('');

export function fromGivens(puzzle: string): Cells {
  const cells = blank();
  for (let i = 0; i < 81; i++) {
    const d = Number(puzzle[i]);
    if (d >= 1 && d <= 9) cells[i] = { v: d, k: 'g', p: 0 };
  }
  return cells;
}

export const isEmpty = (cells: Cells): boolean => cells.every((c) => !c.v && !c.p);

// URL fragment: g=<81 digits, printed>&e=<81 digits, written>&n=<162 base-36 characters, notes>.
// 0 marks an empty square; e and n are left out when there is nothing in them.
export function encode(cells: Cells): string {
  if (isEmpty(cells)) return '';
  const g = cells.map((c) => (c.k === 'g' ? c.v : 0)).join('');
  const e = cells.map((c) => (c.k === 'h' ? c.v : 0)).join('');
  const n = cells.map((c) => (c.v ? 0 : c.p).toString(36).padStart(2, '0')).join('');
  let out = `g=${g}`;
  if (/[1-9]/.test(e)) out += `&e=${e}`;
  if (/[^0]/.test(n)) out += `&n=${n}`;
  return out;
}

export function decode(fragment: string): Cells | null {
  const q = new URLSearchParams(fragment.replace(/^#/, ''));
  const g = q.get('g') ?? '';
  const e = q.get('e') ?? '0'.repeat(81);
  const n = q.get('n') ?? '0'.repeat(162);
  if (!/^[0-9.]{81}$/.test(g) || !/^[0-9.]{81}$/.test(e) || !/^[0-9a-z]{162}$/.test(n)) return null;
  const cells = blank();
  for (let i = 0; i < 81; i++) {
    const gd = Number(g[i]) || 0;
    const ed = Number(e[i]) || 0;
    if (gd) cells[i] = { v: gd, k: 'g', p: 0 };
    else if (ed) cells[i] = { v: ed, k: 'h', p: 0 };
    else cells[i] = { v: 0, k: '', p: parseInt(n.slice(i * 2, i * 2 + 2), 36) & 0x1ff };
  }
  return cells;
}

/** One token of a photo read: "G5" printed, "H5" written, "P139" pencil notes, "." empty. */
export function cellFromToken(token: unknown): Cell {
  const t = String(token).trim().toUpperCase();
  const d = Number(t[1]);
  if (t[0] === 'G' && d >= 1 && d <= 9) return { v: d, k: 'g', p: 0 };
  if (t[0] === 'H' && d >= 1 && d <= 9) return { v: d, k: 'h', p: 0 };
  if (t[0] === 'P') {
    let p = 0;
    for (const ch of t.slice(1)) if (ch >= '1' && ch <= '9') p |= 1 << (Number(ch) - 1);
    return { v: 0, k: '', p };
  }
  return { v: 0, k: '', p: 0 };
}
