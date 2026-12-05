//! research/math: lex-leader symmetry breaking on 4-cell unavoidable rectangles, integrated
//! with tdoku's propagation state, under tdoku's branching rule or PR #14's volume rule.
//!
//! The propagation (`mod.rs`) is the project's port of tdoku (BSD-2, (c) 2019 Tom Dillon);
//! the volume chooser (`fast.rs`, `heur.rs`) is the heuristics track's re-implementation of
//! tdoku PR #14 (commit e1098a5, TonyCongqianWang, BSD-2). Both are copied unchanged from
//! `research/heuristics/src/tdoku/`. Only this file is new.
//!
//! Rule. A rectangle A B / C D (A, B in one row, C, D in another row of the same band, the
//! two columns in different stacks; or the transpose) whose four cells carry no clue can hold
//! (a, b / b, a) only as a swappable pair: swapping gives another solution. Of the two, the
//! one with the smaller digit in the top-left cell is lexicographically smaller, so the
//! lexicographically smallest solution of any puzzle never contains (a, b / b, a) with a > b
//! on a clue-free rectangle. Forbidding that pattern therefore keeps at least one solution
//! of every solvable puzzle (sound at limit 1). For limit 2: if the restricted problem has
//! exactly one solution S, the puzzle has a second solution iff S contains a clue-free
//! rectangle (a, b / b, a) (any other solution reaches S by a chain of lex-decreasing swaps,
//! and the last swap of the chain is such a rectangle of S).
#![allow(dead_code)]
use super::fast::*;
use super::*;
use core::arch::x86_64::*;

pub struct VolUr {
    name: &'static str,
    volume: bool,
    mode: u8, // 0 off, 1 three solved corners (fast path), 2 small-domain enumeration (reference)
    t: Box<VolTables>,
    solution: State,
    limit: u32,
    num_solutions: u32,
    stats: Stats,
    row_free: [u32; 9], // clue-free cells of each row (bit = column)
    col_free: [u32; 9], // clue-free cells of each column (bit = row)
    live: Vec<[u8; 4]>,
    rects: Vec<[u8; 4]>,
    pub closures: u64,
    pub scans: u64,
    pub checks: u64,
    pub elims: u64,
    pub ur_fails: u64,
}

static LANES: [A8; 6] = [
    A8([0xffff, 0, 0, 0, 0, 0, 0, 0]),
    A8([0, 0xffff, 0, 0, 0, 0, 0, 0]),
    A8([0, 0, 0xffff, 0, 0, 0, 0, 0]),
    A8([0, 0, 0, 0xffff, 0, 0, 0, 0]),
    A8([0, 0, 0, 0, 0xffff, 0, 0, 0]),
    A8([0, 0, 0, 0, 0, 0xffff, 0, 0]),
];

const STACK_MASK: [u32; 3] = [0o007, 0o070, 0o700];

fn rectangles() -> Vec<[u8; 4]> {
    let mut v = Vec::new();
    for t in 0..2 {
        let g = |r: usize, c: usize| (if t == 0 { r * 9 + c } else { c * 9 + r }) as u8;
        for b in 0..3 {
            for r1 in b * 3..b * 3 + 3 {
                for r2 in r1 + 1..b * 3 + 3 {
                    for c1 in 0..9 {
                        for c2 in c1 + 1..9 {
                            if c1 / 3 != c2 / 3 {
                                v.push([g(r1, c1), g(r1, c2), g(r2, c1), g(r2, c2)]);
                            }
                        }
                    }
                }
            }
        }
    }
    v
}

#[inline(always)]
fn cell(arr: &[[u16; 16]; 9], r: usize, c: usize) -> u16 {
    arr[(r / 3) * 3 + c / 3][(r % 3) * 4 + c % 3]
}

