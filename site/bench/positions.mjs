// Writes the positions of the guidance task from the site's example puzzles.
//
//   node bench/positions.mjs > bench/positions.json
//
// 30 positions where a single is available: 10 puzzles each at the start, after 10 and
// after 25 singles have been written in. 10 positions where none is: harder puzzles with
// every single written in, so the next step is a pencil-note trick. Seeded, so the file is
// the same on every run.
import { EXAMPLES } from '../src/examples.ts';
import { init, solve } from '../src/engine/index.mjs';
import { singles } from './board.mjs';

await init();
let seed = 20261206;
const random = () => ((seed = (seed * 1103515245 + 12345) % 2 ** 31) / 2 ** 31);
const place = (p, s) => p.slice(0, s.i) + s.d + p.slice(s.i + 1);

function after(puzzle, steps) {
  let p = puzzle;
  for (let n = 0; n < steps; n++) {
    const all = singles(p);
    if (!all.length) break;
    p = place(p, all[Math.floor(random() * all.length)]);
  }
  return p;
}

const out = [];
const proper = EXAMPLES.filter((p) => solve(p, { limit: 2 }).count === 1);
for (const [k, steps] of [0, 10, 25].entries()) {
  for (const puzzle of proper.slice(k * 10, k * 10 + 10)) {
    const position = after(puzzle, steps);
    if (singles(position).length) out.push({ set: 'single', puzzle, position, solution: solve(puzzle, { limit: 1 }).solution });
  }
}
for (const puzzle of proper.slice(30)) {
  const position = after(puzzle, 81);
  if (position.includes('.') && out.filter((c) => c.set === 'stuck').length < 10) {
    out.push({ set: 'stuck', puzzle, position, solution: solve(puzzle, { limit: 1 }).solution });
  }
}
out.forEach((c, n) => (c.name = `${c.set}${String(n + 1).padStart(2, '0')}`));
console.log(JSON.stringify(out, null, 1));
