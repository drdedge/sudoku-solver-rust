export interface SolveResult {
  /** First solution found, 81 digits, or null when count is 0. */
  solution: string | null;
  /** Number of solutions found, up to the limit. */
  count: number;
  nodes: number;
  guesses: number;
}
export function init(opts?: { simd?: boolean; engine?: string; bytes?: BufferSource }): Promise<{ simd: boolean; engines: string[] }>;
export function simdSupported(): boolean;
export function solve(puzzle: string, opts?: { limit?: number }): SolveResult;
