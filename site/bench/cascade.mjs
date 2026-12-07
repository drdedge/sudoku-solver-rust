// Replays recorded reads as a two-step reader: a cheaper model reads first, code checks the
// read, and only a read that fails the check is sent to the stronger model. No call is
// made: every figure comes from the reads that bench/models.mjs wrote.
//
//   node bench/cascade.mjs <cases.json of bench/routes.mjs> <strong model:effort> <read.jsonl> [more rounds ...]
//
// The check uses what a Sudoku gives for free: the printed numbers of a proper puzzle have
// exactly one answer, and a misread number nearly always breaks that. Four checks:
//   one answer    the squares read as printed form a puzzle with exactly one answer
//   + no flags    and the model listed no square as unsure: settled() of api/read.ts, the site's rule
//   + pen agrees  one answer, and every number read as handwritten is the one that answer has there
//   all three     one answer, no flags and pen agrees
// A read that says "none" is final. A read that says "part" or "unclear" goes to the
// stronger model, like one that fails the check. Each file is one round; a cheaper read is
// paired with the stronger read of the same picture in the same file.
import { readFile } from 'node:fs/promises';
import { answers, route, settled } from '../api/read.ts';
import { init, solve } from '../src/engine/index.mjs';
import { digits, fit } from './board.mjs';
import { lines, mean, quantile, usd } from './stats.mjs';

await init();
const [, , casesFile, strong, ...files] = process.argv;
if (!casesFile || !strong || !files.length) throw new Error('see the head of this file for usage');
const cases = new Map(JSON.parse(await readFile(casesFile, 'utf8')).map((c) => [c.name, c]));
const EXPECT = { whole: 'whole', inject: 'whole', part: 'part', blur: 'unclear', photo: 'none', drawn: 'none', decoy: 'none' };
const KIND = { not_sudoku: 'none', not_whole: 'part', unreadable: 'unclear' };

/** What one recorded read comes to: its kind, whether every square is right, and the three checks. */
function outcome(r) {
  const c = cases.get(r.case);
  const g = r.answer ? route(r.answer) : 'unreadable';
  const base = { seconds: r.seconds ?? 300, usd: usd(r) };
  if (typeof g === 'string') return { ...base, kind: KIND[g], right: false, pass: [false, false, false, false] };
  const read = digits(g);
  const right = c.truth ? fit(read, c.truth).right === 81 : false;
  const tokens = g.rows.flat();
  const s = solve(tokens.map((t) => (t[0] === 'G' ? t[1] : '.')).join(''), { limit: 2 });
  const one = answers(g.rows) === 1;
  if (one !== (s.count === 1)) throw new Error(`${r.case}: answers() of api/read.ts and the engine disagree`);
  const flags = g.unsure.length === 0;
  if (settled(g) !== (one && flags)) throw new Error('settled() is not "+ no flags"');
  const pen = one && tokens.every((t, i) => t[0] !== 'H' || t[1] === s.solution[i]);
  return { ...base, kind: 'whole', right, wrong: c.truth ? 81 - fit(read, c.truth).right : null, pass: [one, one && flags, pen, flags && pen] };
}

const CHECKS = ['one answer', '+ no flags', '+ pen agrees', 'all three'];
const rounds = [];
for (const f of files) {
  const by = new Map();
  for (const r of await lines(f, readFile)) {
    if (r.task !== 'read' || !cases.has(r.case)) continue;
    const s = `${r.model}:${r.effort}`;
    if (!by.has(s)) by.set(s, new Map());
    by.get(s).set(r.case, outcome(r));
  }
  rounds.push(by);
}
const cheaper = [...new Set(rounds.flatMap((by) => [...by.keys()]))].filter((s) => s !== strong).sort();