/// Three-solved-corners rule on one rectangle; `tl` is the top-left cell, `dg` its diagonal
/// opposite, `o1`, `o2` the other two. Returns (cell, new mask) for one elimination.
#[inline(always)]
fn corner_rule(arr: &[[u16; 16]; 9], tl: (usize, usize), o1: (usize, usize), o2: (usize, usize), dg: (usize, usize)) -> Option<((usize, usize), u16)> {
    let (ma, mb, mc, md) = (cell(arr, tl.0, tl.1), cell(arr, o1.0, o1.1), cell(arr, o2.0, o2.1), cell(arr, dg.0, dg.1));
    let one = |x: u16| x & x.wrapping_sub(1) == 0;
    let (sa, sb, sc, sd) = (one(ma), one(mb), one(mc), one(md));
    if sa && sb && sc && mb == mc && ma > mb && md & ma != 0 {
        return Some((dg, md & !ma));
    }
    if sa && sb && sd && ma == md && ma > mb && mc & mb != 0 {
        return Some((o2, mc & !mb));
    }
    if sa && sc && sd && ma == md && ma > mc && mb & mc != 0 {
        return Some((o1, mb & !mc));
    }
    if sb && sc && sd && mb == mc && md > mb && ma & md != 0 {
        return Some((tl, ma & !md));
    }
    None
}

impl VolUr {
    pub fn new(name: &'static str, volume: bool, mode: u8) -> Self {
        VolUr {
            name,
            volume,
            mode,
            t: Box::new(VolTables::new()),
            solution: State::new(),
            limit: 1,
            num_solutions: 0,
            stats: Stats::default(),
            row_free: [0; 9],
            col_free: [0; 9],
            live: Vec::new(),
            rects: rectangles(),
            closures: 0,
            scans: 0,
            checks: 0,
            elims: 0,
            ur_fails: 0,
        }
    }

    /// One scan of the fast three-corner rule. Returns one elimination to apply, if any.
    #[inline(always)]
    fn scan_fast(&mut self, state: &State) -> Option<((usize, usize), u16)> {
        self.scans += 1;
        // solved cells of each box: 16 bits, bit 4*i+j
        let mut sm = [0u32; 9];
        let ones = unsafe { _mm256_set1_epi16(-1) };
        for b in 0..9 {
            unsafe {
                let x = state.boxen[b].0;
                let t = _mm256_and_si256(x, _mm256_add_epi16(x, ones));
                let z = _mm256_cmpeq_epi16(t, _mm256_setzero_si256());
                sm[b] = _pext_u32(_mm256_movemask_epi8(z) as u32, 0x5555_5555);
            }
        }
        // solved and clue-free, per row (bit = column) and per column (bit = row)
        let mut rs = [0u32; 9];
        let mut cs = [0u32; 9];
        for bi in 0..3 {
            for i in 0..3 {
                let r = bi * 3 + i;
                rs[r] = (((sm[bi * 3] >> (4 * i)) & 7) | (((sm[bi * 3 + 1] >> (4 * i)) & 7) << 3) | (((sm[bi * 3 + 2] >> (4 * i)) & 7) << 6)) & self.row_free[r];
            }
        }
        for bj in 0..3 {
            for j in 0..3 {
                let c = bj * 3 + j;
                let m = 0x111u32 << j;
                cs[c] = unsafe { _pext_u32(sm[bj], m) | (_pext_u32(sm[3 + bj], m) << 3) | (_pext_u32(sm[6 + bj], m) << 6) } & self.col_free[c];
            }
        }
        // any row pair / column pair of a band with a column / row solved in both?
        let mut hit = 0u32;
        for b in 0..3 {
            let (r0, r1, r2) = (rs[b * 3], rs[b * 3 + 1], rs[b * 3 + 2]);
            let (c0, c1, c2) = (cs[b * 3], cs[b * 3 + 1], cs[b * 3 + 2]);
            hit |= (r0 & r1) | (r0 & r2) | (r1 & r2) | (c0 & c1) | (c0 & c2) | (c1 & c2);
        }
        if hit == 0 {
            return None;
        }
        let mut arr = [[0u16; 16]; 9];
        for b in 0..9 {
            arr[b] = state.boxen[b].to_array();
        }
        for b in 0..3 {
            for (i1, i2) in [(0, 1), (0, 2), (1, 2)] {
                // rows r1 < r2 of band b
                let (r1, r2) = (b * 3 + i1, b * 3 + i2);
                let mut both = rs[r1] & rs[r2];
                while both != 0 {
                    let c1 = both.trailing_zeros() as usize;
                    both &= both - 1;
                    let mut other = (rs[r1] | rs[r2]) & self.row_free[r1] & self.row_free[r2] & !STACK_MASK[c1 / 3];
                    while other != 0 {
                        let c2 = other.trailing_zeros() as usize;
                        other &= other - 1;
                        self.checks += 1;
                        let (cl, cr) = (c1.min(c2), c1.max(c2));
                        if let Some(e) = corner_rule(&arr, (r1, cl), (r1, cr), (r2, cl), (r2, cr)) {
                            return Some(e);
                        }
                    }
                }
                // columns c1 < c2 of stack b
                let (c1, c2) = (b * 3 + i1, b * 3 + i2);
                let mut both = cs[c1] & cs[c2];
                while both != 0 {
                    let ra = both.trailing_zeros() as usize;
                    both &= both - 1;
                    let mut other = (cs[c1] | cs[c2]) & self.col_free[c1] & self.col_free[c2] & !STACK_MASK[ra / 3];
                    while other != 0 {
                        let rb = other.trailing_zeros() as usize;
                        other &= other - 1;
                        self.checks += 1;
                        let (rt, rbm) = (ra.min(rb), ra.max(rb));
                        if let Some(e) = corner_rule(&arr, (rt, c1), (rt, c2), (rbm, c1), (rbm, c2)) {
                            return Some(e);
                        }
                    }
                }
            }
        }
        None
    }

