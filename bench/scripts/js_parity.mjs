// Print, for every puzzle of a dataset, engine.js's answer in the same format as
// `sbench solve`: `solution count - candidates_tried` (engine.js has no branch-node
// counter, so that column is '-').  Usage: node js_parity.mjs <dataset> <limit>
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const E = require('../../baseline/engine.js');
const [file, limit] = [process.argv[2], +(process.argv[3] ?? 2)];
const out = [];
for (const line of readFileSync(file, 'latin1').split('\n')) {
  if (line.length < 81 || line[0] === '#') continue;
  const r = E.solve(line.slice(0, 81), { limit });
  out.push(`${r.count >= 1 ? r.solution : '-'} ${r.count} - ${r.guesses}`);
}
process.stdout.write(out.join('\n') + '\n');
