export interface Step {
  /** Square the step is about, 0 to 80. */
  cell: number;
  /** Number to place, or 0 when the step only rules numbers out. */
  digit: number;
  tech: string;
  why: string;
  ev: { type: string; key?: string; digit?: number; box?: number; line?: { kind: string; index: number } };
  focus: { area: number[]; why: number[]; target: number[]; spots: number[]; ruled: number[]; notes?: [number, number][] };
  text: { title: string; nudge: string[]; look: string[]; answer: string[]; name: string; lesson: string[] };
  /** Indexes of earlier steps this one relies on. */
  needs: number[];
}

export interface Solved {
  solution: string | null;
  count: number;
  guesses: number;
  nodes: number;
}

export const SudokuEngine: {
  solve(puzzle: string, opts?: { level?: number; limit?: number }): Solved;
  explain(puzzle: string, opts?: { solution?: string | null; untilPlacement?: boolean; basicOnly?: boolean }): Step[];
  words: {
    rowName(row: number): string;
    squareName(cell: number): string;
    ref(cell: number): string;
    andList(items: string[]): string;
  };
};