    /// Reference closure: every value of a live rectangle without support (four domains,
    /// product <= 256) is removed.
    fn scan_full(&mut self, state: &State) -> Option<((usize, usize), u16)> {
        self.scans += 1;
        let mut arr = [[0u16; 16]; 9];
        for b in 0..9 {
            arr[b] = state.boxen[b].to_array();
        }
        for r in &self.live {
            let pos: [(usize, usize); 4] = std::array::from_fn(|k| (r[k] as usize / 9, r[k] as usize % 9));
            let m: [u16; 4] = std::array::from_fn(|k| cell(&arr, pos[k].0, pos[k].1));
            let (ad, bc) = (m[0] & m[3], m[1] & m[2]);
            if ad == 0 || bc == 0 || (15 - ad.leading_zeros()) <= bc.trailing_zeros() {
                continue;
            }
            let sz: u32 = m.iter().map(|x| x.count_ones()).product();
            if sz > 256 {
                continue;
            }
            let mut sup = [0u16; 4];
            let mut a = m[0];
            while a != 0 {
                let va = a & a.wrapping_neg();
                a ^= va;
                let mut b = m[1] & !va;
                while b != 0 {
                    let vb = b & b.wrapping_neg();
                    b ^= vb;
                    let mut c = m[2] & !va;
                    while c != 0 {
                        let vc = c & c.wrapping_neg();
                        c ^= vc;
                        let mut d = m[3] & !vb & !vc;
                        while d != 0 {
                            let vd = d & d.wrapping_neg();
                            d ^= vd;
                            if va == vd && vb == vc && va > vb {
                                continue;
                            }
                            sup[0] |= va;
                            sup[1] |= vb;
                            sup[2] |= vc;
                            sup[3] |= vd;
                        }
                    }
                }
            }
            for k in 0..4 {
                if sup[k] != m[k] {
                    return Some((pos[k], sup[k]));
                }
            }
        }
        None
    }

    #[inline(always)]
    fn closure(&mut self, state: &mut State) -> bool {
        if self.mode == 0 {
            return true;
        }
        self.closures += 1;
        loop {
            let e = if self.mode == 1 { self.scan_fast(state) } else { self.scan_full(state) };
            let Some(((r, c), mask)) = e else { return true };
            self.elims += 1;
            if mask == 0 {
                self.ur_fails += 1;
                return false;
            }
            let mut keep = [0xffffu16; 16];
            keep[(r % 3) * 4 + c % 3] = mask;
            if !box_restrict::<0>(state, (r / 3) * 3 + c / 3, V16::load(&A16(keep))) {
                self.ur_fails += 1;
                return false;
            }
        }
    }

