import { existsSync, readFileSync } from 'node:fs';
import { expect, test } from 'vitest';
import { SudokuEngine } from '../src/coach/engine.js';
import { init, solve } from '../src/engine/index.mjs';
import { EXAMPLES } from '../src/examples';

const here = (path: string) => new URL(path, import.meta.url);

for (const build of ['simd', 'nosimd'] as const) {
  test(`the ${build} WebAssembly solver and the coach's solver agree on every example`, async () => {
    await init({ simd: build === 'simd', bytes: readFileSync(here(`../src/engine/sudoku_engine.${build}.wasm`)) });
    for (const p of EXAMPLES) {
      const fast = solve(p, { limit: 2 });
      expect(fast.count).toBe(1);
      expect(fast.solution).toBe(SudokuEngine.solve(p, { limit: 2 }).solution);
    }
    expect(solve('.'.repeat(81), { limit: 2 }).count).toBe(2);
    expect(solve('11' + '.'.repeat(79), { limit: 2 }).count).toBe(0);
  });
}

test('the copy of the solver in src/engine matches engine/npm', () => {
  for (const f of ['index.mjs', 'sudoku_engine.simd.wasm', 'sudoku_engine.nosimd.wasm']) {
    const source = here(`../../engine/npm/${f}`);
    if (!existsSync(source)) return; // deployed without the rest of the repository
    expect(readFileSync(here(`../src/engine/${f}`)).equals(readFileSync(source)), `${f}: run npm run sync:engine`).toBe(true);
  }
});
