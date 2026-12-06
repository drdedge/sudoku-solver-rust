// Untimed: stride samples of 2,000 puzzles (every floor(n/2000)-th puzzle, starting at index stride/2)
// of the large datasets, as a check that "the first 2,000" is not a special subset.   node stride.mjs
import fs from 'node:fs';
import path from 'node:path';
const K = path.dirname(new URL(import.meta.url).pathname);
const D = '/home/user/sudoku-solver-rust/third_party/tdoku/data/';
for (const [out, f] of [['kags', 'puzzles0_kaggle'], ['unbs', 'puzzles1_unbiased'], ['k17s', 'puzzles2_17_clue'], ['h1905s', 'puzzles5_forum_hardest_1905_11+'], ['sergs', 'puzzles7_serg_benchmark'], ['gens', 'puzzles8_gen_puzzles'], ['h1905fs', 'puzzles4_forum_hardest_1905']]) {
  const lines = fs.readFileSync(D + f, 'latin1').split('\n').filter((l) => l.length >= 81 && l[0] !== '#').map((l) => l.slice(0, 81));
  const stride = Math.floor(lines.length / 2000);
  const pick = [];
  for (let i = stride >> 1; i < lines.length && pick.length < 2000; i += stride) pick.push(lines[i]);
  fs.writeFileSync(path.join(K, out + '.txt'), pick.join('\n') + '\n');
  console.log(out, lines.length, 'stride', stride, pick.length);
}
