// The page: draws the grid, takes numbers and photos, and shows what the coach says.
// All reasoning is in coach/ and game.ts; this file only connects it to the document.

import '@fontsource-variable/inter/wght.css';
import './style.css';
import { mountAd } from './ads';
import { Coach, type Action, type Marks, type Say, type Turn } from './coach/coach';
import { EXAMPLES } from './examples';
import { blank, cellFromToken, decode, encode, fromGivens, isEmpty, type Cells } from './game';
import { prepare } from './photo';
import { ReadError, readGrid } from './read';
import { loadSolver, solve } from './solver';
import { makeBoard, showSay } from './view';

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const board = $('board');
const coachBox = $('coach');
const status = $('status');
const hintBtn = $<HTMLButtonElement>('hint');
const checkBtn = $<HTMLButtonElement>('check');
const answerBtn = $<HTMLButtonElement>('answer');
const help = $<HTMLDialogElement>('help');
const READY = status.textContent ?? '';

type Mode = 'h' | 'p' | 'g';

// The puzzle lives in the page address and, so that it is still there when the person comes
// back to the bare address, in one entry of this device's own storage. Neither is ever sent
// anywhere. A link that carries a puzzle wins over the one kept here.
const KEPT = 'puzzle';
const kept = (): string => {
  try {
    return localStorage.getItem(KEPT) ?? '';
  } catch {
    return ''; // storage is switched off: the address alone holds the puzzle
  }
};
const keep = (fragment: string): void => {
  try {
    if (fragment) localStorage.setItem(KEPT, fragment);
    else localStorage.removeItem(KEPT);
  } catch {
    // as above
  }
};

let cells: Cells = decode(location.hash) ?? decode(kept()) ?? blank();
let selected = 40;
let mode: Mode = isEmpty(cells) ? 'g' : 'h';
let history: string[] = [];
let marks: Marks = {};
let ghost: Record<number, number> = {};
let showAnswer = false;
const coach = new Coach(solve);

// ---- drawing

const draw = makeBoard(board, true);
const cellEls = [...board.children] as HTMLElement[];

function render(): void {
  draw({ cells, marks, ghost, selected, answer: showAnswer ? coach.solved(cells).solution : undefined });
  document.querySelectorAll<HTMLButtonElement>('#mode button').forEach((b) => {
    b.setAttribute('aria-pressed', String(b.dataset.mode === mode));
  });
  answerBtn.textContent = showAnswer ? 'Hide the answer' : 'Show the answer';
  const fragment = encode(cells);
  window.history.replaceState(null, '', fragment ? `#${fragment}` : location.pathname + location.search);
  keep(fragment);
}

const say = (message: Say | null) => showSay(coachBox, message);

// ---- changing the grid

const snapshot = () => {
  history.push(JSON.stringify(cells));
  if (history.length > 200) history.shift();
};

/** Call after any change to the numbers on the grid. */
function changed(): void {
  marks = {};
  ghost = {};
  showAnswer = false;
  coach.changed();
  render();
}

function load(next: Cells): void {
  snapshot();
  cells = next;
  mode = isEmpty(cells) ? 'g' : 'h';
  coach.reset();
  changed();
}

function put(d: number): void {
  const c = cells[selected];
  if (d !== 0 && mode === 'p' && c.v) return;
  if (d !== 0 && mode === 'h' && c.k === 'g') return;
  snapshot();
  if (d === 0) cells[selected] = { v: 0, k: '', p: 0 };
  else if (mode === 'p') c.p ^= 1 << (d - 1);
  else cells[selected] = { v: d, k: mode, p: 0 };
  changed();
}

function select(i: number, focus = false): void {
  selected = i;
  render();
  if (focus) cellEls[i].focus();
}

// ---- the coach

function show(t: Turn): void {
  marks = t.marks;
  ghost = t.ghost;
  showAnswer = false;
  if (t.place) {
    snapshot();
    cells[t.place.cell] = { v: t.place.digit, k: 'h', p: 0 };
    coach.changed();
  }
  render();
  say(t.say);
}

function act(action: Action): void {
  if (action === 'hint') show(coach.hint(cells));
  else if (action === 'check') show(coach.check(cells));
  else if (action === 'help') help.showModal();
  else say(coach.why());
}

// ---- photo

