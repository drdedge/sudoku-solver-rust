//! Stage 2 alternative: incremental band-bitboard search (JCZSolve family) on the front
//! end's state. Only the (digit, band) words touched by a guess are re-evaluated, through a
//! dirty worklist, instead of the front end's whole-board rounds.
//!
//! Ported from hydrosudoku's `subband` engine (third_party/competitors/hydrosudoku/src/
//! subband.rs, BSD-2-Clause, Copyright (c) 2026 Tássio Virgínio (Antunes.T)), which credits
//! the exact S3 mini-row closure tables, the dirty worklist, the BMI2 `pext` condense and
//! the bit-sliced naked-single lookup to fastdoku (BSD-2-Clause, Copyright (c) 2026
//! rocketbombs) and the band-by-digit representation to zhouyundong_2012 (JCZSolve),
//! champagne and JasonLion. See `engine/LICENSE-hydrosudoku`. Changes here: the state is
//! taken from the front end's band words (no clue scan), the solution is handed back as
//! band words, and the engine counts its guesses.
//!
//! Layout: `poss[9 * band + digit]`, bit = 9 * row_in_band + column (the front end's).

const ALL: u32 = 0o777_777_777;

const PERMS: [u16; 6] = {
    let p = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
    let mut out = [0u16; 6];
    let mut k = 0;
    while k < 6 {
        let mut r = 0;
        while r < 3 {
            out[k] |= 1 << (3 * r + p[k][r]);
            r += 1;
        }
        k += 1;
    }
    out
};

static FORCED: [u16; 512] = {
    let mut t = [0u16; 512];
    let mut s = 0usize;
    while s < 512 {
        let mut acc = 0x1ffu16;
        let mut any = false;
        let mut k = 0;
        while k < 6 {
            if PERMS[k] & s as u16 == PERMS[k] {
                acc &= PERMS[k];
                any = true;
            }
            k += 1;
        }
        t[s] = if any { acc } else { 0 };
        s += 1;
    }
    t
};

const fn expand(m: usize) -> u32 {
    let mut out = 0u32;
    let mut i = 0;
    while i < 9 {
        if m & (1 << i) != 0 {
            out |= 0b111 << (9 * (i / 3) + 3 * (i % 3));
        }
        i += 1;
    }
    out
}

static EXPAND: [u32; 512] = {
    let mut t = [0u32; 512];
    let mut m = 0;
    while m < 512 {
        t[m] = expand(m);
        m += 1;
    }
    t
};

/// Cells of the mini-rows that take part in at least one of the 6 row->box arrangements.
static CLOSED_CELLS: [u32; 512] = {
    let mut t = [0u32; 512];
    let mut s = 0usize;
    while s < 512 {
        let mut c = 0u16;
        let mut k = 0;
        while k < 6 {
            if PERMS[k] & s as u16 == PERMS[k] {
                c |= PERMS[k];
            }
            k += 1;
        }
        t[s] = expand(c as usize);
        s += 1;
    }
    t
};

/// Mini-rows (as 9-bit index sets) whose column holds the digit in exactly one row.
static COL_SINGLE: [u16; 512] = {
    let mut t = [0u16; 512];
    let mut c = 0usize;
    while c < 512 {
        let mut b = 0;
        while b < 3 {
            let cb = (c >> (3 * b)) & 7;
            if cb != 0 && cb & (cb - 1) == 0 {
                t[c] |= 0o111 << b;
            }
            b += 1;
        }
        c += 1;
    }
    t
};

/// What the other two bands keep: columns that hold this band's digit for sure are cleared.
static NEIGH_OK: [u32; 512] = {
    let mut t = [0u32; 512];
    let mut c = 0usize;
    while c < 512 {
        let mut cleared = 0u32;
        let mut b = 0;
        while b < 3 {
            let cb = ((c >> (3 * b)) & 7) as u32;
            if cb != 0 && cb & (cb - 1) == 0 {
                let j = 3 * b as u32 + cb.trailing_zeros();
                cleared |= 0o001_001_001 << j;
            }
            b += 1;
        }
        t[c] = ALL & !cleared;
        c += 1;
    }
    t
};

