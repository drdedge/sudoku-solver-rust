// A trick page: the example grid with the real coach on it. The page's text is plain HTML,
// written by scripts/lesson-pages.ts.

import '@fontsource-variable/inter/wght.css';
import './style.css';
import { Coach, type Action, type Marks } from './coach/coach';
import { decode } from './game';
import { loadSolver, solve } from './solver';
import { makeBoard, showSay } from './view';

const board = document.getElementById('board')!;
const coachBox = document.getElementById('coach')!;
const cells = decode(board.dataset.state ?? '')!;
const coach = new Coach(solve);
const draw = makeBoard(board, false);
let marks: Marks = {};
let ghost: Record<number, number> = {};

function act(action: Action): void {
  if (action === 'why') {
    const say = coach.why();
    // The link would lead to this very page.
    showSay(coachBox, say && { ...say, link: undefined });
    return;
  }
  const t = coach.hint(cells);
  ({ marks, ghost } = t);
  if (t.place) {
    cells[t.place.cell] = { v: t.place.digit, k: 'h', p: 0 };
    coach.changed();
  }
  draw({ cells, marks, ghost });
  showSay(coachBox, t.say);
}

document.getElementById('hint')!.addEventListener('click', () => act('hint'));
coachBox.addEventListener('click', (e) => {
  const b = (e.target as HTMLElement).closest<HTMLElement>('button[data-action]');
  if (b) act(b.dataset.action as Action);
});

draw({ cells, marks, ghost });
loadSolver().then(
  () => coach.changed(),
  () => undefined,
);
