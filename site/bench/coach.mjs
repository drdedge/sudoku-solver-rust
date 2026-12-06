// The site's own coach on the positions of the guidance task, for comparison with the
// models: it asks for a hint three times (nudge, where to look, answer), as a person would.
//
//   node bench/coach.mjs bench/positions.json
import { readFile } from 'node:fs/promises';
import { createServer } from 'vite';

const cases = JSON.parse(await readFile(process.argv[2], 'utf8'));
const server = await createServer({ root: new URL('..', import.meta.url).pathname, logLevel: 'error', server: { middlewareMode: true } });
const { Coach } = await server.ssrLoadModule('/src/coach/coach.ts');
const { SudokuEngine } = await server.ssrLoadModule('/src/coach/engine.js');

console.log('| set | positions | right number written in | pencil-note step instead | wrong number | median ms for the three hints | slowest ms |\n|---|--:|--:|--:|--:|--:|--:|');
for (const set of ['single', 'stuck']) {
  let right = 0, wrong = 0, notes = 0;
  const ms = [];
  const mine = cases.filter((c) => c.set === set);
  for (const c of mine) {
    const cells = [...c.position].map((ch, i) => ({ v: ch === '.' ? 0 : +ch, k: ch === '.' ? '' : c.puzzle[i] === ch ? 'g' : 'h', p: 0 }));
    const coach = new Coach((p) => SudokuEngine.solve(p, { limit: 2 }));
    const t = performance.now();
    let turn;
    for (let k = 0; k < 3; k++) turn = coach.hint(cells);
    ms.push(performance.now() - t);
    if (!turn.place) notes++;
    else if (c.solution[turn.place.cell] === String(turn.place.digit)) right++;
    else wrong++;
  }
  ms.sort((a, b) => a - b);
  console.log(`| ${set} | ${mine.length} | ${right} | ${notes} | ${wrong} | ${ms[Math.floor(ms.length / 2)].toFixed(1)} | ${ms.at(-1).toFixed(1)} |`);
}
await server.close();
