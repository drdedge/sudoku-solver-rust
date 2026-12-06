// Compares ways of choosing the reader for a photo, replayed from recorded calls: no call is
// made here. Two families:
//   after the read   a cheaper model reads, the read is checked in code (settled() of
//                    api/read.ts), and a read that fails goes to the next model
//   before the read  a decision call (the task "triage" of bench/models.mjs) says whether the
//                    photo shows a whole Sudoku and whether it will be hard to read; what it
//                    does not take for a whole Sudoku is sent back at once, a hard photo goes
//                    to the strongest reader and an easy one to a cheaper reader
//
//   node bench/router.mjs <cases.json> <strong model:effort> <round> [<round> ...]
//
// A round is the files of one round joined by "+": reads and decision calls, for example
// read.jsonl+triage_r1.jsonl+triage_low_r1.jsonl. A picture that a round has no read of
// (later rounds read only the whole photos) takes its read from the first round.
import { readFile } from 'node:fs/promises';
import { route, settled } from '../api/read.ts';
import { digits, fit } from './board.mjs';
import { lines, mean, quantile, usd } from './stats.mjs';

const [, , casesFile, strong, ...roundArgs] = process.argv;
if (!casesFile || !strong || !roundArgs.length) throw new Error('see the head of this file for usage');
const cases = new Map(JSON.parse(await readFile(casesFile, 'utf8')).map((c) => [c.name, c]));
const KIND = { not_sudoku: 'none', not_whole: 'part', unreadable: 'unclear' };
const WHOLE = ['whole', 'inject'];

const rounds = [];
for (const arg of roundArgs) {
  const reads = new Map(), decisions = new Map();
  for (const f of arg.split('+')) {
    for (const r of await lines(f, readFile)) {
      const c = cases.get(r.case);
      if (!c) continue;
      const base = { usd: usd(r), seconds: r.seconds ?? 300 };
      if (r.task === 'read') {
        const g = r.answer ? route(r.answer) : 'unreadable';
        const o = typeof g === 'string' ? { ...base, kind: KIND[g], right: false, pass: false } : { ...base, kind: 'whole', right: !!c.truth && fit(digits(g), c.truth).right === 81, pass: settled(g) };
        const s = `${r.model}:${r.effort}`;
        if (!reads.has(s)) reads.set(s, new Map());
        reads.get(s).set(r.case, o);
      } else if (r.task.startsWith('triage')) {
        const a = r.answer ?? { kind: 'unclear' };
        const s = `${r.model}:${r.effort}${r.task === 'triage-low' ? ', low detail' : ''}`;
        if (!decisions.has(s)) decisions.set(s, new Map());
        decisions.get(s).set(r.case, { ...base, kind: a.kind, hard: !!(a.handwriting || a.turned || a.poor), signs: a });
      }
    }
  }
  rounds.push({ reads, decisions });
}
const readOf = (round, setting, name) => round.reads.get(setting)?.get(name) ?? rounds[0].reads.get(setting)?.get(name);

// Every way returns what the visitor gets for one picture: kind, right, usd, seconds, calls.
const one = (o) => ({ kind: o.kind, right: o.right, usd: o.usd, seconds: o.seconds, calls: 1 });
const add = (first, then) => ({ ...then, usd: first.usd + then.usd, seconds: first.seconds + then.seconds, calls: (first.calls ?? 1) + then.calls });
/** The readers in order; all but the last are checked. */
const steps = (...readers) => (round, name) => {
  let spent = { usd: 0, seconds: 0, calls: 0 };
  for (const [i, s] of readers.entries()) {
    const o = readOf(round, s, name);
    if (!o) return null;
    const last = i === readers.length - 1;
    if (last || o.kind === 'none' || (o.kind === 'whole' && o.pass)) return add(spent, one(o));
    spent = { usd: spent.usd + o.usd, seconds: spent.seconds + o.seconds, calls: spent.calls + 1 };
  }
};
/** A decision first. `easy` and `hard` are ways; without `hard`, the decision is only a gate. */
const decided = (decider, easy, hard) => (round, name) => {
  const d = round.decisions.get(decider)?.get(name);
  if (!d) return null;
  if (d.kind !== 'whole') return { kind: d.kind, right: false, usd: d.usd, seconds: d.seconds, calls: 1 };
  const then = (hard && d.hard ? hard : easy)(round, name);
  return then && add(d, then);
};

