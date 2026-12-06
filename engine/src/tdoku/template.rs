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
//! - `simd128::kernel` (WebAssembly simd128): the AVX2 kernel's algorithm on two v128 halves
//!   (no variable shifts or 8-lane permutes there; see the module);
//! - `avx2::kernel512` (AVX-512 F/BW/VL builds, variant `_t5` only): the AVX2 kernel with its
//!   two pairs of independent translates as single 16-lane operations and the outputs from
//!   test masks; timed level with the AVX2 kernel (DECISIONS.md, round 3 kernel track).
//! The `_ts` variant forces the scalar kernel, `_tk` runs all of the build's kernels and
//! panics on any difference.
//!
//! The `avx2` module (including `kernel512`) and the `simd128` module, which is the same
//! algorithm on 128-bit vectors, follow Sudoku Race's design closely enough that its notices
//! apply (full texts in `engine/LICENSE-sudoku-race`, which therefore also ships with the
//! `.wasm` package):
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
/// simd128: the low and high candidate bytes of a box's 16 lanes narrowed to two byte
/// vectors; digit d is then the sign bit after a uniform left shift (`i8x16_bitmask`), and
/// the 9 cells (lanes 0..3, 4..7, 8..11 without the fourth of each) are compacted.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
#[inline(always)]
fn digit_box_masks_wasm(state: &State) -> [[u16; 9]; 9] {
    use core::arch::wasm32::*;
    let mut m = [[0u16; 9]; 9];
    let compact = |x: u32| (x & 7 | x >> 1 & 0x38 | x >> 2 & 0x1c0) as u16;
    for bx in 0..9 {
        let a = state.boxen[bx].to_array();
        // SAFETY: two 16-byte loads from a 32-byte array
        let (lo, hi) = unsafe { (v128_load(a.as_ptr() as *const v128), v128_load(a.as_ptr().add(8) as *const v128)) };
        let ff = u16x8_splat(0xff);
        let low = u8x16_narrow_i16x8(v128_and(lo, ff), v128_and(hi, ff));
        let high = u8x16_narrow_i16x8(u16x8_shr(lo, 8), u16x8_shr(hi, 8));
        m[0][bx] = compact(u8x16_bitmask(i8x16_shl(low, 7)) as u32);
        m[1][bx] = compact(u8x16_bitmask(i8x16_shl(low, 6)) as u32);
        m[2][bx] = compact(u8x16_bitmask(i8x16_shl(low, 5)) as u32);
        m[3][bx] = compact(u8x16_bitmask(i8x16_shl(low, 4)) as u32);
        m[4][bx] = compact(u8x16_bitmask(i8x16_shl(low, 3)) as u32);
        m[5][bx] = compact(u8x16_bitmask(i8x16_shl(low, 2)) as u32);
        m[6][bx] = compact(u8x16_bitmask(i8x16_shl(low, 1)) as u32);
        m[7][bx] = compact(u8x16_bitmask(low) as u32);
        m[8][bx] = compact(u8x16_bitmask(i8x16_shl(high, 7)) as u32);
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
    /// the AVX-512 kernel where the build has AVX-512 F/BW/VL, else as `Auto` (variant
    /// `_t5`; timed level with the AVX2 kernel, so not the default)
    Avx512,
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

/// Bit x = c0 + 3 c1 + 9 c2 of a band word is the column triple "minicolumn c_s in the box
/// of stack s" (the vector kernels' encoding).
#[allow(dead_code)]
const STRIDE: [u32; 3] = [1, 3, 9];
/// column triples whose minicolumn in stack s is in `subset` (3 bits)
#[allow(dead_code)]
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

/// The AVX2 kernel (same result as `kernel_scalar`). Bit x = c0 + 3 c1 + 9 c2 of a word is
/// the column triple "minicolumn c_s in the box of stack s" for one band.
#[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
mod avx2 {
    use super::{coord, PERM, STRIDE};
    use core::arch::x86_64::*;

    #[repr(align(32))]
    struct Y([u32; 8]);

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

    /// translate tables for 16 lanes: lanes 0..8 with `rev_lo`, lanes 8..16 with `rev_hi`
    #[cfg(all(target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vl"))]
    const fn tr_z(rev_lo: usize, rev_hi: usize, what: usize) -> [Z; 3] {
        let (lo, hi) = (tr_y(rev_lo, what), tr_y(rev_hi, what));
        let mut t = [Z([0; 16]), Z([0; 16]), Z([0; 16])];
        let mut s = 0;
        while s < 3 {
            let mut l = 0;
            while l < 8 {
                t[s].0[l] = lo[s].0[l];
                t[s].0[8 + l] = hi[s].0[l];
                l += 1;
            }
            s += 1;
        }
        t
    }
    #[cfg(all(target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vl"))]
    #[repr(align(64))]
    struct Z([u32; 16]);
    /// [translate::<1> | translate::<0>] (the base) and [translate::<0> | translate::<1>] (the supports)
    #[cfg(all(target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vl"))]
    static TZ: [[[Z; 3]; 3]; 2] = [[tr_z(1, 0, 0), tr_z(1, 0, 1), tr_z(1, 0, 2)], [tr_z(0, 1, 0), tr_z(0, 1, 1), tr_z(0, 1, 2)]];
    #[cfg(all(target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vl"))]
    #[inline(always)]
    unsafe fn translate_z<const W: usize>(mut x: __m512i) -> __m512i {
        let ldz = |z: &Z| _mm512_load_si512(z.0.as_ptr() as *const __m512i);
        for s in 0..3 {
            let m = ldz(&TZ[W][0][s]);
            x = _mm512_or_si512(_mm512_sllv_epi32(_mm512_and_si512(m, x), ldz(&TZ[W][1][s])), _mm512_srlv_epi32(_mm512_andnot_si512(m, x), ldz(&TZ[W][2][s])));
        }
        x
    }

    /// The AVX-512 kernel (same result): the AVX2 kernel with its two pairs of independent
    /// `translate`s done as one 16-lane translate each, and the outputs read from test masks
    /// (`vptestmd`) instead of compares, movemasks and a scalar lane loop.
    #[cfg(all(target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vl"))]
    #[inline(always)]
    pub(super) fn kernel512(m: &[u16; 9]) -> Option<[u8; 6]> {
        // SAFETY: the cfg guarantees AVX-512 F/BW/VL (and AVX2); aligned loads from statics
        unsafe {
            let seven = _mm256_set1_epi32(7);
            let mut pr = [_mm256_setzero_si256(); 3];
            let mut allowed = [0u32; 3];
            for b in 0..3 {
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
            let t = translate_z::<0>(_mm512_inserti64x4::<1>(_mm512_set1_epi32(allowed[1] as i32), _mm256_set1_epi32(allowed[2] as i32)));
            let base = _mm256_and_si256(_mm256_set1_epi32(allowed[0] as i32), _mm256_and_si256(_mm512_castsi512_si256(t), _mm512_extracti64x4_epi64::<1>(t)));
            if _mm256_testz_si256(base, base) != 0 {
                return None;
            }
            let u = translate_z::<1>(_mm512_broadcast_i64x4(base));
            let sup = [reduce(base), reduce(_mm512_castsi512_si256(u)), reduce(_mm512_extracti64x4_epi64::<1>(u))];
            let mut out = [0u8; 6];
            for b in 0..3 {
                out[b] = _mm256_test_epi32_mask(pr[b], _mm256_set1_epi32(sup[b] as i32)) & 63;
            }
            // lanes with bit s of the lane index set: 0xaa, 0xcc, 0xf0
            const PM: [u8; 3] = [0xaa, 0xcc, 0xf0];
            for s in 0..3 {
                let mut v = 0u8;
                for a in 0..3 {
                    let k = _mm256_test_epi32_mask(base, _mm256_set1_epi32(C1[s][a] as i32));
                    if k & PM[s] != 0 {
                        v |= 1 << POS[a];
                    }
                    if k & !PM[s] != 0 {
                        v |= 1 << NEG[a];
                    }
                }
                out[3 + s] = v;
            }
            Some(out)
        }
    }
}

/// The simd128 kernel (same result as `kernel_scalar`; same algorithm as the AVX2 kernel,
/// with the 8 lanes in two v128 halves). simd128 has no per-lane variable shifts and no
/// 8 x 32-bit permute, so: the per-box factors come from a scalar table lookup per minirow
/// and an `i32x4_shuffle` that places them by row permutation; each step of `translate`
/// computes both ternary rotations (+1 and +2) with uniform shifts and picks one per lane
/// with `v128_bitselect` (axes 0 and 1) or per half (axis 2: lanes 0..4 and 4..8 differ only
/// in bit 2 of the lane index).
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
mod simd128 {
    use super::{coord, PERM};
    use core::arch::wasm32::*;

    /// CT[s][subset of minicolumns] = column triples whose minicolumn in stack s is in subset
    const fn ct() -> [[u32; 8]; 3] {
        let mut t = [[0u32; 8]; 3];
        let mut s = 0;
        while s < 3 {
            let mut i = 0;
            while i < 8 {
                t[s][i] = coord(s, i as u32);
                i += 1;
            }
            s += 1;
        }
        t
    }
    static CT: [[u32; 8]; 3] = ct();
    const C1: [[u32; 3]; 3] = [[coord(0, 1), coord(0, 2), coord(0, 4)], [coord(1, 1), coord(1, 2), coord(1, 4)], [coord(2, 1), coord(2, 2), coord(2, 4)]];
    const POS: [u8; 3] = [0, 3, 4];
    const NEG: [u8; 3] = [1, 2, 5];
    /// the shuffle indices in `kernel`: lane h of box s reads minirow PERM[h][s]
    const SPELLED: [[usize; 6]; 3] = [[0, 0, 1, 1, 2, 2], [1, 2, 0, 2, 0, 1], [2, 1, 2, 0, 1, 0]];
    const _: () = {
        let mut s = 0;
        while s < 3 {
            let mut h = 0;
            while h < 6 {
                assert!(SPELLED[s][h] == PERM[h][s], "the shuffles in `kernel` must spell out PERM");
                h += 1;
            }
            s += 1;
        }
    };

    /// ternary digit of axis S (stride ST) moved by +1 (POSITIVE) or +2 (mod 3)
    #[inline(always)]
    fn rot<const ST: u32, const POSITIVE: bool>(x: v128) -> v128 {
        if POSITIVE {
            let m = u32x4_splat(coord_digits01(ST));
            v128_or(u32x4_shl(v128_and(x, m), ST), u32x4_shr(v128_andnot(x, m), 2 * ST))
        } else {
            let m = u32x4_splat(coord_digit0(ST));
            v128_or(u32x4_shl(v128_and(x, m), 2 * ST), u32x4_shr(v128_andnot(x, m), ST))
        }
    }
    const fn axis(st: u32) -> usize {
        match st {
            1 => 0,
            3 => 1,
            _ => 2,
        }
    }
    const fn coord_digits01(st: u32) -> u32 {
        coord(axis(st), 3)
    }
    const fn coord_digit0(st: u32) -> u32 {
        coord(axis(st), 1)
    }
    /// lanes of a half whose index has bit 0 / bit 1 set
    #[inline(always)]
    fn lanebit(axis: usize) -> v128 {
        if axis == 0 {
            i32x4(0, -1, 0, -1)
        } else {
            i32x4(0, 0, -1, -1)
        }
    }
    /// axes 0 and 1 of `translate` on one half (identical for both halves)
    #[inline(always)]
    fn tr01<const REV: bool>(mut x: v128) -> v128 {
        // positive (rotation by +1) where the lane bit differs from REV
        let (m0, m1) = (lanebit(0), lanebit(1));
        let (m0, m1) = if REV { (v128_not(m0), v128_not(m1)) } else { (m0, m1) };
        x = v128_bitselect(rot::<1, true>(x), rot::<1, false>(x), m0);
        v128_bitselect(rot::<3, true>(x), rot::<3, false>(x), m1)
    }
    /// `translate::<REV>` of the AVX2 kernel on lanes (lo = 0..4, hi = 4..8)
    #[inline(always)]
    fn translate<const REV: bool>(lo: v128, hi: v128) -> (v128, v128) {
        let (lo, hi) = (tr01::<REV>(lo), tr01::<REV>(hi));
        // axis 2: lane bit 2 is 0 in lo, 1 in hi; positive where it differs from REV
        if REV {
            (rot::<9, true>(lo), rot::<9, false>(hi))
        } else {
            (rot::<9, false>(lo), rot::<9, true>(hi))
        }
    }
    /// the same on 8 equal lanes
    #[inline(always)]
    fn translate_splat<const REV: bool>(x: u32) -> (v128, v128) {
        let y = tr01::<REV>(u32x4_splat(x));
        if REV {
            (rot::<9, true>(y), rot::<9, false>(y))
        } else {
            (rot::<9, false>(y), rot::<9, true>(y))
        }
    }
    #[inline(always)]
    fn reduce(lo: v128, hi: v128) -> u32 {
        let x = v128_or(lo, hi);
        let x = v128_or(x, i32x4_shuffle::<2, 3, 0, 1>(x, x));
        let x = v128_or(x, i32x4_shuffle::<1, 0, 3, 2>(x, x));
        u32x4_extract_lane::<0>(x)
    }

    #[inline(always)]
    pub(super) fn kernel(m: &[u16; 9]) -> Option<[u8; 6]> {
        let mut pr = [(u32x4_splat(0), u32x4_splat(0)); 3];
        let mut allowed = [0u32; 3];
        for b in 0..3 {
            // per box s: the factor of minirow r in lane r (lane 3 empty), placed by PERM[h][s]
            let f = |s: usize| {
                let x = m[3 * b + s] as usize;
                u32x4(CT[s][x & 7], CT[s][x >> 3 & 7], CT[s][x >> 6 & 7], 0)
            };
            let (f0, f1, f2) = (f(0), f(1), f(2));
            let lo = v128_and(v128_and(i32x4_shuffle::<0, 0, 1, 1>(f0, f0), i32x4_shuffle::<1, 2, 0, 2>(f1, f1)), i32x4_shuffle::<2, 1, 2, 0>(f2, f2));
            let hi = v128_and(v128_and(i32x4_shuffle::<2, 2, 3, 3>(f0, f0), i32x4_shuffle::<0, 1, 3, 3>(f1, f1)), i32x4_shuffle::<1, 0, 3, 3>(f2, f2));
            pr[b] = (lo, hi);
            allowed[b] = reduce(lo, hi);
            if allowed[b] == 0 {
                return None;
            }
        }
        let a0 = u32x4_splat(allowed[0]);
        let (t1l, t1h) = translate_splat::<true>(allowed[1]);
        let (t2l, t2h) = translate_splat::<false>(allowed[2]);
        let (bl, bh) = (v128_and(a0, v128_and(t1l, t2l)), v128_and(a0, v128_and(t1h, t2h)));
        if !v128_any_true(v128_or(bl, bh)) {
            return None;
        }
        let (x0, x1) = translate::<false>(bl, bh);
        let (y0, y1) = translate::<true>(bl, bh);
        let sup = [reduce(bl, bh), reduce(x0, x1), reduce(y0, y1)];
        let mut out = [0u8; 6];
        for b in 0..3 {
            let s = u32x4_splat(sup[b]);
            let zl = i32x4_bitmask(u32x4_eq(v128_and(pr[b].0, s), u32x4_splat(0)));
            let zh = i32x4_bitmask(u32x4_eq(v128_and(pr[b].1, s), u32x4_splat(0)));
            out[b] = (!(zl as u32 | (zh as u32) << 4) & 63) as u8;
        }
        // stack s: OR of the lanes with bit s of the lane index set (pos) and clear (neg)
        let mut lanes = [0u32; 8];
        // SAFETY: two unaligned 16-byte stores into a 32-byte array
        unsafe {
            v128_store(lanes.as_mut_ptr() as *mut v128, bl);
            v128_store(lanes.as_mut_ptr().add(4) as *mut v128, bh);
        }
        let mut pn = [(0u32, 0u32); 3];
        for (l, w) in lanes.iter().enumerate() {
            for (s, x) in pn.iter_mut().enumerate() {
                if l >> s & 1 != 0 {
                    x.0 |= w;
                } else {
                    x.1 |= w;
                }
            }
        }
        for (s, (pos, neg)) in pn.into_iter().enumerate() {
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

#[inline(always)]
fn kernel(m: &[u16; 9], k: Kernel) -> Option<[u8; 6]> {
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    {
        match k {
            Kernel::Auto | Kernel::Avx512 => simd128::kernel(m),
            Kernel::Scalar => kernel_scalar(m),
            Kernel::Check => {
                let (a, b) = (kernel_scalar(m), simd128::kernel(m));
                assert_eq!(a, b, "template kernels differ on box masks {m:?}");
                CHECKED.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
                a
            }
        }
    }
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
    {
        #[cfg(all(target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vl"))]
        let wide = avx2::kernel512;
        #[cfg(not(all(target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vl")))]
        let wide = avx2::kernel;
        match k {
            Kernel::Auto => avx2::kernel(m),
            Kernel::Avx512 => wide(m),
            Kernel::Scalar => kernel_scalar(m),
            Kernel::Check => {
                let (a, b, c) = (kernel_scalar(m), avx2::kernel(m), wide(m));
                assert_eq!(a, b, "template kernels differ on box masks {m:?}");
                assert_eq!(a, c, "template kernels (AVX-512) differ on box masks {m:?}");
                CHECKED.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
                a
            }
        }
    }
    #[cfg(not(any(all(target_arch = "x86_64", target_feature = "avx2"), all(target_arch = "wasm32", target_feature = "simd128"))))]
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
            Kernel::Auto | Kernel::Avx512 => digit_box_masks_vec(state),
            Kernel::Scalar => digit_box_masks_scalar(state),
            Kernel::Check => {
                let a = digit_box_masks_scalar(state);
                assert_eq!(a, digit_box_masks_vec(state), "digit box masks differ");
                a
            }
        }
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    {
        match k {
            Kernel::Auto | Kernel::Avx512 => digit_box_masks_wasm(state),
            Kernel::Scalar => digit_box_masks_scalar(state),
            Kernel::Check => {
                let a = digit_box_masks_scalar(state);
                assert_eq!(a, digit_box_masks_wasm(state), "digit box masks differ");
                a
            }
        }
    }
    #[cfg(not(any(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"), all(target_arch = "wasm32", target_feature = "simd128"))))]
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
