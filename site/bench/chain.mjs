// Turns one model's reads of the whole photos into positions for the guidance task, so that
// reading and hinting can be measured as two calls in a row.
//
//   node bench/chain.mjs <cases.json> <read.jsonl> gpt-6.2-sol:low > chain.json
//
// "position" is the grid as that model read it; "truth" and "solution" are the label's, turned
// the way the model returned the grid. Photos of finished puzzles are left out.
import { readFile } from 'node:fs/promises';
import { route } from '../api/read.ts';
import { init, solve } from '../src/engine/index.mjs';
import { digits, fit } from './board.mjs';
import { lines, usd } from './stats.mjs';

await init();
const [, , casesFile, readFile_, setting] = process.argv;
const cases = new Map(JSON.parse(await readFile(casesFile, 'utf8')).map((c) => [c.name, c]));
const out = [];
for (const r of await lines(readFile_, readFile)) {
  const c = cases.get(r.case);
  if (c.set !== 'whole' || `${r.model}:${r.effort}` !== setting || !c.truth.includes('0')) continue;
  const grid = r.answer && route(r.answer);
  if (!grid || typeof grid === 'string') {
    out.push({ name: r.case, set: 'chain', position: null, read_seconds: r.seconds, read_usd: usd(r) });
    continue;
  }
  const read = digits(grid);
  const best = fit(read, c.truth);
  const truth = best.truth.replace(/0/g, '.');
  const solved = solve(truth, { limit: 2 });
  if (solved.count !== 1) throw new Error(`${r.case}: the label has ${solved.count} answers`);
  out.push({
    name: r.case,
    set: 'chain',
    position: read.replace(/0/g, '.'),
    puzzle: grid.rows.flat().map((t) => (t[0] === 'G' ? t[1] : '.')).join(''),
    truth,
    solution: solved.solution,
    read_right: best.right,
    read_seconds: r.seconds,
    read_usd: usd(r),
  });
}
console.log(JSON.stringify(out, null, 1));
