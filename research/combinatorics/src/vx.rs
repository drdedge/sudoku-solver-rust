//! Follow-up to idea 1: use the *exact* number of live templates inside the branching rule.
//!
//! PR #14 scores a split {c} | C \ {c} of a digit's configurations in a band by an estimate of
//! the surviving volume, P = prod_j (k_j / n_j)^al over the three crossing bands (local
//! compatibility counts). For one digit the true quantity is known exactly from the product
//! structure of templates: T(c) = number of live templates of the digit that use
//! configuration c, so the surviving fraction is T(c) / T on the + arm and 1 - T(c) / T on
//! the - arm.
//!   volx   PR #14's formula with P+ = (T(c)/T)^al and P- = (1 - T(c)/T)^al; a digit with no
//!          template prunes the node
//!   vole   PR #14's own score, plus the elimination described under volxe
//!   volxe  volx, and a configuration with T(c) = 0 is eliminated without a branch (a
//!          band-level form of the template closure; no cell deletions)
//! Constants from the environment: VOLX_AL (default 1.1), VOLX_BE (0.6), VOLX_GR (0.015).
//! Node counts only: the scoring is scalar f64.
//! Stats: branch_nodes = decisions; candidates_tried = arms propagated (eliminations of
//! template-free configurations are not counted as arms; they are reported with TMPL_WORK=1).
use crate::tdk::lab::LabState;
use crate::tq::{band_perms, has_zero_byte, tables, vol_choose, Tables, ELEM, PERM};
use sudoku_engine::{Solver, Stats};

/// Total number of live templates of a digit, and the number using each configuration
/// (tdoku numbering) of each band (0..3 horizontal, 3..6 vertical).
fn template_counts(t: &Tables, td: &[usize; 6], m: &[u16; 9]) -> (u32, [[u32; 6]; 6]) {
    let mut c = [[0u32; 8]; 3];
    let mut dead = [0u32; 3];
    for i in 0..3 {
        let r = [t.r3[i][m[i * 3] as usize], t.r3[i][m[i * 3 + 1] as usize], t.r3[i][m[i * 3 + 2] as usize]];
        dead[i] = band_perms(r, &mut c[i]);
    }
    let (mut ch, mut cv, mut total) = ([[0u32; 6]; 3], [[0u32; 6]; 3], 0u32);
    for p0 in 0..6 {
        if dead[0] >> (4 * p0) & 7 != 0 {
            continue;
        }
        for p1 in 0..6 {
            let w1 = c[0][p0] & c[1][p1];
            if dead[1] >> (4 * p1) & 7 != 0 || has_zero_byte(w1) {
                continue;
            }
            for p2 in 0..6 {
                let w2 = w1 & c[2][p2];
                if dead[2] >> (4 * p2) & 7 != 0 || has_zero_byte(w2) {
                    continue;
                }
                let k = [(w2 & 63).count_ones(), (w2 >> 8 & 63).count_ones(), (w2 >> 16 & 63).count_ones()];
                let prod = k[0] * k[1] * k[2];
                total += prod;
                ch[0][p0] += prod;
                ch[1][p1] += prod;
                ch[2][p2] += prod;
                for j in 0..3 {
                    let mut x = w2 >> (8 * j) & 63;
                    while x != 0 {
                        cv[j][x.trailing_zeros() as usize] += prod / k[j];
                        x &= x - 1;
                    }
                }
            }
        }
    }
    let mut out = [[0u32; 6]; 6];
    for cfg in 0..6 {
        for i in 0..3 {
            out[i][cfg] = ch[i][td[cfg]];
            out[3 + i][cfg] = cv[i][td[cfg]];
        }
    }
    (total, out)
}

pub struct Vx {
    name: &'static str,
    t: Box<Tables>,
    td: [usize; 6],
    elim: bool,
    /// score with PR #14's own estimate instead of the template fractions
    pr_score: bool,
    al: f64,
    be: f64,
    gr: f64,
    stats: Stats,
    limit: u32,
    count: u32,
    first: Option<LabState>,
    free_elims: u64,
    pruned: u64,
}

