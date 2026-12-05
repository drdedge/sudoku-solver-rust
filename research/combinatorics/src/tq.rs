//! Idea 1, integrated version, on the vendored copy of the engine's tdoku port (`src/tdk`),
//! which adds three accessors to LabState: per-digit box masks straight from the box
//! vectors, a whole-box restriction, and a decision on an arbitrary band configuration.
//!
//! Engines:
//!   tmplq  tdoku branching + single-digit template closure (same fixpoint as tmpl1/tmplp)
//!   vol    "smallest estimated search volume" branching of tdoku PR #14 (formula from the
//!          PR's source comment, BSD-2; evaluated here in f64, not in the PR's 8-bit log
//!          arithmetic, so ties and rounding differ slightly). Node counts only: the
//!          scoring here is scalar and slow.
//!   volt   vol + template closure (the composition test)
use crate::tdk::lab::LabState;
use crate::tmpl::Work;
use sudoku_engine::{Solver, Stats};

pub(crate) const PERM: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
/// tdoku's configuration numbering: element (minirow for horizontal bands, minicol for
/// vertical) of configuration c in peer box p.
pub(crate) const ELEM: [[usize; 3]; 6] = [[0, 1, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0], [0, 2, 1], [1, 0, 2]];

pub(crate) struct Tables {
    /// r3[i][box mask]: byte a = column permutations q (6 bits) with a candidate at
    /// (minirow a, minicol q(i)) of a box in band i
    pub(crate) r3: [[u32; 512]; 3],
    /// sc[i][set of q] = { q(i) } as 3 bits
    sc: [[u8; 64]; 3],
}

pub(crate) fn tables() -> Box<Tables> {
    let mut t = Box::new(Tables { r3: [[0; 512]; 3], sc: [[0; 64]; 3] });
    for i in 0..3 {
        for m in 0..512usize {
            for a in 0..3 {
                let bits = m >> (3 * a) & 7;
                let mut set = 0u32;
                for q in 0..6 {
                    if bits >> PERM[q][i] & 1 != 0 {
                        set |= 1 << q;
                    }
                }
                t.r3[i][m] |= set << (8 * a);
            }
        }
        for set in 0..64usize {
            for q in 0..6 {
                if set >> q & 1 != 0 {
                    t.sc[i][set] |= 1 << PERM[q][i];
                }
            }
        }
    }
    t
}

#[inline(always)]
pub(crate) fn has_zero_byte(w: u32) -> bool {
    w.wrapping_sub(0x0001_0101) & !w & 0x0080_8080 != 0
}


/// For one band: the packed compatibility word of each of the 6 row permutations
/// (byte j = column permutations of stack j compatible with the permutation in box j; byte 3
/// is filler) and a mask with a bit in nibble p if permutation p is dead in some box.
#[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
#[inline(always)]
pub(crate) fn band_perms(r: [u32; 3], out: &mut [u32; 8]) -> u32 {
    use core::arch::x86_64::*;
    const fn ctrl() -> [u8; 32] {
        let mut c = [12u8; 32];
        let mut p = 0;
        while p < 6 {
            let mut j = 0;
            while j < 3 {
                c[p * 4 + j] = (j * 4 + PERM[p][j]) as u8;
                j += 1;
            }
            p += 1;
        }
        c
    }
    static CTRL: [u8; 32] = ctrl();
    unsafe {
        let v = _mm256_broadcastsi128_si256(_mm_set_epi32(-1, r[2] as i32, r[1] as i32, r[0] as i32));
        let x = _mm256_shuffle_epi8(v, _mm256_loadu_si256(CTRL.as_ptr() as *const __m256i));
        _mm256_storeu_si256(out.as_mut_ptr() as *mut __m256i, x);
        _mm256_movemask_epi8(_mm256_cmpeq_epi8(x, _mm256_setzero_si256())) as u32
    }
}
#[cfg(not(all(target_arch = "x86_64", target_feature = "avx2")))]
#[inline(always)]
pub(crate) fn band_perms(r: [u32; 3], out: &mut [u32; 8]) -> u32 {
    let mut dead = 0;
    for p in 0..6 {
        let x = (r[0] >> (8 * PERM[p][0]) & 0xff) | (r[1] >> (8 * PERM[p][1]) & 0xff) << 8 | (r[2] >> (8 * PERM[p][2]) & 0xff) << 16;
        out[p] = x;
        if has_zero_byte(x) {
            dead |= 1 << (4 * p);
        }
    }
    dead
}