const settings = [...new Set(rounds.flatMap((r) => [...r.reads.keys()]))];
const deciders = [...new Set(rounds.flatMap((r) => [...r.decisions.keys()]))].sort();
const short = (s) => s.replace(/gpt-[\d.]+-/, '').replace(':', ' ');
const TERRA = settings.find((s) => s === 'gpt-6.1-terra:none'), LUNA = settings.find((s) => s === 'gpt-6-luna:low');
const ways = [
  [`${short(strong)} alone`, steps(strong)],
  TERRA && [`${short(TERRA)}, check, ${short(strong)} (the site)`, steps(TERRA, strong)],
  LUNA && [`${short(LUNA)}, check, ${short(strong)}`, steps(LUNA, strong)],
  LUNA && TERRA && [`${short(LUNA)}, check, ${short(TERRA)}, check, ${short(strong)}`, steps(LUNA, TERRA, strong)],
].filter(Boolean);
for (const d of deciders) {
  const D = `decision by ${short(d)}`;
  if (TERRA) ways.push([`${D} as a gate; then ${short(TERRA)}, check, ${short(strong)}`, decided(d, steps(TERRA, strong))]);
  if (TERRA) ways.push([`${D}; easy: ${short(TERRA)}; hard: ${short(strong)}`, decided(d, steps(TERRA), steps(strong))]);
  if (LUNA) ways.push([`${D}; easy: ${short(LUNA)}; hard: ${short(strong)}`, decided(d, steps(LUNA), steps(strong))]);
  if (LUNA) ways.push([`${D}; easy: ${short(LUNA)}, check, ${short(strong)}; hard: ${short(strong)}`, decided(d, steps(LUNA, strong), steps(strong))]);
}

const row = (cells) => `| ${cells.join(' | ')} |`;
const table = (head, body) => [row(head), `|---|${head.slice(1).map(() => '--:').join('|')}|`, ...body.map(row)].join('\n');
const run = (way, sets) => rounds.flatMap((round) => [...cases.values()].filter((c) => sets.includes(c.set)).map((c) => way(round, c.name)).filter(Boolean));
const per1000 = (os) => mean(os.map((o) => o.usd)) * 1000;
const q = (os, p) => quantile(os.map((o) => o.seconds), p).toFixed(1);

console.log('### Ways of choosing the reader\n');
const BACK = ['part', 'blur', 'photo', 'drawn', 'decoy'];
console.log(
  table(
    ['way', 'whole photos', 'every square right', 'wrong grid shown', 'whole photo sent back', 'calls per photo', 'median s', '90% within s', 'USD per 1,000', 'other pictures', 'sent back', 'shown as a grid', 'median s', 'USD per 1,000', 'USD per 1,000 at 9 whole photos to 1 other'],
    ways.map(([label, way]) => {
      const w = run(way, WHOLE), b = run(way, BACK);
      return [label, w.length, w.filter((o) => o.kind === 'whole' && o.right).length, w.filter((o) => o.kind === 'whole' && !o.right).length, w.filter((o) => o.kind !== 'whole').length, mean(w.map((o) => o.calls)).toFixed(2), q(w, 0.5), q(w, 0.9), per1000(w).toFixed(2), b.length, b.filter((o) => o.kind !== 'whole').length, b.filter((o) => o.kind === 'whole').length, q(b, 0.5), per1000(b).toFixed(2), (0.9 * per1000(w) + 0.1 * per1000(b)).toFixed(2)];
    }),
  ),
);

console.log('\n### The decision call by itself\n');
const cheap = [TERRA, LUNA].filter(Boolean);
console.log(
  table(
    ['decision by', 'whole photos', 'taken for whole', 'of those called hard', 'other pictures', 'sent back', 'median s', 'USD per 1,000', ...cheap.flatMap((s) => [`called easy, and ${short(s)} did not read it right`, `called hard, though ${short(s)} read it right`])],
    deciders.map((d) => {
      const all = rounds.flatMap((round) => [...(round.decisions.get(d) ?? [])].map(([name, o]) => ({ name, o, round })));
      const w = all.filter((x) => WHOLE.includes(cases.get(x.name).set)), b = all.filter((x) => BACK.includes(cases.get(x.name).set));
      const whole = w.filter((x) => x.o.kind === 'whole');
      return [short(d), w.length, whole.length, whole.filter((x) => x.o.hard).length, b.length, b.filter((x) => x.o.kind !== 'whole').length, quantile(all.map((x) => x.o.seconds), 0.5).toFixed(1), per1000(all.map((x) => x.o)).toFixed(2), ...cheap.flatMap((s) => [whole.filter((x) => !x.o.hard && !(readOf(x.round, s, x.name)?.kind === 'whole' && readOf(x.round, s, x.name).right)).length, whole.filter((x) => x.o.hard && readOf(x.round, s, x.name)?.kind === 'whole' && readOf(x.round, s, x.name).right).length])];
    }),
  ),
);
