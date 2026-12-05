//! Band-level template elimination, run once at the root of the triad search.
//!
//! A *template* of a digit is one placement of it in all 81 cells: one row permutation per
//! horizontal band (which mini-row of each box holds the digit) and one column permutation
//! per stack. A band configuration (tdoku's term for the row or column permutation of a digit
//! in a band) that lies on no template whose cells are all still candidates can never be part
//! of a solution, yet tdoku's propagation, which looks at one band and one box at a time,
//! does not always see it. This pass removes every such configuration, for every digit, and
//! repeats until nothing more is removed; then the ordinary propagation runs on the result.
//!
//! The test per digit: fix the three row permutations (one per horizontal band); the three
//! stacks are then independent, and the column permutations of stack j that fit are the AND
//! of three 6-bit sets, one per box of the stack. Enumerating the at most 6^3 = 216 row
//! triples gives the live row permutations and the live column permutations; every other
//! configuration of the digit is eliminated. Digits whose band network is a star (fewer than
//! two undecided horizontal bands or fewer than two undecided vertical bands) are skipped:
//! there tdoku's propagation is already complete.
//!
//! Two kernels compute the same per-digit result (the sets of live row and column
//! permutations), bit for bit:
//! - `kernel_scalar`, the reference and the one WebAssembly and non-AVX2 targets use: the
//!   216-triple enumeration above, with packed byte words;
//! - `avx2::kernel` (x86-64 with AVX2): a re-implementation, not a port, of the factorisation
//!   used by Sudoku Race's per-digit filter (`src/challenger/compact.hpp`, `ternary.hpp`, by
//!   Jaykob Detar, MIT): the 27 column triples of a band (minicolumn of the digit in the box
//!   of each stack) are the bits of a 27-bit word; each of the 6 row permutations of a band is
//!   one of 8 lanes, whose word is the AND of three per-box factors; the three bands combine
//!   in 8 lanes (the 2^3 ways the column triples of bands 1 and 2 follow from band 0's) by
//!   fixed variable shifts of the ternary digits. Here a per-box factor is one permute from an
//!   8-word table per stack instead of Sudoku Race's 48 KB factor tables, and only the live
//!   permutation sets are produced (no cell domains).
//! The `_ts` variant forces the scalar kernel, `_tk` runs both and panics on any difference.
//!
//! The `avx2` module follows Sudoku Race's design closely enough that its notices apply
//! (full texts in `engine/LICENSE-sudoku-race`):
//! - Sudoku Race original contributions: MIT License, Copyright (c) 2026 Jaykob Detar.
//! - fastdoku- and Tdoku-derived parts of Sudoku Race: BSD 2-Clause License,
//!   Copyright (c) 2019, Tom Dillon; Copyright (c) 2026, rocketbombs.
//!
//! Origin: our own code (research/combinatorics idea 1, band-level form; root-only use and
//! measurements by the round-2 literature scout, `research/equivalents/REPORT.md`; the vector
//! factorisation credited above).

use super::{band_eliminate, State, A8, V8};

/// Row (or column) permutations in this file's numbering.
const PERM: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
/// tdoku's configuration numbering: element of configuration c in peer box p.
const ELEM: [[usize; 3]; 6] = [[0, 1, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0], [0, 2, 1], [1, 0, 2]];

/// R3[i][box mask] (box in band i, mask bit 3 * minirow + minicol): byte a = column
/// permutations q (6 bits) with a candidate at (minirow a, minicol q(i)).
const fn r3() -> [[u32; 512]; 3] {
    let mut t = [[0u32; 512]; 3];
    let mut i = 0;
    while i < 3 {
        let mut m = 0;
        while m < 512 {
            let mut a = 0;
            while a < 3 {
                let bits = m >> (3 * a) & 7;
                let mut set = 0u32;
                let mut q = 0;
                while q < 6 {
                    if bits >> PERM[q][i] & 1 != 0 {
                        set |= 1 << q;
                    }
                    q += 1;
                }
                t[i][m] |= set << (8 * a);
                a += 1;
            }
            m += 1;
        }
        i += 1;
    }
    t
}
static R3: [[u32; 512]; 3] = r3();

/// DEAD_CFG[set of live permutations, this file's numbering] = dead configurations, tdoku's numbering.
const fn dead_cfg() -> [u8; 64] {
    let mut t = [0u8; 64];
    let mut alive = 0;
    while alive < 64 {
        let mut c = 0;
        while c < 6 {
            let mut k = 0;
            while k < 6 {
                if PERM[k][0] == ELEM[c][0] && PERM[k][1] == ELEM[c][1] && PERM[k][2] == ELEM[c][2] && alive >> k & 1 == 0 {
                    t[alive] |= 1 << c;
                }
                k += 1;
            }
            c += 1;
        }
        alive += 1;
    }
    t
}
static DEAD_CFG: [u8; 64] = dead_cfg();