/// `m[box]` = positions (minirow*3 + minicol) where the digit is a candidate. Writes the
/// positions that lie on some template. False if the digit has no template.
#[inline(always)]
fn digit_closure(t: &Tables, m: &[u16; 9], cover: &mut [u16; 9], w: &mut Work) -> bool {
    let mut c = [[0u32; 6]; 3];
    let mut pid = [[0u8; 6]; 3];
    let mut n = [0usize; 3];
    for i in 0..3 {
        let r = [t.r3[i][m[i * 3] as usize], t.r3[i][m[i * 3 + 1] as usize], t.r3[i][m[i * 3 + 2] as usize]];
        let mut x = [0u32; 8];
        let dead = band_perms(r, &mut x);
        for p in 0..6 {
            if dead >> (4 * p) & 7 == 0 {
                c[i][n[i]] = x[p];
                pid[i][n[i]] = p as u8;
                n[i] += 1;
            }
        }
        if n[i] == 0 {
            return false;
        }
    }
    let mut acc = [[0u32; 6]; 3];
    let mut any = false;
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
                acc[0][a] |= w2;
                acc[1][b] |= w2;
                acc[2][e] |= w2;
                any = true;
            }
        }
    }
    if !any {
        return false;
    }
    w.templates_seen += (n[0] * n[1] * n[2]) as u64; // row triples visited at most
    for i in 0..3 {
        for k in 0..n[i] {
            let a = acc[i][k];
            if a == 0 {
                continue;
            }
            let p = pid[i][k] as usize;
            for j in 0..3 {
                cover[i * 3 + j] |= (t.sc[i][(a >> (8 * j) & 63) as usize] as u16) << (3 * PERM[p][j]);
            }
        }
    }
    true
}

type Masks = [[u16; 9]; 9];