    fn branch<const VERTICAL: usize>(&mut self, band_idx: usize, value_configurations: V8, this: V8, state: &mut State) {
        self.stats.branch_nodes += 1;
        self.stats.candidates_tried += 1;
        let mut state_copy = *state;
        let b = &mut state_copy.bands[VERTICAL][band_idx];
        b.eliminations = b.eliminations.or(value_configurations.xor(this));
        if band_eliminate::<VERTICAL>(&mut state_copy, band_idx, 0) && self.closure(&mut state_copy) {
            self.count_solutions(&mut state_copy);
            if self.num_solutions == self.limit {
                return;
            }
        }
        self.stats.candidates_tried += 1;
        let b = &mut state.bands[VERTICAL][band_idx];
        b.eliminations = b.eliminations.or(this);
        if band_eliminate::<VERTICAL>(state, band_idx, 0) && self.closure(state) {
            self.count_solutions(state);
        }
    }

    fn count_solutions(&mut self, state: &mut State) {
        if self.volume {
            let Some((band, d, c)) = choose_vol_noinline(&self.t, state) else {
                self.num_solutions += 1;
                if self.num_solutions == 1 {
                    self.solution = *state;
                }
                return;
            };
            let vc = state.bands[band / 3][band % 3].configurations.and(V8::splat(1 << d));
            let this = vc.and(V8::load(&LANES[c]));
            if band < 3 {
                self.branch::<0>(band, vc, this, state);
            } else {
                self.branch::<1>(band - 3, vc, this, state);
            }
        } else {
            let (band, value_mask) = choose_band_and_value_to_branch(state);
            if band == NONE {
                self.num_solutions += 1;
                if self.num_solutions == 1 {
                    self.solution = *state;
                }
                return;
            }
            let bi = MOD3[band as usize];
            let vc = state.bands[band as usize / 3][bi].configurations.and(value_mask);
            let this = vc.xor(clear_low_bit(vc));
            if band < 3 {
                self.branch::<0>(bi, vc, this, state);
            } else {
                self.branch::<1>(bi, vc, this, state);
            }
        }
    }
}

impl Solver for VolUr {
    fn name(&self) -> &'static str {
        self.name
    }
    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        self.limit = limit;
        self.num_solutions = 0;
        if self.mode != 0 {
            self.row_free = [0; 9];
            self.col_free = [0; 9];
            for i in 0..81 {
                if !(b'1'..=b'9').contains(&puzzle[i]) {
                    self.row_free[i / 9] |= 1 << (i % 9);
                    self.col_free[i % 9] |= 1 << (i / 9);
                }
            }
            if self.mode == 2 {
                let free = |c: u8| !(b'1'..=b'9').contains(&puzzle[c as usize]);
                self.live.clear();
                for r in &self.rects {
                    if r.iter().all(|&c| free(c)) {
                        self.live.push(*r);
                    }
                }
            }
        }
        let mut state = State::new();
        if init_vanilla_by_band(puzzle, &mut state) && self.closure(&mut state) {
            self.count_solutions(&mut state);
            if self.num_solutions > 0 {
                extract_solution(&self.solution, solution);
                // Repair the count (see the module comment).
                if self.mode != 0 && limit >= 2 && self.num_solutions == 1 {
                    let s = *solution;
                    let free = |c: u8| !(b'1'..=b'9').contains(&puzzle[c as usize]);
                    if self.rects.iter().any(|r| s[r[0] as usize] == s[r[3] as usize] && s[r[1] as usize] == s[r[2] as usize] && r.iter().all(|&c| free(c))) {
                        self.num_solutions = 2;
                    }
                }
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

impl Drop for VolUr {
    fn drop(&mut self) {
        if std::env::var("MATH_STATS").is_ok() && self.mode != 0 {
            eprintln!("{}: closures {} scans {} rectangle_checks {} eliminations {} failures_by_rule {}", self.name, self.closures, self.scans, self.checks, self.elims, self.ur_fails);
        }
    }
}
