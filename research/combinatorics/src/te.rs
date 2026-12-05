//! Idea 1, band-level form (the cheap one): eliminate *band configurations* that lie on no
//! live template of their digit, instead of deleting cell candidates.
//!
//! For a digit, fix the three row permutations (one per horizontal band); the three stacks are
//! then independent, each an AND of three 6-bit sets of column permutations. A row permutation
//! that appears in no live triple, or a column permutation that no live triple admits, is a
//! band configuration with no template: it is handed to tdoku's own band elimination. No cell
//! is touched and no cover is computed.
//!
//! Skips: digits with fewer than two undecided horizontal bands or fewer than two undecided
//! vertical bands (their band network is a star, where tdoku's propagation is already
//! complete up to 2 candidates in 33,023 on forum_hardest_1106), and digits whose candidate
//! cells are unchanged since they were last found clean on the path from the root.
//!
//! Engine `tmple`: tdoku's branching rule + this elimination at every node.
//! Stats: branch_nodes = decisions; candidates_tried = arms propagated.
use crate::tdk::lab::LabState;
use crate::tq::{band_perms, has_zero_byte, tables, vol_choose, Tables, ELEM, PERM};
use sudoku_engine::{Solver, Stats};

type Masks = [[u16; 9]; 9];

#[derive(Default)]
struct Work {
    calls: u64,
    passes: u64,
    digits: u64,
    eliminated: u64,
}

/// Digits (9-bit set) with >= 2 configurations in at least two horizontal bands and in at
/// least two vertical bands.
#[inline(always)]
fn cyclic_digits(lanes: &[[u16; 8]; 6]) -> u16 {
    let mut multi = [0u16; 6];
    for b in 0..6 {
        let (mut ones, mut twos) = (0u16, 0u16);
        for c in 0..6 {
            twos |= ones & lanes[b][c];
            ones |= lanes[b][c];
        }
        multi[b] = twos;
    }
    let two_of = |a: u16, b: u16, c: u16| (a & b) | (a & c) | (b & c);
    two_of(multi[0], multi[1], multi[2]) & two_of(multi[3], multi[4], multi[5])
}

pub struct Te {
    t: Box<Tables>,
    /// dead_cfg[alive set of permutations in this crate's numbering] = dead configurations
    /// in tdoku's numbering
    dead_cfg: [u8; 64],
    stats: Stats,
    limit: u32,
    count: u32,
    first: Option<LabState>,
    work: Work,
    name: &'static str,
    /// 0 tdoku's rule; 1 PR #14's rule (f64, kept out of line so that callgrind can subtract it)
    vol: bool,
    elim: bool,
    /// with `vol`: use the vendored SIMD port of PR #14 instead of the f64 evaluation
    real: bool,
}

/// PR #14's choice, deliberately not inlined: its inclusive cost is read off callgrind and
/// replaced by the cost of the PR's own SIMD scoring when estimating a real implementation.
#[inline(never)]
fn vol_pick(s: &LabState) -> Option<(usize, usize, usize)> {
    vol_choose(s, &s.digit_box_masks())
}

impl Te {
    pub fn new() -> Self {
        Self::variant("tmple", false, true)
    }
    pub fn real_volume(name: &'static str, elim: bool) -> Self {
        let mut t = Self::variant(name, true, elim);
        t.real = true;
        t
    }
    pub fn variant(name: &'static str, vol: bool, elim: bool) -> Self {
        let mut dead_cfg = [0u8; 64];
        for alive in 0..64usize {
            for c in 0..6 {
                let k = (0..6).find(|&k| PERM[k] == ELEM[c]).unwrap();
                if alive >> k & 1 == 0 {
                    dead_cfg[alive] |= 1 << c;
                }
            }
        }
        Te { t: tables(), dead_cfg, stats: Stats::default(), limit: 1, count: 0, first: None, work: Work::default(), name, vol, elim, real: false }
    }