/// Placing a digit at `pos`: the digit's band word keeps `pos` and loses its row and box.
static SAME_BAND_OK: [u32; 27] = {
    let mut t = [0u32; 27];
    let mut pos = 0usize;
    while pos < 27 {
        let (row, boxcol) = (pos / 9, (pos % 9) / 3);
        let row_mask = 0x1ffu32 << (9 * row);
        let box_mask = (0b111u32 << (3 * boxcol)) * 0o001_001_001;
        t[pos] = (ALL & !(row_mask | box_mask)) | (1 << pos);
        pos += 1;
    }
    t
};

#[cfg(all(target_arch = "x86_64", target_feature = "bmi2"))]
#[inline(always)]
fn shrink_band(m: u32) -> u32 {
    unsafe { core::arch::x86_64::_pext_u32(m | (m >> 1) | (m >> 2), 0o111_111_111) }
}

#[cfg(not(all(target_arch = "x86_64", target_feature = "bmi2")))]
static MINIROW_OCC: [u8; 512] = {
    let mut t = [0u8; 512];
    let mut x = 0usize;
    while x < 512 {
        let mut i = 0;
        while i < 3 {
            if (x >> (3 * i)) & 7 != 0 {
                t[x] |= 1 << i;
            }
            i += 1;
        }
        x += 1;
    }
    t
};

#[cfg(not(all(target_arch = "x86_64", target_feature = "bmi2")))]
#[inline(always)]
fn shrink_band(m: u32) -> u32 {
    unsafe {
        let r0 = *MINIROW_OCC.get_unchecked((m & 0x1ff) as usize) as u32;
        let r1 = *MINIROW_OCC.get_unchecked(((m >> 9) & 0x1ff) as usize) as u32;
        let r2 = *MINIROW_OCC.get_unchecked(((m >> 18) & 0x1ff) as usize) as u32;
        r0 | (r1 << 3) | (r2 << 6)
    }
}

#[derive(Clone, Copy)]
pub struct State {
    pub poss: [u32; 27],
    dirty: u32,
    unsolved: [u32; 3],
    pairs: [u32; 3],
}

struct Unsat;

impl State {
    /// From the front end's band words `b[digit][band]` at a fixpoint: every cell with one
    /// candidate is taken as solved (the front end has removed it from its peers).
    #[inline(always)]
    pub fn from_boards(b: &[[u32; 4]; 12]) -> State {
        let mut poss = [0u32; 27];
        let mut unsolved = [0u32; 3];
        for band in 0..3 {
            let (mut c1, mut c2) = (0u32, 0u32);
            for d in 0..9 {
                let w = b[d][band];
                poss[9 * band + d] = w;
                c2 |= c1 & w;
                c1 |= w;
            }
            unsolved[band] = c2;
        }
        State { poss, dirty: 0, unsolved, pairs: [0; 3] }
    }

    /// [`Self::from_boards`] when the undecided cells are known (the round front end's
    /// complement of `ones`): a transposition only.
    #[inline(always)]
    pub fn from_boards_open(b: &[[u32; 4]; 12], unsolved: [u32; 3]) -> State {
        let mut poss = [0u32; 27];
        for band in 0..3 {
            for d in 0..9 {
                poss[9 * band + d] = b[d][band];
            }
        }
        State { poss, dirty: 0, unsolved, pairs: [0; 3] }
    }

    /// From band words `poss[9 * band + digit]` at a fixpoint and the undecided cells of each
    /// band (the cell-major front end's direct hand-over; same state as [`Self::from_boards`]).
    #[inline(always)]
    pub fn from_words(poss: [u32; 27], unsolved: [u32; 3]) -> State {
        State { poss, dirty: 0, unsolved, pairs: [0; 3] }
    }

