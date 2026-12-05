//! Node-count experiments on top of the tdoku representation. Not a contestant: these
//! answer "how many branch nodes could a better branching rule save, and what would it
//! cost in propagations?" before any effort goes into making one fast.
//!
//! `lab_la<scope><score>`: lookahead branching.
//!   scope 0: no lookahead (tdoku's rule; sanity check, must reproduce tdoku's counts)
//!   scope 1: probe every digit of tdoku's chosen band that has exactly 2 configurations
//!   scope 2: probe every (band, digit) with exactly 2 configurations
//!   scope 3: probe every (band, digit) with 2+ configurations (first config vs the rest)
//!   score a: product of eliminations on both arms; b: sum; c: max of min
//! A probe propagates both arms. If one arm fails the other is forced without a branch
//! (failed-literal elimination) and probing restarts.
//! Stats: `branch_nodes` = real branches; `candidates_tried` = number of propagations
//! performed (probe arms + branch arms), the cost proxy.

use super::*;

/// Public handle on the tdoku propagation state for research crates (feature `lab`).
/// Everything a branching-heuristic or lookahead experiment needs, at the port's real
/// propagation speed: build from a puzzle, inspect candidates and band configurations,
/// apply a decision (band configuration or cell restriction) with full propagation.
#[derive(Clone, Copy)]
pub struct LabState(State);

impl LabState {
    /// Initial propagation of the clues. `None` if the puzzle is contradictory.
    pub fn from_puzzle(puzzle: &[u8; 81]) -> Option<Self> {
        let mut s = State::new();
        init_vanilla_by_band(puzzle, &mut s).then_some(LabState(s))
    }
    /// PR #14's choice through the vendored port (`volume.rs`): (band, digit, configuration).
    #[inline(always)]
    pub fn volume_choice(&self) -> Option<(usize, usize, usize)> {
        super::volume::choose(&self.0)
    }
    /// tdoku's own branching choice: (band 0..6 [0-2 horizontal, 3-5 vertical], digit bit).
    /// `None` means every band is fixed, i.e. the state is a solution.
    pub fn default_choice(&self) -> Option<(usize, u16)> {
        let (band, mask) = choose_band_and_value_to_branch(&self.0);
        (band != NONE).then(|| (band as usize, mask.to_array()[0]))
    }
    /// Unfixed digits of one band: (band, digit bit, number of configurations 2..=6).
    pub fn band_options(&self, band: usize, out: &mut Vec<(usize, u16, u32)>) {
        options(&self.0, band, out)
    }
    /// The 6 configuration masks (9 bits each, one bit per digit) of a band.
    pub fn band_configurations(&self, band: usize) -> [u16; 6] {
        let a = self.0.bands[band / 3][band % 3].configurations.to_array();
        [a[0], a[1], a[2], a[3], a[4], a[5]]
    }
    /// Apply one arm of the binary decision "the first remaining configuration of
    /// (band, digit) holds" (`first = true`) or "it does not" (`first = false`), and
    /// propagate. Returns false on contradiction (the state is then garbage).
    pub fn decide_band(&mut self, band: usize, digit_bit: u16, first: bool) -> bool {
        apply(&mut self.0, band, digit_bit, first)
    }
    /// Restrict the candidates of one cell (0..81) to `mask` (9 bits) and propagate.
    pub fn restrict_cell(&mut self, cell: usize, mask: u16) -> bool {
        let ix = &BOX_INDEXING[cell];
        let mut keep = [0xffffu16; 16];
        keep[ix.elem as usize] = mask;
        box_restrict::<0>(&mut self.0, ix.bx as usize, V16::load(&A16(keep)))
    }
    /// Candidate mask (9 bits) of every cell, row-major.
    pub fn cells(&self) -> [u16; 81] {
        let mut out = [0u16; 81];
        for cell in 0..81 {
            let ix = &BOX_INDEXING[cell];
            out[cell] = self.0.boxen[ix.bx as usize].to_array()[ix.elem as usize];
        }
        out
    }
    /// Sum of remaining band configurations (54 when solved); a cheap progress measure.
    pub fn weight(&self) -> u32 {
        weight(&self.0)
    }
    pub fn is_solved(&self) -> bool {
        self.default_choice().is_none()
    }
    pub fn solution(&self) -> [u8; 81] {
        let mut out = [0u8; 81];
        extract_solution(&self.0, &mut out);
        out
    }
}

pub struct Lookahead {
    scope: u8,
    score: u8,
    limit: u32,
    num_solutions: u32,
    solution: State,
    stats: Stats,
    name: &'static str,
}

fn weight(state: &State) -> u32 {
    // total remaining band configurations (54 when solved)
    let mut w = 0;
    for v in 0..2 {
        for b in 0..3 {
            w += state.bands[v][b].configurations.popcount();
        }
    }
    w
}

/// (band 0..6, digit bit, number of configurations) for every unfixed digit of a band.
fn options(state: &State, band: usize, out: &mut Vec<(usize, u16, u32)>) {
    let cfg = state.bands[band / 3][band % 3].configurations.to_array();
    for d in 0..9 {
        let bit = 1u16 << d;
        let n = (0..6).filter(|&i| cfg[i] & bit != 0).count() as u32;
        if n >= 2 {
            out.push((band, bit, n));
        }
    }
}