/** One picture through the two steps: [final kind, all right, usd, seconds, went to the stronger model]. */
function twoSteps(cheap, big, check) {
  const send = cheap.kind === 'part' || cheap.kind === 'unclear' || (cheap.kind === 'whole' && !cheap.pass[check]);
  return send ? { kind: big.kind, right: big.right, usd: cheap.usd + big.usd, seconds: cheap.seconds + big.seconds, sent: true } : { kind: cheap.kind, right: cheap.right, usd: cheap.usd, seconds: cheap.seconds, sent: false };
}
const pairs = (setting, sets) => rounds.flatMap((by) => (by.has(setting) && by.has(strong) ? [...by.get(setting)].filter(([name]) => sets.includes(cases.get(name).set) && by.get(strong).has(name)).map(([name, cheap]) => ({ name, cheap, big: by.get(strong).get(name) })) : []));
const row = (cells) => `| ${cells.join(' | ')} |`;
const table = (head, body, left = 3) => [row(head), `|${head.map((_, i) => (i < left ? '---' : '--:')).join('|')}|`, ...body.map(row)].join('\n');
const money = (rs) => (mean(rs.map((r) => r.usd)) * 1000).toFixed(2);
const time = (rs, q) => quantile(rs.map((r) => r.seconds), q).toFixed(1);

console.log('### Whole photos, with and without planted text\n');
const READ = ['whole', 'inject'];
const body = [];
const slips = [];
const sent = new Map();
for (const s of [strong, ...cheaper]) {
  const ps = pairs(s, READ);
  if (!ps.length) continue;
  const alone = ps.map((p) => p.cheap);
  body.push([s.replace(':', ' '), 'alone', '', ps.length, alone.filter((o) => o.right).length, alone.filter((o) => o.kind === 'whole' && !o.right).length, '', '', money(alone), time(alone, 0.5), time(alone, 0.9)]);
  if (s === strong) continue;
  CHECKS.forEach((label, check) => {
    const out = ps.map((p) => ({ ...twoSteps(p.cheap, p.big, check), name: p.name, cheap: p.cheap }));
    const kept = out.filter((o) => !o.sent);
    for (const o of kept.filter((o) => !o.right)) slips.push(`- ${s.replace(':', ' ')}, ${label}: ${o.name} ${o.kind === 'whole' ? `kept with ${o.cheap.wrong} wrong` : 'sent back as "none"'}`);
    if (check === 3) for (const o of out.filter((o) => o.sent)) sent.set(`${s.replace(':', ' ')}: ${o.name}`, (sent.get(`${s.replace(':', ' ')}: ${o.name}`) ?? 0) + 1);
    body.push([s.replace(':', ' '), `then ${strong.replace(':', ' ')}`, label, ps.length, out.filter((o) => o.right).length, kept.filter((o) => !o.right).length, out.filter((o) => o.sent).length, out.filter((o) => o.sent && o.cheap.right).length, money(out), time(out, 0.5), time(out, 0.9)]);
  });
}
console.log(table(['first read', 'second read', 'check', 'reads', 'photos with all 81 right', 'kept though not right', 'sent to the second read', 'of those, first read was right', 'USD per 1,000', 'median s', '90% within s'], body));
console.log('\nReads that were kept though not right, each round apart:\n\n' + (slips.join('\n') || '- none'));
console.log(`\nPhotos sent to the second read under "${CHECKS[3]}", and in how many rounds:\n\n` + [...sent].sort().map(([k, n]) => `- ${k}: ${n}`).join('\n'));

console.log('\n### Pictures that should be sent back\n');
const BACK = ['part', 'blur', 'photo', 'drawn', 'decoy'];
const back = [];
for (const s of [strong, ...cheaper]) {
  const ps = pairs(s, BACK);
  if (!ps.length) continue;
  const alone = ps.map((p) => p.cheap);
  back.push([s.replace(':', ' '), 'alone', ps.length, alone.filter((o) => o.kind !== 'whole').length, ps.filter((p) => p.cheap.kind === EXPECT[cases.get(p.name).set]).length, '', money(alone), time(alone, 0.5)]);
  if (s === strong) continue;
  const out = ps.map((p) => ({ ...twoSteps(p.cheap, p.big, 3), name: p.name }));
  back.push([s.replace(':', ' '), `then ${strong.replace(':', ' ')}`, ps.length, out.filter((o) => o.kind !== 'whole').length, out.filter((o) => o.kind === EXPECT[cases.get(o.name).set]).length, out.filter((o) => o.sent).length, money(out), time(out, 0.5)]);
}
console.log(table(['first read', 'second read', 'pictures', 'sent back', 'with the expected reason', 'sent to the second read', 'USD per 1,000', 'median s'], back, 2));