    #[inline(always)]
    unsafe fn update_subband(&mut self, sb: usize) -> Result<u32, Unsat> {
        let m = *self.poss.get_unchecked(sb);
        let s = shrink_band(m) as usize;
        let allowed = *CLOSED_CELLS.get_unchecked(s);
        if allowed == 0 {
            return Err(Unsat);
        }
        let m = m & allowed;

        let cols = ((m | (m >> 9) | (m >> 18)) & 0x1ff) as usize;
        let ok = *NEIGH_OK.get_unchecked(cols);
        let n1 = if sb >= 18 { sb - 18 } else { sb + 9 };
        let n2 = if sb >= 9 { sb - 9 } else { sb + 18 };
        let o1 = *self.poss.get_unchecked(n1);
        let o2 = *self.poss.get_unchecked(n2);
        let w1 = o1 & ok;
        let w2 = o2 & ok;
        *self.poss.get_unchecked_mut(n1) = w1;
        *self.poss.get_unchecked_mut(n2) = w2;
        let mut dirty = (((w1 != o1) as u32) << n1) | (((w2 != o2) as u32) << n2);

        let solved_mr = *FORCED.get_unchecked(s) & *COL_SINGLE.get_unchecked(cols);
        if solved_mr == 0 {
            *self.poss.get_unchecked_mut(sb) = m;
            return Ok(dirty);
        }
        let solved = *EXPAND.get_unchecked(solved_mr as usize) & m;
        let keep = !solved;
        let band = sb / 9;
        *self.unsolved.get_unchecked_mut(band) &= keep;
        dirty |= self.sweep_band(band * 9, keep) & !(1 << sb);
        *self.poss.get_unchecked_mut(sb) = m;
        Ok(dirty)
    }

    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
    #[inline(always)]
    unsafe fn sweep_band(&mut self, base: usize, keep: u32) -> u32 {
        use core::arch::x86_64::*;
        let p = self.poss.as_mut_ptr().add(base);
        let old = _mm256_loadu_si256(p as *const __m256i);
        let new = _mm256_and_si256(old, _mm256_set1_epi32(keep as i32));
        _mm256_storeu_si256(p as *mut __m256i, new);
        let same = _mm256_movemask_ps(_mm256_castsi256_ps(_mm256_cmpeq_epi32(old, new)));
        let mut dirty = ((!same as u32) & 0xff) << base;
        let ov = *p.add(8);
        let nv = ov & keep;
        *p.add(8) = nv;
        dirty |= ((nv != ov) as u32) << (base + 8);
        dirty
    }

    #[cfg(not(all(target_arch = "x86_64", target_feature = "avx2")))]
    #[inline(always)]
    unsafe fn sweep_band(&mut self, base: usize, keep: u32) -> u32 {
        let mut dirty = 0;
        for d in 0..9 {
            let o = base + d;
            let ov = *self.poss.get_unchecked(o);
            let nv = ov & keep;
            *self.poss.get_unchecked_mut(o) = nv;
            dirty |= ((nv != ov) as u32) << o;
        }
        dirty
    }

    #[inline(always)]
    fn update_all(&mut self) -> Result<(), Unsat> {
        let mut pending = self.dirty;
        loop {
            let mut batch = pending;
            if batch == 0 {
                self.dirty = 0;
                return Ok(());
            }
            pending = 0;
            while batch != 0 {
                let sb = batch.trailing_zeros() as usize;
                batch &= batch - 1;
                pending &= !(1 << sb);
                pending |= unsafe { self.update_subband(sb)? };
            }
        }
    }

    #[inline(always)]
    fn is_solved(&self) -> bool {
        self.unsolved[0] | self.unsolved[1] | self.unsolved[2] == 0
    }

    #[inline(always)]
    fn naked_singles(&mut self) -> Result<bool, Unsat> {
        let mut placed = false;
        for band in 0..3 {
            let base = band * 9;
            let (mut c1, mut c2, mut c3) = (0u32, 0u32, 0u32);
            for d in 0..9 {
                let m = unsafe { *self.poss.get_unchecked(base + d) };
                c3 |= c2 & m;
                c2 |= c1 & m;
                c1 |= m;
            }
            if c1 != ALL {
                return Err(Unsat);
            }
            self.pairs[band] = c2 ^ c3;
            let mut singles = (c1 ^ c2) & self.unsolved[band];
            if singles == 0 {
                continue;
            }
            let sl = unsafe {
                let p = |d: usize| *self.poss.get_unchecked(base + d);
                [p(1) | p(3) | p(5) | p(7), p(2) | p(3) | p(6) | p(7), p(4) | p(5) | p(6) | p(7), p(8)]
            };
            while singles != 0 {
                let bit = singles & singles.wrapping_neg();
                singles &= singles - 1;
                placed = true;
                let pos = bit.trailing_zeros() as usize;
                let d = (((sl[0] >> pos) & 1) | (((sl[1] >> pos) & 1) << 1) | (((sl[2] >> pos) & 1) << 2) | (((sl[3] >> pos) & 1) << 3)) as usize;
                if d >= 9 {
                    return Err(Unsat);
                }
                unsafe {
                    let cur = self.poss.get_unchecked_mut(base + d);
                    if *cur & bit == 0 {
                        return Err(Unsat);
                    }
                    *cur &= *SAME_BAND_OK.get_unchecked(pos);
                }
                self.dirty |= 1 << (base + d);
            }
        }
        Ok(placed)
    }