/// Apply one arm of the binary decision "first configuration of (band, digit), or not".
fn apply(state: &mut State, band: usize, bit: u16, first: bool) -> bool {
    let (v, b) = (band / 3, band % 3);
    let value_configurations = state.bands[v][b].configurations.and(V8::splat(bit));
    let assignment_elims = clear_low_bit(value_configurations);
    let elims = if first { assignment_elims } else { value_configurations.xor(assignment_elims) };
    state.bands[v][b].eliminations = state.bands[v][b].eliminations.or(elims);
    if v == 0 {
        band_eliminate::<0>(state, b, 0)
    } else {
        band_eliminate::<1>(state, b, 0)
    }
}

impl Lookahead {
    pub fn from_name(name: &str) -> Option<Self> {
        let b = name.as_bytes();
        if b.len() != 8 {
            return None;
        }
        let name: &'static str = Box::leak(name.to_string().into_boxed_str());
        Some(Lookahead { scope: b[6] - b'0', score: b[7], limit: 1, num_solutions: 0, solution: State::new(), stats: Stats::default(), name })
    }

    fn search(&mut self, state: &mut State) {
        let mut opts = Vec::with_capacity(64);
        'restart: loop {
            let (band, mask) = choose_band_and_value_to_branch(state);
            if band == NONE {
                self.num_solutions += 1;
                if self.num_solutions == 1 {
                    self.solution = *state;
                }
                return;
            }
            let default_bit = mask.to_array()[0];
            opts.clear();
            match self.scope {
                0 => opts.push((band as usize, default_bit, 2)),
                1 => {
                    options(state, band as usize, &mut opts);
                    opts.retain(|o| o.2 == 2);
                    if opts.is_empty() {
                        opts.push((band as usize, default_bit, 3));
                    }
                }
                _ => {
                    for b in 0..6 {
                        options(state, b, &mut opts);
                    }
                    if self.scope == 2 && opts.iter().any(|o| o.2 == 2) {
                        opts.retain(|o| o.2 == 2);
                    }
                }
            }
            let w0 = weight(state);
            let mut best: Option<(u64, State, State)> = None;
            if self.scope == 0 {
                let (b, bit, _) = opts[0];
                let (mut l, mut r) = (*state, *state);
                self.stats.branch_nodes += 1;
                self.stats.candidates_tried += 1;
                if apply(&mut l, b, bit, true) {
                    self.search(&mut l);
                    if self.num_solutions == self.limit {
                        return;
                    }
                }
                self.stats.candidates_tried += 1;
                if apply(&mut r, b, bit, false) {
                    self.search(&mut r);
                }
                return;
            }
            for &(b, bit, _) in opts.iter() {
                let (mut l, mut r) = (*state, *state);
                self.stats.candidates_tried += 2;
                let ok_l = apply(&mut l, b, bit, true);
                let ok_r = apply(&mut r, b, bit, false);
                match (ok_l, ok_r) {
                    (false, false) => return,
                    (true, false) => {
                        *state = l;
                        continue 'restart;
                    }
                    (false, true) => {
                        *state = r;
                        continue 'restart;
                    }
                    (true, true) => {
                        let (dl, dr) = ((w0 - weight(&l)) as u64, (w0 - weight(&r)) as u64);
                        let s = match self.score {
                            b'a' => (dl + 1) * (dr + 1),
                            b'b' => dl + dr,
                            _ => dl.min(dr) * 1000 + dl.max(dr),
                        };
                        if best.as_ref().map_or(true, |x| s > x.0) {
                            best = Some((s, l, r));
                        }
                    }
                }
            }
            let (_, mut l, mut r) = best.unwrap();
            self.stats.branch_nodes += 1;
            self.search(&mut l);
            if self.num_solutions == self.limit {
                return;
            }
            self.search(&mut r);
            return;
        }
    }
}

impl Solver for Lookahead {
    fn name(&self) -> &'static str {
        self.name
    }
    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        self.limit = limit;
        self.num_solutions = 0;
        let mut state = State::new();
        if init_vanilla_by_band(puzzle, &mut state) {
            self.search(&mut state);
            if self.num_solutions > 0 {
                extract_solution(&self.solution, solution);
            }
        }
        self.num_solutions
    }
    fn stats(&self) -> Stats {
        self.stats
    }
    fn reset_stats(&mut self) {
        self.stats = Stats::default();
    }
}