#[inline(always)]
fn has_zero_byte(w: u32) -> bool {
    w.wrapping_sub(0x0001_0101) & !w & 0x0080_8080 != 0
}

/// For one band: the packed compatibility word of each of the 6 row permutations (byte j =
/// column permutations of stack j compatible with the permutation in box j) and a mask with
/// bit 4p set if permutation p has no candidate in some box.
#[inline(always)]
fn band_perms(r: [u32; 3], out: &mut [u32; 8]) -> u32 {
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

/// Digits (9-bit set) with >= 2 configurations in at least two horizontal and at least two
/// vertical bands.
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

/// `masks[d][box]` = 9-bit set (3 * minirow + minicol) of the cells of the box where digit d
/// is still a candidate.
#[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
#[inline(always)]
fn digit_box_masks_vec(state: &State) -> [[u16; 9]; 9] {
    use core::arch::x86_64::*;
    let mut m = [[0u16; 9]; 9];
    for bx in 0..9 {
        let v = state.boxen[bx].0;
        for d in 0..9 {
            // SAFETY: the cfg guarantees AVX2 and BMI2 (and AVX-512BW/VL for the first form)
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
#[inline(always)]
fn digit_box_masks_scalar(state: &State) -> [[u16; 9]; 9] {
    let mut m = [[0u16; 9]; 9];
    for bx in 0..9 {
        let a = state.boxen[bx].to_array();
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

/// Which per-digit kernel `eliminate` uses.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kernel {
    /// AVX2 where the build has it, else the scalar kernel
    Auto,
    /// always the scalar kernel (the WebAssembly path)
    Scalar,
    /// both, panicking on any difference; returns the scalar result
    Check,
}

/// Per-digit results compared by `Kernel::Check` (for tests).
pub(super) static CHECKED: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// The scalar kernel: live row permutations of bands 0..3 and live column permutations of
/// stacks 0..3 (6-bit sets, `PERM` numbering) of one digit, from its 9 box masks; None if
/// the digit has no template.
#[inline(always)]
fn kernel_scalar(m: &[u16; 9]) -> Option<[u8; 6]> {
    // per horizontal band: compatibility words of its live row permutations
    let mut c = [[0u32; 6]; 3];
    let mut pid = [[0u8; 6]; 3];
    let mut n = [0usize; 3];
    for i in 0..3 {
        let r = [R3[i][m[i * 3] as usize], R3[i][m[i * 3 + 1] as usize], R3[i][m[i * 3 + 2] as usize]];
        let mut x = [0u32; 8];
        let dead = band_perms(r, &mut x);
        for p in 0..6 {
            if dead >> (4 * p) & 1 == 0 {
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
        return None;
    }
    let mut alive = [0u8; 6];
    for (i, acc) in [a0, a1, a2].into_iter().enumerate() {
        for k in 0..n[i] {
            if acc >> k & 1 != 0 {
                alive[i] |= 1 << pid[i][k];
            }
        }
    }
    for j in 0..3 {
        alive[3 + j] = (vor >> (8 * j) & 63) as u8;
    }
    Some(alive)
}

/// The AVX2 kernel (same result as `kernel_scalar`). Bit x = c0 + 3 c1 + 9 c2 of a word is
/// the column triple "minicolumn c_s in the box of stack s" for one band.
#[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
mod avx2 {
    use super::PERM;
    use core::arch::x86_64::*;

    const STRIDE: [u32; 3] = [1, 3, 9];
    #[repr(align(32))]
    struct Y([u32; 8]);

    /// column triples whose minicolumn in stack s is in `subset` (3 bits)
    const fn coord(s: usize, subset: u32) -> u32 {
        let mut w = 0;
        let mut x = 0;
        while x < 27 {
            if subset >> (x / STRIDE[s] % 3) & 1 != 0 {
                w |= 1 << x;
            }
            x += 1;
        }
        w
    }
    const fn coord_y() -> [Y; 3] {
        let mut t = [Y([0; 8]), Y([0; 8]), Y([0; 8])];
        let mut s = 0;
        while s < 3 {
            let mut i = 0;
            while i < 8 {
                t[s].0[i] = coord(s, i as u32);
                i += 1;
            }
            s += 1;
        }
        t
    }
    /// lane h < 6: shift that brings minirow PERM[h][s] of a box mask to bits 0..3; lanes 6, 7: 9 (empty)
    const fn shift_y() -> [Y; 3] {
        let mut t = [Y([9; 8]), Y([9; 8]), Y([9; 8])];
        let mut s = 0;
        while s < 3 {
            let mut h = 0;
            while h < 6 {
                t[s].0[h] = 3 * PERM[h][s] as u32;
                h += 1;
            }
            s += 1;
        }
        t
    }
    /// lane l, axis s: digit s moves by +1 (mod 3) if bit s of l differs from `rev`, else by +2
    const fn tr_y(rev: usize, what: usize) -> [Y; 3] {
        let mut t = [Y([0; 8]), Y([0; 8]), Y([0; 8])];
        let mut s = 0;
        while s < 3 {
            let mut l = 0;
            while l < 8 {
                let positive = ((l >> s) & 1) ^ rev == 1;
                let step = if positive { 1 } else { 2 };
                t[s].0[l] = match what {
                    0 => coord(s, if positive { 3 } else { 1 }),
                    1 => step * STRIDE[s],
                    _ => (3 - step) * STRIDE[s],
                };
                l += 1;
            }
            s += 1;
        }
        t
    }
    static COORD: [Y; 3] = coord_y();
    static SHIFT: [Y; 3] = shift_y();
    static TMASK: [[Y; 3]; 2] = [tr_y(0, 0), tr_y(1, 0)];
    static TLEFT: [[Y; 3]; 2] = [tr_y(0, 1), tr_y(1, 1)];
    static TRIGHT: [[Y; 3]; 2] = [tr_y(0, 2), tr_y(1, 2)];
    /// minicolumn a in stack s
    const C1: [[u32; 3]; 3] = [[coord(0, 1), coord(0, 2), coord(0, 4)], [coord(1, 1), coord(1, 2), coord(1, 4)], [coord(2, 1), coord(2, 2), coord(2, 4)]];
    /// column permutation (PERM numbering) starting at a: (a, a+1, a+2) and (a, a+2, a+1) mod 3
    const POS: [u8; 3] = [0, 3, 4];
    const NEG: [u8; 3] = [1, 2, 5];

    #[inline(always)]
    unsafe fn ld(y: &Y) -> __m256i {
        _mm256_load_si256(y.0.as_ptr() as *const __m256i)
    }
    #[inline(always)]
    unsafe fn reduce(x: __m256i) -> u32 {
        let a = _mm_or_si128(_mm256_castsi256_si128(x), _mm256_extracti128_si256::<1>(x));
        let a = _mm_or_si128(a, _mm_shuffle_epi32::<0x4e>(a));
        let a = _mm_or_si128(a, _mm_shuffle_epi32::<0xb1>(a));
        _mm_cvtsi128_si32(a) as u32
    }
    #[inline(always)]
    unsafe fn translate<const REV: usize>(mut x: __m256i) -> __m256i {
        for s in 0..3 {
            let m = ld(&TMASK[REV][s]);
            x = _mm256_or_si256(
                _mm256_sllv_epi32(_mm256_and_si256(m, x), ld(&TLEFT[REV][s])),
                _mm256_srlv_epi32(_mm256_andnot_si256(m, x), ld(&TRIGHT[REV][s])),
            );
        }
        x
    }

    #[inline(always)]
    pub(super) fn kernel(m: &[u16; 9]) -> Option<[u8; 6]> {
        // SAFETY: the cfg guarantees AVX2; all loads are from 32-byte aligned statics
        unsafe {
            let seven = _mm256_set1_epi32(7);
            let mut pr = [_mm256_setzero_si256(); 3];
            let mut allowed = [0u32; 3];
            for b in 0..3 {
                // lane h: column triples compatible with row permutation h of band b
                let mut p = _mm256_set1_epi32(-1);
                for s in 0..3 {
                    let idx = _mm256_and_si256(_mm256_srlv_epi32(_mm256_set1_epi32(m[3 * b + s] as i32), ld(&SHIFT[s])), seven);
                    p = _mm256_and_si256(p, _mm256_permutevar8x32_epi32(ld(&COORD[s]), idx));
                }
                pr[b] = p;
                allowed[b] = reduce(p);
                if allowed[b] == 0 {
                    return None;
                }
            }
            // lane l, bit x: a template with band 0 on column triple x, bands 1 and 2 following by l
            let base = _mm256_and_si256(
                _mm256_set1_epi32(allowed[0] as i32),
                _mm256_and_si256(translate::<1>(_mm256_set1_epi32(allowed[1] as i32)), translate::<0>(_mm256_set1_epi32(allowed[2] as i32))),
            );
            if _mm256_testz_si256(base, base) != 0 {
                return None;
            }
            let sup = [reduce(base), reduce(translate::<0>(base)), reduce(translate::<1>(base))];
            let mut out = [0u8; 6];
            for b in 0..3 {
                let q = _mm256_and_si256(pr[b], _mm256_set1_epi32(sup[b] as i32));
                let z = _mm256_movemask_ps(_mm256_castsi256_ps(_mm256_cmpeq_epi32(q, _mm256_setzero_si256())));
                out[b] = (!z & 63) as u8;
            }
            let mut lanes = [0u32; 8];
            _mm256_storeu_si256(lanes.as_mut_ptr() as *mut __m256i, base);
            for s in 0..3 {
                let (mut pos, mut neg) = (0u32, 0u32);
                for (l, w) in lanes.iter().enumerate() {
                    if l >> s & 1 != 0 {
                        pos |= w;
                    } else {
                        neg |= w;
                    }
                }
                let mut v = 0u8;
                for a in 0..3 {
                    if pos & C1[s][a] != 0 {
                        v |= 1 << POS[a];
                    }
                    if neg & C1[s][a] != 0 {
                        v |= 1 << NEG[a];
                    }
                }
                out[3 + s] = v;
            }
            Some(out)
        }
    }
}

#[inline(always)]
fn kernel(m: &[u16; 9], k: Kernel) -> Option<[u8; 6]> {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
    {
        match k {
            Kernel::Auto => avx2::kernel(m),
            Kernel::Scalar => kernel_scalar(m),
            Kernel::Check => {
                let (a, b) = (kernel_scalar(m), avx2::kernel(m));
                assert_eq!(a, b, "template kernels differ on box masks {m:?}");
                CHECKED.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
                a
            }
        }
    }
    #[cfg(not(all(target_arch = "x86_64", target_feature = "avx2")))]
    {
        if k == Kernel::Check {
            CHECKED.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
        }
        kernel_scalar(m)
    }
}

#[inline(always)]
fn digit_box_masks(state: &State, k: Kernel) -> [[u16; 9]; 9] {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
    {
        match k {
            Kernel::Auto => digit_box_masks_vec(state),
            Kernel::Scalar => digit_box_masks_scalar(state),
            Kernel::Check => {
                let a = digit_box_masks_scalar(state);
                assert_eq!(a, digit_box_masks_vec(state), "digit box masks differ");
                a
            }
        }
    }
    #[cfg(not(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2")))]
    {
        let _ = k;
        digit_box_masks_scalar(state)
    }
}

/// Remove, to a fixpoint, every band configuration that lies on no live template of its
/// digit, propagating each round with tdoku's rules. False if the position has no solution.
#[inline(never)]
pub(super) fn eliminate(state: &mut State, k: Kernel) -> bool {
    // candidate cells of each digit when it was last found to have nothing to eliminate
    let mut known = [[0u16; 9]; 9];
    loop {
        let mut lanes = [[0u16; 8]; 6];
        for band in 0..6 {
            lanes[band] = state.bands[band / 3][band % 3].configurations.to_array();
        }
        let mut need = cyclic_digits(&lanes);
        if need == 0 {
            return true;
        }
        let masks = digit_box_masks(state, k);
        let mut elim = [[0u16; 8]; 6];
        let mut dirty = false;
        while need != 0 {
            let d = need.trailing_zeros() as usize;
            need &= need - 1;
            let m = &masks[d];
            if *m == known[d] {
                continue;
            }
            let Some(alive) = kernel(m, k) else {
                return false; // the digit has no template at all
            };
            let bit = 1u16 << d;
            let mut clean = true;
            for band in 0..6 {
                let mut dead = DEAD_CFG[alive[band] as usize];
                while dead != 0 {
                    let cfg = dead.trailing_zeros() as usize;
                    dead &= dead - 1;
                    if lanes[band][cfg] & bit != 0 {
                        elim[band][cfg] |= bit;
                        clean = false;
                    }
                }
            }
            if clean {
                known[d] = *m;
            } else {
                dirty = true;
            }
        }
        if !dirty {
            return true;
        }
        for band in 0..6 {
            let (v, b) = (band / 3, band % 3);
            let e = V8::load(&A8(elim[band])).and(state.bands[v][b].configurations);
            if e.is_zero() {
                continue;
            }
            state.bands[v][b].eliminations = state.bands[v][b].eliminations.or(e);
            let ok = if v == 0 { band_eliminate::<0>(state, b, 0) } else { band_eliminate::<1>(state, b, 0) };
            if !ok {
                return false;
            }
        }
    }
}