    #[inline(always)]
    fn full_update(&mut self) -> Result<(), Unsat> {
        loop {
            self.update_all()?;
            if self.is_solved() {
                return Ok(());
            }
            if !self.naked_singles()? {
                return Ok(());
            }
        }
    }
}

/// Bounded search. `count` / `first` / `guesses` / `tried` / `aborted` are its results.
pub struct Jcz {
    pub limit: u32,
    pub count: u32,
    pub first: [u32; 27],
    pub guesses: u32,
    pub tried: u32,
    pub budget: u32,
    pub aborted: bool,
}

impl Jcz {
    /// Search from a front-end fixpoint.
    #[inline(always)]
    pub fn run(&mut self, state: &mut State) {
        self.solve_from(state);
    }

    fn descend(&mut self, state: &mut State) {
        if state.is_solved() {
            if self.count == 0 {
                self.first = state.poss;
            }
            self.count += 1;
            return;
        }
        if self.guesses >= self.budget {
            self.aborted = true;
            return;
        }
        self.guesses += 1;
        if !self.guess_pair(state) {
            self.guess_cell(state);
        }
    }

    #[inline]
    fn solve_from(&mut self, state: &mut State) {
        if state.full_update().is_ok() {
            self.descend(state);
        }
    }

    fn guess_pair(&mut self, state: &mut State) -> bool {
        for band in 0..3 {
            let pairs = state.pairs[band];
            if pairs == 0 {
                continue;
            }
            let bit = pairs & pairs.wrapping_neg();
            let pos = bit.trailing_zeros() as usize;
            // a band has 27 cells, so its masks are 27 bits wide
            index_hint!(pos < 27);
            let base = band * 9;
            let mut first = true;
            for d in 0..9 {
                if state.poss[base + d] & bit == 0 {
                    continue;
                }
                self.tried += 1;
                if first {
                    first = false;
                    let mut copy = *state;
                    copy.poss[base + d] &= SAME_BAND_OK[pos];
                    copy.dirty |= 1 << (base + d);
                    self.solve_from(&mut copy);
                    if self.count >= self.limit || self.aborted {
                        return true;
                    }
                    state.poss[base + d] &= !bit;
                    state.dirty |= 1 << (base + d);
                } else {
                    state.poss[base + d] &= SAME_BAND_OK[pos];
                    state.dirty |= 1 << (base + d);
                    self.solve_from(state);
                    return true;
                }
            }
            self.solve_from(state);
            return true;
        }
        false
    }

    fn guess_cell(&mut self, state: &mut State) {
        let mut best = usize::MAX;
        let mut best_n = u32::MAX;
        let mut best_bit = 0u32;
        for band in 0..3 {
            let unsolved = state.unsolved[band];
            if unsolved == 0 {
                continue;
            }
            let bit = unsolved & unsolved.wrapping_neg();
            let mut n = 0;
            for d in 0..9 {
                n += (state.poss[band * 9 + d] & bit != 0) as u32;
            }
            if n < best_n {
                best_n = n;
                best = band;
                best_bit = bit;
            }
        }
        if best == usize::MAX {
            return;
        }
        let pos = best_bit.trailing_zeros() as usize;
        // a band has 27 cells, so its masks are 27 bits wide
        index_hint!(pos < 27);
        let base = best * 9;
        for d in 0..9 {
            if state.poss[base + d] & best_bit == 0 {
                continue;
            }
            self.tried += 1;
            let mut copy = *state;
            copy.poss[base + d] &= SAME_BAND_OK[pos];
            copy.dirty |= 1 << (base + d);
            self.solve_from(&mut copy);
            if self.count >= self.limit || self.aborted {
                return;
            }
            state.poss[base + d] &= !best_bit;
            state.dirty |= 1 << (base + d);
        }
    }
}
