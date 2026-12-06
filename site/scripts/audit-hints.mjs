// A wide check of the hints, for after changes to src/coach/. It makes its own puzzles
// (random full grids with squares removed in mirror pairs while the answer stays unique),
// then solves each one by hints alone and checks every hint on the way:
//   - the number it places is right,
//   - every highlight its words name ("shaded blue", "ringed", ...) is on the grid,
//   - nothing throws and no puzzle is left unfinished.
//   node scripts/audit-hints.mjs [puzzles=200] [seed=1]
import { createServer } from 'vite';

const count = Number(process.argv[2] || 200);
let seed = Number(process.argv[3] || 1);
const server = await createServer({ server: { middlewareMode: true }, appType: 'custom', logLevel: 'error' });
const { Coach } = await server.ssrLoadModule('/src/coach/coach.ts');
const { SudokuEngine } = await server.ssrLoadModule('/src/coach/engine.js');
const { fromGivens } = await server.ssrLoadModule('/src/game.ts');

const rnd = () => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 2 ** 32;
const shuffle = (a) => {
  for (let i = a.length - 1; i > 0; i--) {
    const j = Math.floor(rnd() * (i + 1));
    [a[i], a[j]] = [a[j], a[i]];
  }
  return a;
};
function puzzle() {
  let g;
  for (;;) {
    g = [...shuffle([1, 2, 3, 4, 5, 6, 7, 8, 9]), ...Array(72).fill('.')];
    for (const c of shuffle([...Array(72).keys()]).slice(0, 8)) {
      const t = g.slice();
      t[c + 9] = 1 + Math.floor(rnd() * 9);
      if (SudokuEngine.solve(t.join(''), { limit: 1 }).count) g = t;
    }
    const full = SudokuEngine.solve(g.join(''), { limit: 1 }).solution;
    if (full) {
      g = full.split('');
      break;
    }
  }
  for (const c of shuffle([...Array(41).keys()])) {
    const t = g.slice();
    t[c] = t[80 - c] = '.';
    if (SudokuEngine.solve(t.join(''), { limit: 2 }).count === 1) g = t;
  }
  return g.join('');
}

const solve = (p) => SudokuEngine.solve(p, { limit: 2 });
const has = (t, cls) => Object.values(t.marks).some((m) => m.includes(cls));
const NAMED = [
  [/shaded blue/, (t) => has(t, 'unit')],
  [/shaded orange|orange squares/, (t) => has(t, 'spot')],
  [/ringed/, (t) => has(t, 'why')],
  [/outlined in orange/, (t) => has(t, 'target')],
  [/in grey/, (t) => Object.keys(t.ghost).length > 0],
];
const stats = { puzzles: 0, hints: 0, placed: 0, wordsWithoutHighlight: 0, wrongNumbers: 0, errors: 0, unfinished: 0 };
const tricks = {};
const examples = [];
for (let n = 0; n < count; n++) {
  const p = puzzle();
  const coach = new Coach(solve);
  const cells = fromGivens(p);
  const want = solve(p).solution;
  stats.puzzles++;
  try {
    for (let guard = 0; guard < 3000 && cells.some((c) => !c.v); guard++) {
      const t = coach.hint(cells);
      stats.hints++;
      const words = [...(t.say.body ?? []), ...(t.say.steps ?? []), ...(t.say.after ?? [])].join(' ');
      for (const [named, shown] of NAMED) {
        if (named.test(words) && !shown(t)) {
          stats.wordsWithoutHighlight++;
          if (examples.length < 5) examples.push(`${p}: ${words.slice(0, 200)}`);
        }
      }
      if (t.say.next?.action === 'why') {
        const name = /'([^']+)'/.exec(t.say.after?.[0] ?? '')?.[1] ?? 'a square for free';
        tricks[name] = (tricks[name] ?? 0) + 1;
      }
      if (!t.place) continue;
      if (want[t.place.cell] !== String(t.place.digit)) stats.wrongNumbers++;
      cells[t.place.cell] = { v: t.place.digit, k: 'h', p: 0 };
      stats.placed++;
      coach.changed();
    }
  } catch (error) {
    stats.errors++;
    if (examples.length < 5) examples.push(`${p}: ${error.message}`);
  }
  if (cells.some((c) => !c.v)) stats.unfinished++;
}
await server.close();
console.log(stats);
console.log(tricks);
if (examples.length) console.log(examples.join('\n'));
process.exit(stats.wordsWithoutHighlight || stats.wrongNumbers || stats.errors || stats.unfinished ? 1 : 0);
