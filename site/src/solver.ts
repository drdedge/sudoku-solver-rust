// The fast solver (`apex`, WebAssembly) proves that the printed numbers have exactly one
// answer. Until it has loaded, or where WebAssembly is unavailable, the coach's own
// JavaScript solver gives the same answers more slowly.

import { SudokuEngine } from './coach/engine.js';
import { init, simdSupported, solve as wasmSolve } from './engine/index.mjs';
import scalarUrl from './engine/sudoku_engine.nosimd.wasm?url';
import simdUrl from './engine/sudoku_engine.simd.wasm?url';

let ready = false;

export async function loadSolver(): Promise<void> {
  const simd = simdSupported();
  const response = await fetch(simd ? simdUrl : scalarUrl);
  if (!response.ok) throw new Error(`solver module: HTTP ${response.status}`);
  await init({ simd, bytes: await response.arrayBuffer() });
  ready = true;
}

/** Up to two solutions: count 1 means the puzzle is a proper one. */
export function solve(puzzle: string): { solution: string | null; count: number } {
  return ready ? wasmSolve(puzzle, { limit: 2 }) : SudokuEngine.solve(puzzle, { limit: 2 });
}