async function readPhoto(file: File): Promise<void> {
  const label = document.querySelector<HTMLElement>('label[for="photo"]')!;
  label.setAttribute('aria-disabled', 'true');
  try {
    status.textContent = 'Straightening your photo…';
    const photo = await prepare(file).catch(() => null);
    if (!photo) {
      status.textContent = "Sorry, that photo couldn't be opened. Please try another.";
      return;
    }
    status.textContent = (photo.straightened ? 'Found your grid. ' : '') + 'Reading the numbers… this takes a few seconds.';
    const grid = await readGrid(photo.blob);
    const next = blank();
    grid.rows.forEach((row, r) => row.forEach((token, c) => (next[r * 9 + c] = cellFromToken(token))));
    load(next);
    for (const [r, c] of grid.unsure) marks[(r - 1) * 9 + (c - 1)] = 'unit';
    render();
    const puzzle = coach.solved(cells);
    const n = grid.unsure.length;
    say({
      title: 'Here is your puzzle',
      body: [
        'Please compare it with your paper. Tap any square that looks wrong and put it right.',
        n ? `The ${n === 1 ? 'square' : n + ' squares'} shaded blue ${n === 1 ? 'was' : 'were'} hard to read.` : '',
        puzzle.error ?? '',
      ],
    });
    status.textContent = READY;
    coachBox.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
  } catch (error) {
    const reason = error instanceof ReadError ? error.reason : 'unavailable';
    status.textContent =
      reason === 'daily_limit'
        ? "That's all the photos we can read for you today. You can still type your puzzle in below."
        : reason === 'busy'
          ? "We're busy just now. Please try again in a minute."
          : reason === 'not_sudoku'
            ? "We couldn't find a Sudoku in that photo. Please try again with a 9 by 9 puzzle in view."
            : reason === 'not_whole'
              ? 'Part of the grid is outside the photo. Please try again with all four edges showing.'
              : reason === 'unreadable'
                ? "Sorry, we couldn't read that photo. Try again from straight above, in good light, with the whole grid showing."
                : "Sorry, photo reading isn't working just now. You can still type your puzzle in below.";
  } finally {
    label.removeAttribute('aria-disabled');
  }
}

// ---- wiring

const pad = $('pad');
for (const d of [1, 2, 3, 4, 5, 6, 7, 8, 9, 0]) {
  const b = document.createElement('button');
  b.type = 'button';
  b.dataset.d = String(d);
  b.textContent = d ? String(d) : 'Erase';
  pad.append(b);
}
pad.addEventListener('click', (e) => {
  const b = (e.target as HTMLElement).closest('button');
  if (b) put(Number(b.dataset.d));
});

board.addEventListener('click', (e) => {
  const b = (e.target as HTMLElement).closest<HTMLElement>('.cell');
  if (b) select(Number(b.dataset.i));
});

$('mode').addEventListener('click', (e) => {
  const b = (e.target as HTMLElement).closest('button');
  if (!b) return;
  mode = b.dataset.mode as Mode;
  render();
});

document.addEventListener('keydown', (e) => {
  if (e.ctrlKey || e.metaKey || e.altKey) return;
  const target = e.target as HTMLElement;
  if (target.closest('input, textarea, select')) return;
  if (/^[1-9]$/.test(e.key)) put(Number(e.key));
  else if (e.key === 'Backspace' || e.key === 'Delete' || e.key === '0') put(0);
  else {
    const move = { ArrowUp: -9, ArrowDown: 9, ArrowLeft: -1, ArrowRight: 1 }[e.key];
    if (move === undefined) return;
    e.preventDefault();
    select((selected + move + 81) % 81, board.contains(document.activeElement));
  }
});

hintBtn.addEventListener('click', () => act('hint'));
checkBtn.addEventListener('click', () => act('check'));
coachBox.addEventListener('click', (e) => {
  const b = (e.target as HTMLElement).closest<HTMLElement>('button[data-action]');
  if (b) act(b.dataset.action as Action);
});

$('example').addEventListener('click', () => {
  load(fromGivens(EXAMPLES[Math.floor(Math.random() * EXAMPLES.length)]));
  say(null);
});
$('undo').addEventListener('click', () => {
  const last = history.pop();
  if (!last) return;
  cells = JSON.parse(last) as Cells;
  changed();
  say(null);
});
$('clear').addEventListener('click', () => {
  load(blank());
  say(null);
});
answerBtn.addEventListener('click', () => {
  const puzzle = coach.solved(cells);
  marks = {};
  ghost = {};
  if (puzzle.error !== undefined) {
    showAnswer = false;
    render();
    say({ title: "Let's check the printed numbers first", body: [puzzle.error] });
    return;
  }
  showAnswer = !showAnswer;
  render();
  say(showAnswer ? { title: 'Here is the full answer', body: ['The answer is shown in grey.'] } : null);
});

$<HTMLInputElement>('photo').addEventListener('change', (e) => {
  const input = e.target as HTMLInputElement;
  const file = input.files?.[0];
  input.value = '';
  if (file) void readPhoto(file);
});

// "Help" in the header is a link to /#help, so it works from every page. The puzzle's own
// state goes straight back into the address.
function helpAsked(): boolean {
  if (location.hash !== '#help') return false;
  if (!help.open) help.showModal();
  render();
  return true;
}
help.addEventListener('click', (e) => {
  if (e.target === help) help.close(); // a tap outside the sheet
});

window.addEventListener('hashchange', () => {
  if (helpAsked()) return;
  const next = decode(location.hash);
  if (next && encode(next) !== encode(cells)) {
    load(next);
    say(null);
  }
});

if (!helpAsked()) render();
mountAd($('ad'));
// The coach's own solver answers until the fast one has loaded; if it never loads, it keeps answering.
loadSolver().then(
  () => coach.changed(),
  () => undefined,
);