    /// Returns (consistent, changed). `known[d]` = candidate cells of digit d when it was last
    /// found to have no template-free configuration.
    #[inline(always)]
    fn eliminate(&mut self, s: &mut LabState, known: &mut Masks) -> (bool, bool) {
        self.work.calls += 1;
        let mut any = false;
        loop {
            self.work.passes += 1;
            let lanes = s.all_band_configurations();
            let mut need = cyclic_digits(&lanes);
            let mut elim = [[0u16; 8]; 6];
            let mut dirty = false;
            while need != 0 {
                let d = need.trailing_zeros() as usize;
                need &= need - 1;
                let m = s.digit_masks(d);
                if m == known[d] {
                    continue;
                }
                self.work.digits += 1;
                // per band: packed compatibility words of the live row permutations
                let mut c = [[0u32; 6]; 3];
                let mut pid = [[0u8; 6]; 3];
                let mut n = [0usize; 3];
                for i in 0..3 {
                    let r = [self.t.r3[i][m[i * 3] as usize], self.t.r3[i][m[i * 3 + 1] as usize], self.t.r3[i][m[i * 3 + 2] as usize]];
                    let mut x = [0u32; 8];
                    let dead = band_perms(r, &mut x);
                    for p in 0..6 {
                        if dead >> (4 * p) & 7 == 0 {
                            c[i][n[i]] = x[p];
                            pid[i][n[i]] = p as u8;
                            n[i] += 1;
                        }
                    }
                }
                let (mut a0, mut a1, mut a2, mut vor) = (0u32, 0u32, 0u32, 0u32);
                for a in 0..n[0] {
                    let w0 = c[0][a];
                    for b in 0..n[1] {
                        let w1 = w0 & c[1][b];
                        if has_zero_byte(w1) {
                            continue;
                        }
                        for e in 0..n[2] {
                            let w2 = w1 & c[2][e];
                            if has_zero_byte(w2) {
                                continue;
                            }
                            a0 |= 1 << a;
                            a1 |= 1 << b;
                            a2 |= 1 << e;
                            vor |= w2;
                        }
                    }
                }
                if vor == 0 {
                    return (false, true); // the digit has no template at all
                }
                // alive permutations, this crate's numbering
                let mut alive = [0usize; 6];
                for (i, acc) in [a0, a1, a2].into_iter().enumerate() {
                    for k in 0..n[i] {
                        if acc >> k & 1 != 0 {
                            alive[i] |= 1 << pid[i][k];
                        }
                    }
                }
                for j in 0..3 {
                    alive[3 + j] = (vor >> (8 * j) & 63) as usize;
                }
                let bit = 1u16 << d;
                let mut clean = true;
                for band in 0..6 {
                    let mut dead = self.dead_cfg[alive[band]];
                    while dead != 0 {
                        let cfg = dead.trailing_zeros() as usize;
                        dead &= dead - 1;
                        if lanes[band][cfg] & bit != 0 {
                            elim[band][cfg] |= bit;
                            clean = false;
                            self.work.eliminated += 1;
                        }
                    }
                }
                if clean {
                    known[d] = m;
                } else {
                    dirty = true;
                }
            }
            if !dirty {
                return (true, any);
            }
            any = true;
            for band in 0..6 {
                let (ok, _) = s.eliminate_band_configs(band, &elim[band]);
                if !ok {
                    return (false, true);
                }
            }
        }
    }

    fn search_vol(&mut self, s: &mut LabState, prev: &Masks) {
        if s.is_solved() {
            self.count += 1;
            if self.first.is_none() {
                self.first = Some(*s);
            }
            return;
        }
        let mut known = *prev;
        if self.elim {
            let (ok, _) = self.eliminate(s, &mut known);
            if !ok {
                return;
            }
        }
        let Some((band, d, c)) = (if self.real { s.volume_choice() } else { vol_pick(s) }) else {
            self.count += 1;
            if self.first.is_none() {
                self.first = Some(*s);
            }
            return;
        };
        self.stats.branch_nodes += 1;
        let mut left = *s;
        self.stats.candidates_tried += 1;
        if left.decide_band_config(band, 1 << d, c, true) {
            self.search_vol(&mut left, &known);
            if self.count == self.limit {
                return;
            }
        }
        self.stats.candidates_tried += 1;
        if s.decide_band_config(band, 1 << d, c, false) {
            self.search_vol(s, &known);
        }
    }

    fn search(&mut self, s: &mut LabState, prev: &Masks) {
        let mut choice = s.default_choice();
        if choice.is_none() {
            self.count += 1;
            if self.first.is_none() {
                self.first = Some(*s);
            }
            return;
        }
        let mut known = *prev;
        let (ok, changed) = self.eliminate(s, &mut known);
        if !ok {
            return;
        }
        if changed {
            choice = s.default_choice();
        }
        let Some((band, bit)) = choice else {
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
            self.search(&mut left, &known);
            if self.count == self.limit {
                return;
            }
        }
        self.stats.candidates_tried += 1;
        if s.decide_band(band, bit, false) {
            self.search(s, &known);
        }
    }
}

impl Solver for Te {
    fn name(&self) -> &'static str {
        self.name
    }
    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        (self.limit, self.count, self.first) = (limit, 0, None);
        if let Some(mut s) = LabState::from_puzzle(puzzle) {
            if self.vol {
                self.search_vol(&mut s, &[[0u16; 9]; 9]);
            } else {
                self.search(&mut s, &[[0u16; 9]; 9]);
            }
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

impl Drop for Te {
    fn drop(&mut self) {
        if std::env::var("TMPL_WORK").is_ok() {
            let w = &self.work;
            eprintln!("{}: calls {} passes {} digits examined {} configurations eliminated {}", self.name, w.calls, w.passes, w.digits, w.eliminated);
        }
    }
}