/// Digits (9-bit set) with >= 2 configurations in at least two horizontal bands and in at
/// least two vertical bands.
#[inline(always)]
fn cyclic_digits(s: &LabState) -> u16 {
    let lanes = s.all_band_configurations();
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

/// Template closure to a fixpoint. `prev` = masks at the parent's fixpoint (digits whose
/// mask is unchanged are skipped); `out` = masks at this fixpoint.
/// Returns (consistent, changed anything).
#[inline(always)]
fn closure(t: &Tables, s: &mut LabState, prev: &Masks, out: &mut Masks, w: &mut Work, check_only: bool, star_skip: bool) -> (bool, bool) {
    w.closures += 1;
    let mut known = *prev;
    let mut any_change = false;
    loop {
        let m = s.digit_box_masks();
        let mut keep = [[0xffffu16; 16]; 9];
        let mut dirty = 0u32;
        // star_skip: a digit needs the closure only if at least two horizontal and at least
        // two vertical bands are still undecided for it (otherwise its band network is a
        // star, where tdoku's own propagation is already complete)
        let need = if star_skip { cyclic_digits(s) } else { 0x1ff };
        for d in 0..9 {
            if m[d] == known[d] {
                continue;
            }
            if need >> d & 1 == 0 {
                w.pair_checks += 1; // counts skipped digit closures
                continue;
            }
            if m[d].iter().all(|x| x.count_ones() == 1) {
                known[d] = m[d]; // placed digit: its only template is the placement itself
                continue;
            }
            w.digit_enums += 1;
            let mut cover = [0u16; 9];
            if !digit_closure(t, &m[d], &mut cover, w) {
                return (false, true);
            }
            if check_only {
                known[d] = m[d];
                continue;
            }
            let mut clean = true;
            for b in 0..9 {
                let mut dead = m[d][b] & !cover[b];
                if dead != 0 {
                    clean = false;
                    dirty |= 1 << b;
                    while dead != 0 {
                        let pos = dead.trailing_zeros() as usize;
                        dead &= dead - 1;
                        keep[b][pos / 3 * 4 + pos % 3] &= !(1u16 << d);
                        w.elims += 1;
                    }
                }
            }
            if clean {
                known[d] = m[d];
            }
        }
        if dirty == 0 {
            *out = if star_skip { known } else { m };
            return (true, any_change);
        }
        any_change = true;
        while dirty != 0 {
            let b = dirty.trailing_zeros() as usize;
            dirty &= dirty - 1;
            if !s.restrict_box(b, &keep[b]) {
                return (false, true);
            }
        }
    }
}

/// PR #14's branching rule in f64. Returns (band, digit, configuration).
pub(crate) fn vol_choose(s: &LabState, m: &[[u16; 9]; 9]) -> Option<(usize, usize, usize)> {
    const AL: f64 = 1.1;
    const BE: f64 = 0.6;
    const GR: f64 = 0.015;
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
    let mut best: Option<(f64, (usize, usize, usize))> = None;
    for band in 0..6 {
        let (v, x) = (band / 3, band % 3);
        let r: u32 = cs[band].iter().map(|c| c.count_ones()).sum();
        for d in 0..9 {
            let cset = cs[band][d];
            let n = cset.count_ones();
            if n < 2 {
                continue;
            }
            let mut e = [[0u8; 3]; 3];
            let mut nn = [0f64; 3];
            for p in 0..3 {
                let (cross, bx) = if v == 0 { (3 + p, x * 3 + p) } else { (p, p * 3 + x) };
                let qset = cs[cross][d];
                nn[p] = qset.count_ones() as f64;
                for el in 0..3 {
                    let mut set = 0u8;
                    for q in 0..6 {
                        if qset >> q & 1 != 0 {
                            let other = ELEM[q][x];
                            let pos = if v == 0 { el * 3 + other } else { other * 3 + el };
                            if m[d][bx] >> pos & 1 != 0 {
                                set |= 1 << q;
                            }
                        }
                    }
                    e[p][el] = set;
                }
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
                let (mut pp, mut pm) = (1f64, 1f64);
                for p in 0..3 {
                    pp *= (e[p][ELEM[c][p]].count_ones() as f64 / nn[p]).powf(AL);
                    let mut u = 0u8;
                    for c2 in 0..6 {
                        if c2 != c && cset >> c2 & 1 != 0 {
                            u |= e[p][ELEM[c2][p]];
                        }
                    }
                    pm *= (u.count_ones() as f64 / nn[p]).powf(AL);
                }
                let vol = nf.powf(-BE) * pp + ((nf - 1.0) / nf).powf(BE) * pm;
                let sc = vol.ln() + g + GR * r as f64;
                if best.map_or(true, |b| sc < b.0) {
                    best = Some((sc, (band, d, c)));
                }
            }
        }
    }
    best.map(|b| b.1)
}

pub struct Tq {
    name: &'static str,
    t: Box<Tables>,
    vol: bool,
    tmpl: bool,
    /// run the closure only at nodes with at least this many band configurations left
    min_weight: u32,
    /// only detect digits with no template (prune), never eliminate candidates
    check_only: bool,
    star_skip: bool,
    stats: Stats,
    limit: u32,
    count: u32,
    first: Option<LabState>,
    work: Work,
}

impl Tq {
    pub fn with_min_weight(name: &'static str, vol: bool, tmpl: bool, min_weight: u32) -> Self {
        let mut t = Self::new(name, vol, tmpl);
        t.min_weight = min_weight;
        t
    }
    pub fn star_skip(name: &'static str, vol: bool, min_weight: u32) -> Self {
        let mut t = Self::new(name, vol, true);
        t.star_skip = true;
        t.min_weight = min_weight;
        t
    }
    pub fn check_only(name: &'static str, vol: bool) -> Self {
        let mut t = Self::new(name, vol, true);
        t.check_only = true;
        t
    }
    pub fn new(name: &'static str, vol: bool, tmpl: bool) -> Self {
        Tq { name, t: tables(), vol, tmpl, check_only: false, star_skip: false, min_weight: std::env::var("TQ_MINW").ok().and_then(|v| v.parse().ok()).unwrap_or(0), stats: Stats::default(), limit: 1, count: 0, first: None, work: Work::default() }
    }
    fn found(&mut self, s: &LabState) {
        self.count += 1;
        if self.first.is_none() {
            self.first = Some(*s);
        }
    }
    fn search(&mut self, s: &mut LabState, prev: &Masks) {
        let mut cur = [[0u16; 9]; 9];
        if !self.vol {
            let mut choice = s.default_choice();
            cur = *prev;
            if choice.is_some() && self.tmpl && s.weight() >= self.min_weight {
                let (ok, changed) = closure(&self.t, s, prev, &mut cur, &mut self.work, self.check_only, self.star_skip);
                if !ok {
                    return;
                }
                if changed {
                    choice = s.default_choice();
                }
            }
            let Some((band, bit)) = choice else { return self.found(s) };
            self.stats.branch_nodes += 1;
            let mut left = *s;
            self.stats.candidates_tried += 1;
            if left.decide_band(band, bit, true) {
                self.search(&mut left, &cur);
                if self.count == self.limit {
                    return;
                }
            }
            self.stats.candidates_tried += 1;
            if s.decide_band(band, bit, false) {
                self.search(s, &cur);
            }
        } else {
            if s.is_solved() {
                return self.found(s);
            }
            let masks;
            if self.tmpl && s.weight() >= self.min_weight {
                let (ok, _) = closure(&self.t, s, prev, &mut cur, &mut self.work, self.check_only, self.star_skip);
                if !ok {
                    return;
                }
                masks = if self.star_skip { s.digit_box_masks() } else { cur };
            } else {
                cur = *prev;
                masks = s.digit_box_masks();
            }
            let Some((band, d, c)) = vol_choose(s, &masks) else { return self.found(s) };
            self.stats.branch_nodes += 1;
            let mut left = *s;
            self.stats.candidates_tried += 1;
            if left.decide_band_config(band, 1 << d, c, true) {
                self.search(&mut left, &cur);
                if self.count == self.limit {
                    return;
                }
            }
            self.stats.candidates_tried += 1;
            if s.decide_band_config(band, 1 << d, c, false) {
                self.search(s, &cur);
            }
        }
    }
}

impl Solver for Tq {
    fn name(&self) -> &'static str {
        self.name
    }
    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        (self.limit, self.count, self.first) = (limit, 0, None);
        if let Some(mut s) = LabState::from_puzzle(puzzle) {
            self.search(&mut s, &[[0u16; 9]; 9]);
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

impl Drop for Tq {
    fn drop(&mut self) {
        if std::env::var("TMPL_WORK").is_ok() && self.tmpl {
            let w = &self.work;
            eprintln!("{}: closures {} digit_closures {} skipped {} row_triples {} eliminations {}", self.name, w.closures, w.digit_enums, w.pair_checks, w.templates_seen, w.elims);
        }
    }
}