// ---------------------------------------------------------------------------------------
// Additions for research/combinatorics (not in the engine's lab.rs)
// ---------------------------------------------------------------------------------------
impl LabState {
    /// `m[digit][box]`: 9-bit set of positions (minirow * 3 + minicol) of the box where the
    /// digit is still a candidate.
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
    #[inline(always)]
    pub fn digit_box_masks(&self) -> [[u16; 9]; 9] {
        use core::arch::x86_64::*;
        let mut m = [[0u16; 9]; 9];
        for bx in 0..9 {
            let v = self.0.boxen[bx].0;
            for d in 0..9 {
                unsafe {
                    let b = _mm256_set1_epi16(1 << d);
                    #[cfg(all(target_feature = "avx512bw", target_feature = "avx512vl"))]
                    {
                        m[d][bx] = _pext_u32(_mm256_test_epi16_mask(v, b) as u32, 0x0777) as u16;
                    }
                    #[cfg(not(all(target_feature = "avx512bw", target_feature = "avx512vl")))]
                    {
                        let k = _mm256_movemask_epi8(_mm256_cmpeq_epi16(_mm256_and_si256(v, b), b)) as u32;
                        m[d][bx] = _pext_u32(k, 0x0015_1515) as u16;
                    }
                }
            }
        }
        m
    }
    #[cfg(not(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2")))]
    pub fn digit_box_masks(&self) -> [[u16; 9]; 9] {
        let mut m = [[0u16; 9]; 9];
        for bx in 0..9 {
            let a = self.0.boxen[bx].to_array();
            for pos in 0..9 {
                let mut x = a[pos / 3 * 4 + pos % 3] & 0x1ff;
                while x != 0 {
                    m[x.trailing_zeros() as usize][bx] |= 1 << pos;
                    x &= x - 1;
                }
            }
        }
        m
    }
    /// Restrict all 16 lanes of a box at once (lane = minirow * 4 + minicol; lanes 3, 7, 11
    /// and 12..15 are the triads: pass 0xffff) and propagate. False on contradiction.
    #[inline(always)]
    pub fn restrict_box(&mut self, bx: usize, keep: &[u16; 16]) -> bool {
        box_restrict::<0>(&mut self.0, bx, V16::load(&A16(*keep)))
    }
    /// One arm of the decision "configuration `cfg` of (band, digit) holds" (`positive`) or
    /// "it does not". `cfg` must currently be possible for the digit.
    #[inline(always)]
    pub fn decide_band_config(&mut self, band: usize, digit_bit: u16, cfg: usize, positive: bool) -> bool {
        let (v, b) = (band / 3, band % 3);
        let value_configurations = self.0.bands[v][b].configurations.and(V8::splat(digit_bit));
        let mut lane = [0u16; 8];
        lane[cfg] = digit_bit;
        let this = V8::load(&A8(lane));
        let elims = if positive { value_configurations.xor(this) } else { this };
        self.0.bands[v][b].eliminations = self.0.bands[v][b].eliminations.or(elims);
        if v == 0 {
            band_eliminate::<0>(&mut self.0, b, 0)
        } else {
            band_eliminate::<1>(&mut self.0, b, 0)
        }
    }
    /// All six bands' configuration lanes: `[band][config]` = 9-bit digit set.
    #[inline(always)]
    pub fn all_band_configurations(&self) -> [[u16; 8]; 6] {
        let mut out = [[0u16; 8]; 6];
        for band in 0..6 {
            out[band] = self.0.bands[band / 3][band % 3].configurations.to_array();
        }
        out
    }
}

impl LabState {
    /// Eliminate band configurations: `lanes[c]` = digits (9 bits) for which configuration `c`
    /// of `band` is to be removed. Entries that are already gone are ignored.
    /// Returns (consistent, changed).
    #[inline(always)]
    pub fn eliminate_band_configs(&mut self, band: usize, lanes: &[u16; 8]) -> (bool, bool) {
        let (v, b) = (band / 3, band % 3);
        let e = V8::load(&A8(*lanes)).and(self.0.bands[v][b].configurations);
        if e.is_zero() {
            return (true, false);
        }
        self.0.bands[v][b].eliminations = self.0.bands[v][b].eliminations.or(e);
        let ok = if v == 0 { band_eliminate::<0>(&mut self.0, b, 0) } else { band_eliminate::<1>(&mut self.0, b, 0) };
        (ok, true)
    }
    /// 9-bit position set (minirow * 3 + minicol) of one digit in each box.
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
    #[inline(always)]
    pub fn digit_masks(&self, d: usize) -> [u16; 9] {
        use core::arch::x86_64::*;
        let mut m = [0u16; 9];
        unsafe {
            let b = _mm256_set1_epi16(1 << d);
            for bx in 0..9 {
                let v = self.0.boxen[bx].0;
                #[cfg(all(target_feature = "avx512bw", target_feature = "avx512vl"))]
                {
                    m[bx] = _pext_u32(_mm256_test_epi16_mask(v, b) as u32, 0x0777) as u16;
                }
                #[cfg(not(all(target_feature = "avx512bw", target_feature = "avx512vl")))]
                {
                    let k = _mm256_movemask_epi8(_mm256_cmpeq_epi16(_mm256_and_si256(v, b), b)) as u32;
                    m[bx] = _pext_u32(k, 0x0015_1515) as u16;
                }
            }
        }
        m
    }
    #[cfg(not(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2")))]
    pub fn digit_masks(&self, d: usize) -> [u16; 9] {
        self.digit_box_masks()[d]
    }
}
