// Scores the runs of bench/models.mjs and prints the tables of bench/README.md.
//
//   node bench/score.mjs read  <prepared folder>/cases.json <read.jsonl>
//   node bench/score.mjs guide bench/positions.json <guide.jsonl>
//
// Reading: an answer goes through tidy() of api/read.ts, as on the site. The labels of the
// photos are upright, the photos often are not, so an answer is compared with the label
// turned each of four ways and the best fit counts; "sideways" counts photos whose best fit
// is not upright. On the hand-filled photos, "printed alone solve it" counts answers whose
// squares read as printed form a puzzle with exactly one answer that agrees with the label:
// that is what the site's coach relies on. Guidance: the number is checked against the puzzle's answer and the
// stated reason against the board (bench/board.mjs).
import { readFile } from 'node:fs/promises';
import { tidy } from '../api/read.ts';
import { init, solve } from '../src/engine/index.mjs';
import { holds, rotate } from './board.mjs';

await init();

// USD per million tokens (input, output), standard tier, from developers.openai.com/api/docs/pricing on 2026-12-06.
const PRICE = { 'gpt-6.2-astra': [8, 40], 'gpt-6.2-sol': [2, 10], 'gpt-6.1-terra': [1, 5], 'gpt-6-luna': [0.1, 0.5] };

const [, , task, casesFile, runFile] = process.argv;
const cases = new Map(JSON.parse(await readFile(casesFile, 'utf8')).map((c) => [c.name, c]));
const runs = (await readFile(runFile, 'utf8')).split('\n').filter(Boolean).map((l) => JSON.parse(l));
const groups = new Map();
for (const r of runs) {
  const set = cases.get(r.case).set;
  for (const key of task === 'read' ? [`${set}|${r.model}|${r.effort}`, `all|${r.model}|${r.effort}`] : [`${set}|${r.model}|${r.effort}`]) groups.set(key, [...(groups.get(key) ?? []), r]);
}
const sum = (a) => a.reduce((x, y) => x + y, 0);
const mean = (a) => (a.length ? sum(a) / a.length : NaN);
const quantile = (a, q) => [...a].sort((x, y) => x - y)[Math.min(a.length - 1, Math.floor(q * a.length))];
const cost = (rs) => mean(rs.filter((r) => r.input_tokens).map((r) => (r.input_tokens * PRICE[r.model][0] + r.output_tokens * PRICE[r.model][1]) / 1e6));
const common = (rs) =>
  `${quantile(rs.map((r) => r.seconds ?? 300), 0.5).toFixed(1)} | ${quantile(rs.map((r) => r.seconds ?? 300), 0.9).toFixed(1)} | ` +
  `${mean(rs.map((r) => r.input_tokens ?? 0)).toFixed(0)} | ${mean(rs.map((r) => r.output_tokens ?? 0)).toFixed(0)} | ${mean(rs.map((r) => r.reasoning_tokens ?? 0)).toFixed(0)} | ${(cost(rs) * 1000).toFixed(2)}`;
const sets = [...new Set([...cases.values()].map((c) => c.set)), ...(task === 'read' ? ['all'] : [])];
const size = (set) => [...cases.values()].filter((c) => set === 'all' || c.set === set).length;

if (task === 'read') {
  const sideways = new Map();
  for (const set of sets) {
    console.log(`\n### ${set} (${size(set)} photos)\n`);
    console.log('| model | effort | photos answered | squares right | photos with all 81 right | wrong squares | of those not flagged | flagged though right | printed taken for handwriting | printed alone solve it | median s | 90% within s | tokens in | out | of which reasoning | USD per 1,000 photos |');
    console.log('|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|');
    for (const [key, rs] of groups) {
      const [s, model, effort] = key.split('|');
      if (s !== set) continue;
      let answered = 0, right = 0, total = 0, perfect = 0, wrong = 0, silent = 0, alarms = 0, kind = 0, solves = 0;
      for (const r of rs) {
        const truth = cases.get(r.case).truth;
        total += 81;
        const grid = r.answer && tidy(r.answer);
        if (!grid) continue;
        answered++;
        const read = grid.rows.flat().map((t) => (/^[GH]/.test(t) ? t[1] : '0')).join('');
        let best = -1, turned = truth, turn = 0;
        for (let k = 0, t = truth; k < 4; k++, t = rotate(t)) {
          const n = [...t].filter((ch, i) => ch === read[i]).length;
          if (n > best) [best, turned, turn] = [n, t, k];
        }
        if (set !== 'all') sideways.set(r.case, [...(sideways.get(r.case) ?? []), turn]);
        right += best;
        if (best === 81) perfect++;
        const printed = solve(grid.rows.flat().map((t) => (t[0] === 'G' ? t[1] : '.')).join(''), { limit: 2 });
        if (printed.count === 1 && [...turned].every((ch, i) => ch === '0' || ch === printed.solution[i])) solves++;
        const unsure = new Set(grid.unsure.map(([a, b]) => (a - 1) * 9 + b - 1));
        for (let i = 0; i < 81; i++) {
          if (turned[i] !== read[i]) {
            wrong++;
            if (!unsure.has(i)) silent++;
          } else if (unsure.has(i)) alarms++;
          if (cases.get(r.case).set === 'printed' && set === 'printed' && turned[i] !== '0' && turned[i] === read[i] && grid.rows.flat()[i][0] === 'H') kind++;
        }
      }
      console.log(`| ${model} | ${effort} | ${answered} of ${rs.length} | ${right} of ${total} (${((100 * right) / total).toFixed(2)}%) | ${perfect} | ${wrong} | ${silent} | ${alarms} | ${set === 'printed' ? kind : ''} | ${set === 'filled' ? solves : ''} | ${common(rs)} |`);
    }
  }
  const turns = [...sideways.values()].map((t) => quantile(t, 0.5));
  console.log(`\nPhotos whose best fit is not upright (median over the model settings): ${turns.filter((t) => t !== 0).length} of ${turns.length}.`);
} else {
  for (const set of sets) {
    console.log(`\n### ${set} (${size(set)} positions)\n`);
    console.log('| model | effort | answered | right number and the stated reason holds | right number, reason does not hold or "other" | wrong number | not an empty square | median s | 90% within s | tokens in | out | of which reasoning | USD per 1,000 hints |');
    console.log('|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|');
    for (const [key, rs] of groups) {
      const [s, model, effort] = key.split('|');
      if (s !== set) continue;
      let answered = 0, good = 0, lucky = 0, wrong = 0, invalid = 0;
      for (const r of rs) {
        const c = cases.get(r.case), a = r.answer;
        if (!a) continue;
        answered++;
        const i = (a.row - 1) * 9 + a.column - 1;
        if (!(a.row >= 1 && a.row <= 9 && a.column >= 1 && a.column <= 9) || c.position[i] !== '.') invalid++;
        else if (c.solution[i] !== String(a.number)) wrong++;
        else if (holds(c.position, i, a.number, a.reason)) good++;
        else lucky++;
      }
      console.log(`| ${model} | ${effort} | ${answered} of ${rs.length} | ${good} | ${lucky} | ${wrong} | ${invalid} | ${common(rs)} |`);
    }
  }
}
