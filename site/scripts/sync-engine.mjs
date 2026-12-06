// Copies the WebAssembly solver from ../engine/npm into src/engine, and writes
// public/licenses.txt, which must ship with the .wasm files (MIT and BSD-2-Clause notices).
// Run after the engine changes: npm run sync:engine
import { copyFile, readFile, writeFile } from 'node:fs/promises';

const from = new URL('../../engine/npm/', import.meta.url);
const to = new URL('../src/engine/', import.meta.url);
for (const f of ['index.mjs', 'sudoku_engine.simd.wasm', 'sudoku_engine.nosimd.wasm']) {
  await copyFile(new URL(f, from), new URL(f, to));
}

const notices = [];
for (const f of ['LICENSE', 'LICENSE-tdoku', 'LICENSE-hydrosudoku', 'LICENSE-sudoku-race']) {
  notices.push(`===== ${f} =====\n\n${(await readFile(new URL(f, from), 'utf8')).trim()}\n`);
}
const head = `Open-source notices for Sudoku Nudge

The solver in this site (sudoku_engine.*.wasm) is apex, under the MIT licence. It contains
code ported from tdoku, tdoku pull request #14, hydrosudoku and Sudoku Race. All four
licence notices follow. The typeface is Inter (SIL Open Font License 1.1,
https://github.com/rsms/inter). Photographs: Bozhin Karaivanov and Richard Bell, published
on Unsplash under the Unsplash License.

`;
await writeFile(new URL('../public/licenses.txt', import.meta.url), head + notices.join('\n'));
console.log('engine and notices synced');
