//! Idea 1: template (single-digit pattern) propagation on top of tdoku's propagation.
//!
//! A template is a placement of one digit in all nine rows/columns/boxes; there are
//! 6^6 = 46,656 of them. tdoku's band state (per digit: 6 configurations for each of the
//! 3 horizontal and 3 vertical bands) is exactly the *product-form* relaxation of the set
//! of live templates of that digit: a template is one configuration per band, and any
//! combination of six is a template. What a full template set adds is the correlation
//! between bands (every single-digit fish/chain pattern), and, at level 2, pairwise
//! disjointness between templates of different digits.
//!
//! This prototype measures the node-count benefit of that stronger propagation with
//! tdoku's branching rule unchanged: after every tdoku propagation fixpoint it removes
//! every candidate that lies on no live template of its digit (level 1), optionally also
//! every template that is disjoint from no live template of some other digit (level 2,
//! only between digits whose live lists have at most `PAIR_CAP` templates).
//!
//! Stats: branch_nodes = tdoku branch nodes; candidates_tried = branch arms propagated.
use crate::{arg, arg_num, stride};
use sudoku_engine::tdoku::lab::LabState;
use sudoku_engine::{Solver, Stats};

const PAIR_CAP: usize = 256;

#[derive(Default, Clone, Copy)]
pub struct Work {
    pub closures: u64,
    pub digit_enums: u64,
    pub templates_seen: u64,
    pub elims: u64,
    pub pair_checks: u64,
}

const STACK_COLS: [u16; 8] = [0, 0o007, 0o070, 0o077, 0o700, 0o707, 0o770, 0o777];

/// Enumerate the templates of one digit. `rows[r]` = columns where the digit is a candidate.
/// Marks `cover` with every cell on some template; optionally collects them (bit r*9+c).
fn enumerate(rows: &[u16; 9], r: usize, used: u16, band_stacks: usize, acc: u128, cover: &mut u128, list: &mut Option<&mut Vec<u128>>) -> u32 {
    if r == 9 {
        *cover |= acc;
        if let Some(l) = list {
            l.push(acc);
        }
        return 1;
    }
    let band_stacks = if r % 3 == 0 { 0 } else { band_stacks };
    let mut avail = rows[r] & !used & !STACK_COLS[band_stacks];
    let mut n = 0;
    while avail != 0 {
        let c = avail.trailing_zeros() as usize;
        avail &= avail - 1;
        n += enumerate(rows, r + 1, used | 1 << c, band_stacks | 1 << (c / 3), acc | 1u128 << (r * 9 + c), cover, list);
    }
    n
}

fn digit_rows(cells: &[u16; 81], d: usize) -> [u16; 9] {
    let mut rows = [0u16; 9];
    for r in 0..9 {
        for c in 0..9 {
            rows[r] |= (cells[r * 9 + c] >> d & 1) << c;
        }
    }
    rows
}

fn rows_mask(rows: &[u16; 9]) -> u128 {
    (0..9).fold(0u128, |m, r| m | (rows[r] as u128) << (r * 9))
}

/// Remove digit `d` from every cell in `dead`. False on contradiction.
fn eliminate(s: &mut LabState, d: usize, mut dead: u128, w: &mut Work) -> bool {
    while dead != 0 {
        let cell = dead.trailing_zeros() as usize;
        dead &= dead - 1;
        w.elims += 1;
        if !s.restrict_cell(cell, !(1u16 << d)) {
            return false;
        }
    }
    true
}

/// Template closure. Returns false on contradiction.
pub fn closure(s: &mut LabState, level: u8, w: &mut Work) -> bool {
    w.closures += 1;
    let mut lists: Vec<Vec<u128>> = if level >= 2 { vec![Vec::new(); 9] } else { Vec::new() };
    loop {
        let mut changed = false;
        let mut cells = s.cells();
        for d in 0..9 {
            let rows = digit_rows(&cells, d);
            let mut cover = 0u128;
            w.digit_enums += 1;
            let n = if level >= 2 {
                lists[d].clear();
                enumerate(&rows, 0, 0, 0, 0, &mut cover, &mut Some(&mut lists[d]))
            } else {
                enumerate(&rows, 0, 0, 0, 0, &mut cover, &mut None)
            };
            w.templates_seen += n as u64;
            if n == 0 {
                return false;
            }
            let dead = rows_mask(&rows) & !cover;
            if dead != 0 {
                if !eliminate(s, d, dead, w) {
                    return false;
                }
                changed = true;
                cells = s.cells();
            }
        }
        if !changed && level >= 2 {
            // pairwise compatibility between digits with short live lists
            for d in 0..9 {
                if lists[d].len() > PAIR_CAP {
                    continue;
                }
                let mut cover = 0u128;
                let mut all = 0u128;
                for &t in &lists[d] {
                    all |= t;
                    let mut ok = true;
                    for e in 0..9 {
                        if e == d || lists[e].len() > PAIR_CAP {
                            continue;
                        }
                        w.pair_checks += lists[e].len() as u64;
                        if !lists[e].iter().any(|&u| u & t == 0) {
                            ok = false;
                            break;
                        }
                    }
                    if ok {
                        cover |= t;
                    }
                }
                if cover == 0 {
                    return false;
                }
                let dead = all & !cover;
                if dead != 0 {
                    if !eliminate(s, d, dead, w) {
                        return false;
                    }
                    changed = true;
                    break; // lists are stale: recompute
                }
            }
        }
        if !changed {
            return true;
        }
    }
}