impl Vx {
    pub fn new(name: &'static str, elim: bool) -> Self {
        let env = |k: &str, d: f64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        let mut td = [0usize; 6];
        for c in 0..6 {
            td[c] = (0..6).find(|&k| PERM[k] == ELEM[c]).unwrap();
        }
        Vx {
            name,
            t: tables(),
            td,
            elim,
            pr_score: false,
            al: env("VOLX_AL", 1.1),
            be: env("VOLX_BE", 0.6),
            gr: env("VOLX_GR", 0.015),
            stats: Stats::default(),
            limit: 1,
            count: 0,
            first: None,
            free_elims: 0,
            pruned: 0,
        }
    }

    pub fn with_pr_score(name: &'static str) -> Self {
        let mut v = Self::new(name, true);
        v.pr_score = true;
        v
    }

    fn search(&mut self, s: &mut LabState) {
        'node: loop {
            if s.is_solved() {
                self.count += 1;
                if self.first.is_none() {
                    self.first = Some(*s);
                }
                return;
            }
            let m = s.digit_box_masks();
            let lanes = s.all_band_configurations();
            let mut cs = [[0u8; 9]; 6];
            for band in 0..6 {
                for c in 0..6 {
                    let mut x = lanes[band][c] & 0x1ff;
                    while x != 0 {
                        cs[band][x.trailing_zeros() as usize] |= 1 << c;
                        x &= x - 1;
                    }
                }
            }
            let mut counts = [(0u32, [[0u32; 6]; 6]); 9];
            for d in 0..9 {
                if (0..6).any(|b| cs[b][d].count_ones() >= 2) {
                    counts[d] = template_counts(&self.t, &self.td, &m[d]);
                    if counts[d].0 == 0 {
                        self.pruned += 1;
                        return;
                    }
                    if self.elim {
                        for band in 0..6 {
                            if cs[band][d].count_ones() < 2 {
                                continue;
                            }
                            for c in 0..6 {
                                if cs[band][d] >> c & 1 != 0 && counts[d].1[band][c] == 0 {
                                    self.free_elims += 1;
                                    if !s.decide_band_config(band, 1 << d, c, false) {
                                        return;
                                    }
                                    continue 'node;
                                }
                            }
                        }
                    }
                }
            }
            let mut best: Option<(f64, (usize, usize, usize))> = None;
            for band in 0..6 {
                let r: u32 = cs[band].iter().map(|c| c.count_ones()).sum();
                for d in 0..9 {
                    let cset = cs[band][d];
                    let n = cset.count_ones();
                    if n < 2 {
                        continue;
                    }
                    let tsum: u32 = (0..6).filter(|&c| cset >> c & 1 != 0).map(|c| counts[d].1[band][c]).sum();
                    if tsum == 0 {
                        self.pruned += 1;
                        return;
                    }
                    let g = match n {
                        2 => 0.0,
                        3 => -0.25,
                        _ => -0.1,
                    };
                    let nf = n as f64;
                    for c in 0..6 {
                        if cset >> c & 1 == 0 {
                            continue;
                        }
                        let tp = counts[d].1[band][c] as f64 / tsum as f64;
                        let vol = nf.powf(-self.be) * tp.powf(self.al) + ((nf - 1.0) / nf).powf(self.be) * (1.0 - tp).powf(self.al);
                        let sc = vol.ln() + g + self.gr * r as f64;
                        if best.map_or(true, |b| sc < b.0) {
                            best = Some((sc, (band, d, c)));
                        }
                    }
                }
            }
            let (band, d, c) = if self.pr_score { vol_choose(s, &m).unwrap() } else { best.unwrap().1 };
            self.stats.branch_nodes += 1;
            let mut left = *s;
            self.stats.candidates_tried += 1;
            if left.decide_band_config(band, 1 << d, c, true) {
                self.search(&mut left);
                if self.count == self.limit {
                    return;
                }
            }
            self.stats.candidates_tried += 1;
            if !s.decide_band_config(band, 1 << d, c, false) {
                return;
            }
            // tail call on the - arm
        }
    }
}

impl Solver for Vx {
    fn name(&self) -> &'static str {
        self.name
    }
    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        (self.limit, self.count, self.first) = (limit, 0, None);
        if let Some(mut s) = LabState::from_puzzle(puzzle) {
            self.search(&mut s);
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

impl Drop for Vx {
    fn drop(&mut self) {
        if std::env::var("TMPL_WORK").is_ok() {
            eprintln!("{}: template-free configurations eliminated {} nodes pruned (digit without template) {}", self.name, self.free_elims, self.pruned);
        }
    }
}
