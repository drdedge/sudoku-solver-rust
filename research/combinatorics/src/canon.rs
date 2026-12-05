//! Idea 5: how many puzzles of a dataset are equivalent under the Sudoku symmetry group
//! (2 x 6^8 = 3,359,232 geometric transformations x 9! relabellings)?
//!
//! `canon --dataset D --golden G [--n N] [--selftest K]`
//! For unique-solution puzzles the canonical form is computed through the solution grid:
//! the grid is brought to its minlex form (first row 123456789; the remaining rows are then
//! forced for each of 2 x 1296 x 9 choices of transpose / column permutation / first row),
//! the same transformation carries the clue mask along, and ties (grid automorphisms) are
//! resolved by taking the smallest clue mask. Two puzzles get the same (grid, mask) pair
//! iff one is a transformed copy of the other. Puzzles without a unique solution are only
//! compared as literal strings.
use crate::{arg, arg_num, stride};
use std::collections::HashMap;
use sudoku_engine::grid::{Rng, Transform};

pub struct Canon {
    colperms: Vec<[usize; 9]>,
}

impl Canon {
    pub fn new() -> Self {
        const P: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
        let mut colperms = Vec::with_capacity(1296);
        for s in P {
            for a in P {
                for b in P {
                    for c in P {
                        let inner = [a, b, c];
                        let mut cp = [0usize; 9];
                        for i in 0..3 {
                            for j in 0..3 {
                                cp[i * 3 + j] = s[i] * 3 + inner[i][j];
                            }
                        }
                        colperms.push(cp);
                    }
                }
            }
        }
        Canon { colperms }
    }

    /// `sol`: digits 0..9 row-major; `clues`: bit r*9+c set if the cell is given.
    /// Returns (minlex grid, canonical clue mask, number of transformations reaching the grid).
    pub fn canon(&self, sol: &[u8; 81], clues: u128) -> ([u8; 81], u128, u32) {
        let mut best = [9u8; 81];
        let mut best_mask = u128::MAX;
        let mut ties = 0u32;
        for t in 0..2 {
            let mut g = [[0u8; 9]; 9];
            let mut given = [[false; 9]; 9];
            for r in 0..9 {
                for c in 0..9 {
                    let src = if t == 0 { r * 9 + c } else { c * 9 + r };
                    g[r][c] = sol[src];
                    given[r][c] = clues >> src & 1 != 0;
                }
            }
            for cp in &self.colperms {
                let c0 = cp[0];
                for r0 in 0..9 {
                    let mut map = [0u8; 9];
                    for j in 0..9 {
                        map[g[r0][cp[j]] as usize] = j as u8;
                    }
                    // row order: r0 first, the rest of its band by first cell, then the other
                    // two bands, each sorted by first cell, ordered by their smallest first cell
                    let key = |r: usize| map[g[r][c0] as usize];
                    let b0 = r0 / 3;
                    let mut ro = [r0; 9];
                    let (ra, rb) = (b0 * 3 + (r0 + 1) % 3, b0 * 3 + (r0 + 2) % 3);
                    (ro[1], ro[2]) = if key(ra) < key(rb) { (ra, rb) } else { (rb, ra) };
                    // prune on the second row before doing anything else
                    let mut state = 0i8; // 0 equal so far, -1 already smaller
                    let mut dead = false;
                    for i in 1..3 {
                        for j in 0..9 {
                            let x = map[g[ro[i]][cp[j]] as usize];
                            if state == 0 {
                                let y = best[i * 9 + j];
                                if x > y {
                                    dead = true;
                                    break;
                                }
                                if x < y {
                                    state = -1;
                                }
                            }
                        }
                        if dead {
                            break;
                        }
                    }
                    if dead {
                        continue;
                    }
                    let mut bands = [[0usize; 3]; 2];
                    let mut bi = 0;
                    for b in 0..3 {
                        if b == b0 {
                            continue;
                        }
                        let mut rs = [b * 3, b * 3 + 1, b * 3 + 2];
                        rs.sort_by_key(|&r| key(r));
                        bands[bi] = rs;
                        bi += 1;
                    }
                    if key(bands[0][0]) > key(bands[1][0]) {
                        bands.swap(0, 1);
                    }
                    ro[3..6].copy_from_slice(&bands[0]);
                    ro[6..9].copy_from_slice(&bands[1]);
                    let mut cand = [0u8; 81];
                    for j in 0..9 {
                        cand[j] = j as u8;
                    }
                    'rows: for i in 1..9 {
                        for j in 0..9 {
                            let x = map[g[ro[i]][cp[j]] as usize];
                            cand[i * 9 + j] = x;
                            if state == 0 && i >= 3 {
                                let y = best[i * 9 + j];
                                if x > y {
                                    dead = true;
                                    break 'rows;
                                }
                                if x < y {
                                    state = -1;
                                }
                            }
                        }
                    }
                    if dead {
                        continue;
                    }
                    let mut mask = 0u128;
                    for i in 0..9 {
                        for j in 0..9 {
                            if given[ro[i]][cp[j]] {
                                mask |= 1u128 << (i * 9 + j);
                            }
                        }
                    }
                    if state < 0 {
                        best = cand;
                        best_mask = mask;
                        ties = 1;
                    } else {
                        ties += 1;
                        best_mask = best_mask.min(mask);
                    }
                }
            }
        }
        (best, best_mask, ties)
    }
}

