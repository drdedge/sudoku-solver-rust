// Drawing shared by the puzzle page and the trick pages: the grid and the coach's message.
// Elements are built and filled with textContent only (the Content-Security-Policy
// forbids inline scripts and styles).

import type { Marks, Say } from './coach/coach';
import type { Cells, Kind } from './game';

export interface View {
  cells: Cells;
  /** Shading per square, as the coach returns it. */
  marks: Marks;
  /** Pencil notes the coach shows in empty squares, as bit masks. */
  ghost: Record<number, number>;
  /** The square being written in; leave out on a grid that cannot be edited. */
  selected?: number;
  /** The full answer, shown in grey in the empty squares. */
  answer?: string;
}

const KIND_WORD: Record<Kind, string> = { g: 'printed', h: 'yours', '': '' };
const place = (i: number) => `Row ${Math.floor(i / 9) + 1}, column ${(i % 9) + 1}`;
const digitsOf = (mask: number) => [1, 2, 3, 4, 5, 6, 7, 8, 9].filter((d) => (mask >> (d - 1)) & 1);

function notes(mask: number, isGhost: boolean): HTMLElement {
  const box = document.createElement('span');
  box.className = isGhost ? 'notes ghost' : 'notes';
  for (let d = 1; d <= 9; d++) {
    const s = document.createElement('span');
    s.textContent = (mask >> (d - 1)) & 1 ? String(d) : '';
    box.append(s);
  }
  return box;
}

/** Fills `board` with 81 squares and returns the function that redraws them. */
export function makeBoard(board: HTMLElement, editable: boolean): (view: View) => void {
  const els: HTMLElement[] = [];
  for (let i = 0; i < 81; i++) {
    const cell = document.createElement(editable ? 'button' : 'div');
    if (cell instanceof HTMLButtonElement) cell.type = 'button';
    cell.className = 'cell';
    cell.dataset.i = String(i);
    cell.setAttribute('role', 'gridcell');
    board.append(cell);
    els.push(cell);
  }
  return ({ cells, marks, ghost, selected, answer }) => {
    els.forEach((el, i) => {
      const c = cells[i];
      let cls = 'cell';
      let label = place(i);
      el.replaceChildren();
      if (c.v) {
        cls += ` ${c.k || 'h'}`;
        el.textContent = String(c.v);
        label += `, ${c.v}, ${KIND_WORD[c.k || 'h']}`;
      } else if (answer) {
        cls += ' s';
        el.textContent = answer[i];
        label += `, answer ${answer[i]}`;
      } else if (c.p || ghost[i]) {
        el.append(notes(c.p || ghost[i], !c.p));
        label += `, notes ${digitsOf(c.p || ghost[i]).join(' ')}`;
      } else {
        label += ', empty';
      }
      if (i === selected) cls += ' sel';
      if (marks[i]) cls += ` ${marks[i]}`;
      el.className = cls;
      el.setAttribute('aria-label', label);
      if (selected !== undefined) {
        el.tabIndex = i === selected ? 0 : -1;
        el.setAttribute('aria-selected', String(i === selected));
      }
    });
  };
}

/** Shows what the coach says in `box`; null clears it. The follow-up is a button with data-action. */
export function showSay(box: HTMLElement, message: Say | null): void {
  box.replaceChildren();
  if (!message) return;
  const add = <K extends keyof HTMLElementTagNameMap>(tag: K, text: string) => {
    const el = document.createElement(tag);
    el.textContent = text;
    box.append(el);
    return el;
  };
  add('h2', message.title);
  for (const p of message.body ?? []) if (p) add('p', p);
  if (message.steps?.length) {
    const list = document.createElement('ol');
    for (const step of message.steps) {
      const li = document.createElement('li');
      li.textContent = step;
      list.append(li);
    }
    box.append(list);
  }
  for (const p of message.after ?? []) if (p) add('p', p);
  if (message.link) {
    const a = document.createElement('a');
    a.href = message.link.href;
    a.textContent = message.link.label;
    add('p', '').append(a);
  }
  if (message.next) {
    const button = add('button', message.next.label);
    button.type = 'button';
    button.className = 'btn accent';
    button.dataset.action = message.next.action;
  }
}