pub struct Tmpl {
    name: &'static str,
    level: u8,
    root_only: bool,
    stats: Stats,
    limit: u32,
    count: u32,
    first: Option<LabState>,
    pub work: Work,
}

impl Tmpl {
    pub fn new(name: &'static str, level: u8, root_only: bool) -> Self {
        Tmpl { name, level, root_only, stats: Stats::default(), limit: 1, count: 0, first: None, work: Work::default() }
    }
    fn search(&mut self, s: &mut LabState, depth: u32) {
        if (!self.root_only || depth == 0) && !closure(s, self.level, &mut self.work) {
            return;
        }
        let Some((band, bit)) = s.default_choice() else {
            self.count += 1;
            if self.first.is_none() {
                self.first = Some(*s);
            }
            return;
        };
        self.stats.branch_nodes += 1;
        let mut left = *s;
        self.stats.candidates_tried += 1;
        if left.decide_band(band, bit, true) {
            self.search(&mut left, depth + 1);
            if self.count == self.limit {
                return;
            }
        }
        self.stats.candidates_tried += 1;
        if s.decide_band(band, bit, false) {
            self.search(s, depth + 1);
        }
    }
}

impl Solver for Tmpl {
    fn name(&self) -> &'static str {
        self.name
    }
    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        (self.limit, self.count, self.first) = (limit, 0, None);
        if let Some(mut s) = LabState::from_puzzle(puzzle) {
            self.search(&mut s, 0);
        }
        if let Some(f) = &self.first {
            *solution = f.solution();
        }
        self.count
    }
    fn stats(&self) -> Stats {
        self.stats
    }
    fn reset_stats(&mut self) {
        self.stats = Stats::default();
    }
}

impl Drop for Tmpl {
    fn drop(&mut self) {
        if std::env::var("TMPL_WORK").is_ok() {
            let w = &self.work;
            eprintln!(
                "{}: closures {} digit_enums {} templates_enumerated {} eliminations {} pair_checks {}",
                self.name, w.closures, w.digit_enums, w.templates_seen, w.elims, w.pair_checks
            );
        }
    }
}

/// `tmplstats --dataset D [--n N]`: live templates per digit after tdoku's initial
/// propagation, and how many puzzles the level-1 closure changes at the root.
pub fn stats_main(args: &[String]) {
    let puzzles = sbench::load_puzzles(&arg(args, "dataset").expect("--dataset"));
    let idx = stride(puzzles.len(), arg_num(args, "n", 0usize));
    let mut counts: Vec<u32> = Vec::new();
    let (mut total, mut root_elims, mut root_changed, mut n_ok, mut root_solved_before, mut root_solved_after) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    for &i in &idx {
        let p: &[u8; 81] = puzzles[i][..81].try_into().unwrap();
        let Some(mut s) = LabState::from_puzzle(p) else { continue };
        n_ok += 1;
        let cells = s.cells();
        for d in 0..9 {
            let rows = digit_rows(&cells, d);
            let mut cover = 0u128;
            let n = enumerate(&rows, 0, 0, 0, 0, &mut cover, &mut None);
            counts.push(n);
            total += n as u64;
        }
        root_solved_before += s.is_solved() as u64;
        let mut w = Work::default();
        if closure(&mut s, 1, &mut w) {
            root_solved_after += s.is_solved() as u64;
        }
        root_elims += w.elims;
        root_changed += (w.elims > 0) as u64;
    }
    counts.sort_unstable();
    let q = |f: f64| counts[((counts.len() - 1) as f64 * f) as usize];
    println!(
        "puzzles {} (consistent after init {}): templates/digit at root mean {:.1} median {} p90 {} p99 {} max {}; level-1 closure eliminates {:.2} candidates/puzzle, changes {} puzzles; solved at root before {} after {}",
        idx.len(),
        n_ok,
        total as f64 / counts.len().max(1) as f64,
        q(0.5),
        q(0.9),
        q(0.99),
        q(1.0),
        root_elims as f64 / n_ok.max(1) as f64,
        root_changed,
        root_solved_before,
        root_solved_after
    );
}
