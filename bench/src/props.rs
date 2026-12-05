//! Property-test corpus generator. Produces puzzles of known *kinds*; the expected answer
//! for each comes from `sbench golden` (count with limit 2 + referee-checked solution),
//! and every solver must then agree with it.
//!
//! Kinds (one per output line, tagged in a parallel `.kinds` file):
//!   unique      random valid grid, clues removed in random order while the solution stays unique
//!   loose       random valid grid with k random clues kept (may have 1 or many solutions)
//!   multi       a `unique` puzzle with further clues removed (2+ solutions), incl. empty grid
//!   conflict    two equal clues in one row/column/box (no solution, visible contradiction)
//!   deep0       a `unique` puzzle with one clue changed to a digit that is NOT directly
//!               conflicting (almost always no solution, contradiction found only by search)
//!   full        complete valid grid (81 clues)
//!   fullbad     complete grid with two cells of a row swapped across boxes (no solution)

use crate::Args;
use std::io::Write;
use sudoku_engine::grid::Rng;
use sudoku_engine::Solver;

fn random_grid(rng: &mut Rng) -> [u8; 81] {
    fn fill(g: &mut [u8; 81], rows: &mut [u16; 9], cols: &mut [u16; 9], boxes: &mut [u16; 9], rng: &mut Rng) -> bool {
        // most-constrained empty cell
        let (mut best, mut bm, mut bn) = (99, 0u16, 10);
        for i in 0..81 {
            if g[i] == 0 {
                let m = 0x1ff & !(rows[i / 9] | cols[i % 9] | boxes[i / 27 * 3 + i % 9 / 3]);
                let n = m.count_ones();
                if n < bn {
                    best = i;
                    bm = m;
                    bn = n;
                }
            }
        }
        if best == 99 {
            return true;
        }
        let mut ds: Vec<u8> = (0..9).filter(|d| bm >> d & 1 == 1).collect();
        rng.shuffle(&mut ds);
        let (r, c, b) = (best / 9, best % 9, best / 27 * 3 + best % 9 / 3);
        for d in ds {
            let bit = 1u16 << d;
            g[best] = d + 1;
            rows[r] |= bit;
            cols[c] |= bit;
            boxes[b] |= bit;
            if fill(g, rows, cols, boxes, rng) {
                return true;
            }
            rows[r] &= !bit;
            cols[c] &= !bit;
            boxes[b] &= !bit;
        }
        g[best] = 0;
        false
    }
    let mut g = [0u8; 81];
    // seed the first row randomly so grids are spread over the space
    let mut first = [1u8, 2, 3, 4, 5, 6, 7, 8, 9];
    rng.shuffle(&mut first);
    let (mut rows, mut cols, mut boxes) = ([0u16; 9], [0u16; 9], [0u16; 9]);
    for c in 0..9 {
        g[c] = first[c];
        let bit = 1u16 << (first[c] - 1);
        rows[0] |= bit;
        cols[c] |= bit;
        boxes[c / 3] |= bit;
    }
    assert!(fill(&mut g, &mut rows, &mut cols, &mut boxes, rng));
    let mut out = [0u8; 81];
    for i in 0..81 {
        out[i] = b'0' + g[i];
    }
    out
}

pub fn generate(a: &Args) {
    let seed: u64 = a.num("seed", 20261205);
    let n: usize = a.num("n", 1000); // per kind
    let out = a.req("out");
    let mut rng = Rng::new(seed);
    let mut solver = sudoku_engine::faithful::Faithful::new();
    let mut scratch = [0u8; 81];
    let mut puzzles: Vec<([u8; 81], &'static str)> = Vec::new();

    let mut unique = Vec::new();
    for _ in 0..n {
        let grid = random_grid(&mut rng);
        puzzles.push((grid, "full"));
        // fullbad: swap two different digits of one row that sit in different boxes
        let mut bad = grid;
        let r = rng.below(9);
        bad.swap(r * 9, r * 9 + 3 + rng.below(6));
        puzzles.push((bad, "fullbad"));
        // loose: keep k random clues
        let k = 17 + rng.below(30);
        let mut order: Vec<usize> = (0..81).collect();
        rng.shuffle(&mut order);
        let mut loose = [b'.'; 81];
        for &i in &order[..k] {
            loose[i] = grid[i];
        }
        puzzles.push((loose, "loose"));
        // unique: greedy removal keeping uniqueness, stopped at a random clue count so
        // we cover easy through minimal puzzles
        let floor = 17 + rng.below(20);
        let mut p = grid;
        let mut clues = 81;
        for &i in &order {
            if clues <= floor {
                break;
            }
            let keep = p[i];
            p[i] = b'.';
            if solver.solve(&p, 2, &mut scratch) != 1 {
                p[i] = keep;
            } else {
                clues -= 1;
            }
        }
        unique.push(p);
        puzzles.push((p, "unique"));
    }
    for p in &unique {
        // multi: remove 1..8 more clues
        let mut m = *p;
        let clue_cells: Vec<usize> = (0..81).filter(|&i| m[i] != b'.').collect();
        for _ in 0..1 + rng.below(8) {
            m[clue_cells[rng.below(clue_cells.len())]] = b'.';
        }
        puzzles.push((m, "multi"));
        // conflict: copy a clue onto an empty peer cell in the same row
        let mut c = *p;
        let src = clue_cells[rng.below(clue_cells.len())];
        let row = src / 9;
        let empties: Vec<usize> = (0..9).map(|k| row * 9 + k).filter(|&i| c[i] == b'.').collect();
        if !empties.is_empty() {
            c[empties[rng.below(empties.len())]] = c[src];
            puzzles.push((c, "conflict"));
        }
        // deep0: change one clue to a digit none of its peers shows as a clue
        let mut d = *p;
        for _ in 0..50 {
            let i = clue_cells[rng.below(clue_cells.len())];
            let mut seen = 0u16;
            for j in 0..81 {
                let peer = j / 9 == i / 9 || j % 9 == i % 9 || (j / 27 == i / 27 && j % 9 / 3 == i % 9 / 3);
                if peer && d[j] != b'.' {
                    seen |= 1 << (d[j] - b'1');
                }
            }
            let free: Vec<u8> = (0..9).filter(|k| seen >> k & 1 == 0).collect();
            if !free.is_empty() {
                d[i] = b'1' + free[rng.below(free.len())];
                puzzles.push((d, "deep0"));
                break;
            }
        }
    }
    puzzles.push(([b'.'; 81], "multi")); // the empty grid
    let mut one = [b'.'; 81];
    one[40] = b'5';
    puzzles.push((one, "multi"));

    let mut f = std::io::BufWriter::new(std::fs::File::create(&out).unwrap());
    let mut k = std::io::BufWriter::new(std::fs::File::create(format!("{out}.kinds")).unwrap());
    writeln!(f, "# property-test corpus: sbench props --seed {seed} --n {n}").unwrap();
    for (p, kind) in &puzzles {
        f.write_all(p).unwrap();
        f.write_all(b"\n").unwrap();
        writeln!(k, "{kind}").unwrap();
    }
    eprintln!("wrote {} puzzles to {out}", puzzles.len());
}