fn to_digits(s: &[u8; 81]) -> [u8; 81] {
    let mut o = [0u8; 81];
    for i in 0..81 {
        o[i] = s[i] - b'1';
    }
    o
}
fn clue_mask(p: &[u8]) -> u128 {
    (0..81).fold(0u128, |m, i| if (b'1'..=b'9').contains(&p[i]) { m | 1u128 << i } else { m })
}

fn summarize(label: &str, sizes: &mut Vec<u32>, n: usize) {
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    let in_multi: u32 = sizes.iter().filter(|&&s| s > 1).sum();
    println!(
        "  {label}: {} classes for {} puzzles ({:.2}% redundant); puzzles in classes of size >1: {} ({:.2}%); largest class {}",
        sizes.len(),
        n,
        100.0 * (n - sizes.len()) as f64 / n.max(1) as f64,
        in_multi,
        100.0 * in_multi as f64 / n.max(1) as f64,
        sizes.first().copied().unwrap_or(0)
    );
}

pub fn main(args: &[String]) {
    let puzzles = sbench::load_puzzles(&arg(args, "dataset").expect("--dataset"));
    let gold_txt = std::fs::read(arg(args, "golden").expect("--golden")).unwrap();
    let golden: Vec<(&[u8], u8)> = gold_txt.split(|&b| b == b'\n').filter(|l| l.len() >= 83).map(|l| (&l[..81], l[82] - b'0')).collect();
    assert_eq!(puzzles.len(), golden.len(), "golden does not match dataset");
    let idx = stride(puzzles.len(), arg_num(args, "n", 0usize));
    let cn = Canon::new();

    let selftest: usize = arg_num(args, "selftest", 0);
    if selftest > 0 {
        let mut rng = Rng::new(99);
        let mut checked = 0;
        for &i in idx.iter().filter(|&&i| golden[i].1 == 1).take(selftest) {
            let p: [u8; 81] = puzzles[i][..81].try_into().unwrap();
            let s: [u8; 81] = golden[i].0.try_into().unwrap();
            let a = cn.canon(&to_digits(&s), clue_mask(&p));
            for _ in 0..4 {
                let t = Transform::random(&mut rng);
                let (p2, s2) = (t.apply(&p), t.apply(&s));
                let b = cn.canon(&to_digits(&s2), clue_mask(&p2));
                assert!(a == b, "canonical form not invariant for puzzle {i}");
            }
            checked += 1;
        }
        println!("  selftest: canonical form invariant under 4 random transformations for {checked} puzzles");
    }

    let t0 = std::time::Instant::now();
    let mut literal: HashMap<[u8; 81], u32> = HashMap::new();
    let mut grids: HashMap<[u8; 81], u32> = HashMap::new();
    let mut cgrids: HashMap<[u8; 81], u32> = HashMap::new();
    let mut cpuz: HashMap<([u8; 81], u128), u32> = HashMap::new();
    let (mut unique, mut automorphic) = (0usize, 0usize);
    for &i in &idx {
        let p: [u8; 81] = puzzles[i][..81].try_into().unwrap();
        *literal.entry(p).or_default() += 1;
        if golden[i].1 != 1 {
            continue;
        }
        unique += 1;
        let s: [u8; 81] = golden[i].0.try_into().unwrap();
        *grids.entry(s).or_default() += 1;
        let (g, m, ties) = cn.canon(&to_digits(&s), clue_mask(&p));
        automorphic += (ties > 1) as usize;
        *cgrids.entry(g).or_default() += 1;
        *cpuz.entry((g, m)).or_default() += 1;
    }
    let secs = t0.elapsed().as_secs_f64();
    println!("dataset puzzles {} (unique-solution {}); canonicalisation {:.1} us/puzzle (untuned, one core)", idx.len(), unique, 1e6 * secs / unique.max(1) as f64);
    summarize("literal strings", &mut literal.values().copied().collect(), idx.len());
    if unique > 0 {
        summarize("solution grids (literal)", &mut grids.values().copied().collect(), unique);
        summarize("solution grids up to symmetry", &mut cgrids.values().copied().collect(), unique);
        summarize("puzzles up to symmetry", &mut cpuz.values().copied().collect(), unique);
        println!("  solution grids with a non-trivial automorphism: {automorphic}");
    }
}
