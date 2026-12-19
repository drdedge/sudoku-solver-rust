//! Cell-major front end (variant `apex_cm`, x86-64 AVX2 + BMI2): one 9-bit candidate mask per
//! cell, naked-single sweeps band by band, hidden singles and locked candidates only when a
//! sweep places nothing. A puzzle it does not finish is converted to the band bitboards
//! ([`Boards`]) and handed to apex's stages 2 and 3 unchanged.
//!
//! Layout: a row is one 256-bit register of 16-bit lanes, three 64-bit groups (one per box)
//! of three cells plus a zero pad lane, and a fourth all-zero group:
//! `[c0 c1 c2 0 | c3 c4 c5 0 | c6 c7 c8 0 | 0 0 0 0]`.
//!
//! Ported from Sudoku Race (github.com/jaykobdetar/sudoku-race, commit aeb16ba): the row layout, `load` / `save` (the 4945 multiply-and-lookup), the
//! sweep and `logic()` (hidden singles, `transversal` locked candidates) come from
//! `src/challenger/packed_cells.hpp` and `src/challenger/gridwave_bridge.cpp` (lines 17-100,
//! 280-298 `fixed_consistent`, 321-364 the sweep loop), rewritten in Rust. Our changes: ASCII
//! input ('1'..'9' clues, any other byte blank) and ASCII output, no routing, no clue-count
//! exit, no `restrict_house`, logic run to a fixpoint (no GRID_LIMIT), the consistency test of
//! the decided cells before the first logic step (so duplicate clues stop early) and before
//! the hand-over, and the converter to `Boards`.
//!
//! Notices. The two upstream files carry no licence header of their own and live in a
//! directory with fastdoku's BSD 2-Clause licence; Sudoku Race's NOTICE asks that files mixing
//! its own and upstream code keep both notices, so both are kept here:
//! - Sudoku Race original contributions: MIT License, Copyright (c) 2026 Jaykob Detar.
//! - fastdoku- and Tdoku-derived parts of Sudoku Race: BSD 2-Clause License,
//!   Copyright (c) 2019, Tom Dillon; Copyright (c) 2026, rocketbombs.
//! Full texts of both: `engine/LICENSE-sudoku-race`. The MIT text:
//!
//! MIT License, Copyright (c) 2026 Jaykob Detar (the ported parts):
//!
//! Permission is hereby granted, free of charge, to any person obtaining a copy of this
//! software and associated documentation files (the "Software"), to deal in the Software
//! without restriction, including without limitation the rights to use, copy, modify, merge,
//! publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons
//! to whom the Software is furnished to do so, subject to the following conditions:
//!
//! The above copyright notice and this permission notice shall be included in all copies or
//! substantial portions of the Software.
//!
//! THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED,
//! INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR
//! PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE
//! FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
//! OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
//! DEALINGS IN THE SOFTWARE.

#![allow(clippy::needless_range_loop)]

use super::front::{self, Boards, Node, Reg};
use super::ApexWith;
use core::arch::x86_64::*;

type V = __m256i;

#[inline(always)]
unsafe fn zero() -> V {
    _mm256_setzero_si256()
}
#[inline(always)]
unsafe fn all() -> V {
    _mm256_setr_epi16(511, 511, 511, 0, 511, 511, 511, 0, 511, 511, 511, 0, 0, 0, 0, 0)
}
#[inline(always)]
unsafe fn and(a: V, b: V) -> V {
    _mm256_and_si256(a, b)
}
#[inline(always)]
unsafe fn or(a: V, b: V) -> V {
    _mm256_or_si256(a, b)
}
#[inline(always)]
unsafe fn xor(a: V, b: V) -> V {
    _mm256_xor_si256(a, b)
}
/// a & !b
#[inline(always)]
unsafe fn andn(a: V, b: V) -> V {
    _mm256_andnot_si256(b, a)
}
#[inline(always)]
unsafe fn eq0(a: V) -> V {
    _mm256_cmpeq_epi16(a, zero())
}
#[inline(always)]
unsafe fn testz(a: V, b: V) -> bool {
    _mm256_testz_si256(a, b) != 0
}
/// Lanes with exactly one candidate (others 0).
#[inline(always)]
unsafe fn single(v: V) -> V {
    let tail = _mm256_sub_epi16(v, _mm256_set1_epi16(1));
    and(v, eq0(and(v, tail)))
}
/// OR of each box group's three lanes, broadcast to the group.
#[inline(always)]
unsafe fn triples(x: V) -> V {
    let low = or(or(x, _mm256_srli_epi64::<16>(x)), _mm256_srli_epi64::<32>(x));
    let expand = _mm256_setr_epi8(0, 1, 0, 1, 0, 1, 0, 1, 8, 9, 8, 9, 8, 9, 8, 9, 0, 1, 0, 1, 0, 1, 0, 1, 8, 9, 8, 9, 8, 9, 8, 9);
    _mm256_shuffle_epi8(low, expand)
}
/// OR of all lanes, broadcast.
#[inline(always)]
unsafe fn whole(x: V) -> V {
    let mut y = _mm_or_si128(_mm256_castsi256_si128(x), _mm256_extracti128_si256::<1>(x));
    y = _mm_or_si128(y, _mm_srli_si128::<8>(y));
    y = _mm_or_si128(y, _mm_srli_si128::<4>(y));
    y = _mm_or_si128(y, _mm_srli_si128::<2>(y));
    _mm256_broadcastw_epi16(y)
}
/// Digits in at least two cells of each box group's three lanes, broadcast to the group.
#[inline(always)]
unsafe fn inner_dup(x: V) -> V {
    let y = _mm256_srli_epi64::<16>(x);
    let z = _mm256_srli_epi64::<32>(x);
    let at = or(and(x, y), and(or(x, y), z));
    let rep = _mm256_setr_epi8(0, 1, 0, 1, 0, 1, 0, 1, 8, 9, 8, 9, 8, 9, 8, 9, 0, 1, 0, 1, 0, 1, 0, 1, 8, 9, 8, 9, 8, 9, 8, 9);
    _mm256_shuffle_epi8(at, rep)
}
/// Horizontal: group i <- group i+1 (mod 3); vertical: lane j <- lane j+1 (mod 3) in a group.
#[inline(always)]
unsafe fn left<const H: bool>(x: V) -> V {
    if H {
        _mm256_permute4x64_epi64::<0xC9>(x)
    } else {
        let s = _mm256_setr_epi8(2, 3, 4, 5, 0, 1, 6, 7, 10, 11, 12, 13, 8, 9, 14, 15, 2, 3, 4, 5, 0, 1, 6, 7, 10, 11, 12, 13, 8, 9, 14, 15);
        _mm256_shuffle_epi8(x, s)
    }
}
/// Horizontal: group i <- group i+2 (mod 3); vertical: lane j <- lane j+2 (mod 3).
#[inline(always)]
unsafe fn right<const H: bool>(x: V) -> V {
    if H {
        _mm256_permute4x64_epi64::<0xD2>(x)
    } else {
        let s = _mm256_setr_epi8(4, 5, 0, 1, 2, 3, 6, 7, 12, 13, 8, 9, 10, 11, 14, 15, 4, 5, 0, 1, 2, 3, 6, 7, 12, 13, 8, 9, 10, 11, 14, 15);
        _mm256_shuffle_epi8(x, s)
    }
}
/// Keep, per digit, the positions of a, b, c that take part in one of the 6 arrangements
/// (one position per operand, all three distinct): locked candidates.
#[inline(always)]
unsafe fn transversal<const H: bool>(a: V, b: V, c: V) -> (V, V, V) {
    let fwd = and(and(a, left::<H>(b)), right::<H>(c));
    let back = and(and(a, right::<H>(b)), left::<H>(c));
    (or(fwd, back), or(right::<H>(fwd), left::<H>(back)), or(left::<H>(fwd), right::<H>(back)))
}

/// Hidden singles (row, box, column) and locked candidates (rows/boxes, columns/boxes).
/// Returns -1 on a contradiction, 1 if a cell changed, 0 otherwise.
#[inline(never)]
unsafe fn logic(cells: &mut [V; 9]) -> i32 {
    let mut bands = [zero(); 3];
    let mut dup = [zero(); 3];
    let mut box_unique = [zero(); 3];
    let mut hr = [zero(); 9];
    let mut mini = [zero(); 9];
    for b in 0..3 {
        let (x, y, z) = (cells[3 * b], cells[3 * b + 1], cells[3 * b + 2]);
        let xy = or(x, y);
        bands[b] = or(xy, z);
        dup[b] = or(and(x, y), and(xy, z));
        box_unique[b] = andn(triples(bands[b]), or(triples(dup[b]), inner_dup(bands[b])));
        for k in 0..3 {
            mini[3 * b + k] = triples(cells[3 * b + k]);
        }
        (hr[3 * b], hr[3 * b + 1], hr[3 * b + 2]) = transversal::<true>(mini[3 * b], mini[3 * b + 1], mini[3 * b + 2]);
    }
    let both = or(or(or(dup[0], dup[1]), dup[2]), or(and(bands[0], bands[1]), and(or(bands[0], bands[1]), bands[2])));
    let col_unique = andn(or(or(bands[0], bands[1]), bands[2]), both);
    (bands[0], bands[1], bands[2]) = transversal::<false>(bands[0], bands[1], bands[2]);
    let ones = _mm256_set1_epi16(-1);
    let (mut changed, mut bad) = (zero(), zero());
    for r in 0..9 {
        let old = cells[r];
        let local = xor(or(or(inner_dup(old), left::<true>(mini[r])), right::<true>(mini[r])), ones);
        let assertion = and(old, or(or(col_unique, box_unique[r / 3]), local));
        let mask = and(and(old, hr[r]), bands[r / 3]);
        let mask = _mm256_blendv_epi8(mask, and(mask, assertion), xor(eq0(assertion), ones));
        bad = or(bad, or(eq0(mask), and(assertion, _mm256_sub_epi16(assertion, _mm256_set1_epi16(1)))));
        changed = or(changed, xor(old, mask));
        cells[r] = mask;
    }
    if !testz(bad, all()) {
        return -1;
    }
    (!testz(changed, changed)) as i32
}

/// No digit twice among the decided cells of a row, column or box.
#[inline(never)]
unsafe fn fixed_consistent(fixed: &[V; 9]) -> bool {
    let (mut columns, mut conflict) = (zero(), zero());
    for b in 0..3 {
        let (a, d, e) = (fixed[3 * b], fixed[3 * b + 1], fixed[3 * b + 2]);
        let band = or(or(a, d), e);
        conflict = or(conflict, or(or(and(a, d), and(or(a, d), e)), and(columns, band)));
        columns = or(columns, band);
        let next = _mm256_srli_epi64::<16>(band);
        let last = _mm256_srli_epi64::<32>(band);
        conflict = or(conflict, or(and(band, next), and(or(band, next), last)));
        for r in 0..3 {
            let x = fixed[3 * b + r];
            let mini = or(or(x, _mm256_srli_epi64::<16>(x)), _mm256_srli_epi64::<32>(x));
            conflict = or(conflict, and(mini, _mm256_permute4x64_epi64::<0xC9>(mini)));
        }
    }
    testz(conflict, all())
}

/// ASCII row r -> candidate masks ('1'..'9': that digit; anything else: all nine). Round-2
/// version, kept for the variant `_oh` (same result as [`load`]).
#[inline(always)]
unsafe fn load_old(p: &[u8; 81], r: usize) -> V {
    let raw = if r == 8 { _mm_srli_si128::<7>(_mm_loadu_si128(p.as_ptr().add(65) as *const __m128i)) } else { _mm_loadu_si128(p.as_ptr().add(9 * r) as *const __m128i) };
    let x = _mm_shuffle_epi8(raw, _mm_setr_epi8(0, 1, 2, -1, 3, 4, 5, -1, 6, 7, 8, -1, -1, -1, -1, -1));
    let t = _mm_sub_epi8(x, _mm_set1_epi8(b'1' as i8));
    let clue = _mm_cmpeq_epi8(_mm_min_epu8(t, _mm_set1_epi8(8)), t);
    // non-clue bytes index with bit 7 set: the lookups give 0 there
    let idx = _mm_or_si128(t, _mm_andnot_si128(clue, _mm_set1_epi8(-128)));
    let lo = _mm_or_si128(_mm_shuffle_epi8(_mm_setr_epi8(1, 2, 4, 8, 16, 32, 64, -128, 0, 0, 0, 0, 0, 0, 0, 0), idx), _mm_andnot_si128(clue, _mm_set1_epi8(-1)));
    let hi = _mm_or_si128(_mm_shuffle_epi8(_mm_setr_epi8(0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0), idx), _mm_andnot_si128(clue, _mm_set1_epi8(1)));
    and(all(), or(_mm256_cvtepu8_epi16(lo), _mm256_slli_epi16::<8>(_mm256_cvtepu8_epi16(hi))))
}

/// ASCII row r -> candidate masks (AVX-512 BW + VL + VBMI): one byte permutation places and
/// zero-extends the nine bytes, clues become `1 << (byte - '1')` by a masked variable shift,
/// every other lane (pads included, where `all()` is 0) takes `all()`.
#[cfg(all(target_feature = "avx512bw", target_feature = "avx512vl", target_feature = "avx512vbmi"))]
#[inline(always)]
unsafe fn load512(p: &[u8; 81], r: usize) -> V {
    let (raw, place) = if r == 8 {
        (_mm_loadu_si128(p.as_ptr().add(65) as *const __m128i), _mm256_setr_epi16(7, 8, 9, 0, 10, 11, 12, 0, 13, 14, 15, 0, 0, 0, 0, 0))
    } else {
        (_mm_loadu_si128(p.as_ptr().add(9 * r) as *const __m128i), _mm256_setr_epi16(0, 1, 2, 0, 3, 4, 5, 0, 6, 7, 8, 0, 0, 0, 0, 0))
    };
    // low byte of each cell lane from `raw`; high bytes and pad lanes 0
    let x = _mm256_maskz_permutexvar_epi8(0x0015_1515, place, _mm256_castsi128_si256(raw));
    let t = _mm256_sub_epi16(x, _mm256_set1_epi16(b'1' as i16));
    let k = _mm256_cmplt_epu16_mask(t, _mm256_set1_epi16(9));
    _mm256_mask_sllv_epi16(all(), k, _mm256_set1_epi16(1), t)
}

/// ASCII row r -> candidate masks ('1'..'9': that digit; anything else: all nine). The byte
/// value is clamped to 0..=9 (9 = no clue) and both bytes of the 16-bit mask are looked up
/// from it; the pad lanes (byte 0 -> 9 -> 511) are cleared by the final `and`.
#[inline(always)]
unsafe fn load2(p: &[u8; 81], r: usize) -> V {
    // row 8 comes from the last 16 bytes (65..80) so the load stays inside the puzzle
    let (raw, place) = if r == 8 {
        (_mm_loadu_si128(p.as_ptr().add(65) as *const __m128i), _mm_setr_epi8(7, 8, 9, -1, 10, 11, 12, -1, 13, 14, 15, -1, -1, -1, -1, -1))
    } else {
        (_mm_loadu_si128(p.as_ptr().add(9 * r) as *const __m128i), _mm_setr_epi8(0, 1, 2, -1, 3, 4, 5, -1, 6, 7, 8, -1, -1, -1, -1, -1))
    };
    let x = _mm_shuffle_epi8(raw, place);
    let t = _mm_min_epu8(_mm_sub_epi8(x, _mm_set1_epi8(b'1' as i8)), _mm_set1_epi8(9));
    let lo = _mm_shuffle_epi8(_mm_setr_epi8(1, 2, 4, 8, 16, 32, 64, -128, 0, -1, 0, 0, 0, 0, 0, 0), t);
    let hi = _mm_shuffle_epi8(_mm_setr_epi8(0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0), t);
    and(all(), _mm256_set_m128i(_mm_unpackhi_epi8(lo, hi), _mm_unpacklo_epi8(lo, hi)))
}

/// Decided cells (one-hot masks) -> ASCII digits. Round-2 version, kept for the variant `_oh`.
#[inline(always)]
unsafe fn save_old(fixed: &[V; 9], out: &mut [u8; 81]) {
    // top nibble of the 16-bit product by 4945 is distinct for the nine one-hot masks; entry
    // 0 must stay 0 (it is also the lookup of every high byte)
    let lut = _mm256_broadcastsi128_si256(_mm_setr_epi8(0, 49, 50, 53, 51, 57, 54, 0, 0, 52, 56, 0, 0, 55, 0, 0));
    let sel = _mm_setr_epi8(0, 1, 2, 4, 5, 6, 8, 9, 10, -1, -1, -1, -1, -1, -1, -1);
    let p = out.as_mut_ptr();
    for r in 0..9 {
        let h = _mm256_srli_epi16::<12>(_mm256_mullo_epi16(fixed[r], _mm256_set1_epi16(4945)));
        let v = _mm256_shuffle_epi8(lut, h);
        let packed = _mm_packus_epi16(_mm256_castsi256_si128(v), _mm256_extracti128_si256::<1>(v));
        let bytes = _mm_shuffle_epi8(packed, sel);
        if r < 8 {
            _mm_storeu_si128(p.add(9 * r) as *mut __m128i, bytes);
        } else {
            _mm_storel_epi64(p.add(72) as *mut __m128i, bytes);
            *p.add(80) = _mm_extract_epi8::<8>(bytes) as u8;
        }
    }
}

/// Three rows of 16-bit lanes holding byte values (<= 255) -> the band's 27 cells as bytes
/// 0..26 in cell order (bit 9 * row + column of a band word); bytes 27..31 are 0. AVX-512
/// VBMI: one two-source byte permutation of the packed rows.
#[cfg(all(target_feature = "avx512bw", target_feature = "avx512vl", target_feature = "avx512vbmi"))]
#[inline(always)]
unsafe fn band_bytes512(x0: V, x1: V, x2: V) -> V {
    // a: x0 lanes 0..7 at bytes 0..7, x1 0..7 at 8..15, x0 8..15 at 16..23, x1 8..15 at 24..31;
    // b (indices 32..63): x2 lanes 0..7 at 32..39, 8..15 at 48..55
    let a = _mm256_packus_epi16(x0, x1);
    let b = _mm256_packus_epi16(x2, x2);
    let idx = _mm256_setr_epi8(0, 1, 2, 4, 5, 6, 16, 17, 18, 8, 9, 10, 12, 13, 14, 24, 25, 26, 32, 33, 34, 36, 37, 38, 48, 49, 50, 0, 0, 0, 0, 0);
    _mm256_maskz_permutex2var_epi8(0x07ff_ffff, a, idx, b)
}

/// Three rows of 16-bit lanes holding byte values (<= 255) -> the band's 27 cells as bytes
/// 0..26 in cell order (bit 9 * row + column of a band word); bytes 27..31 are 0.
#[inline(always)]
unsafe fn band_bytes2(x0: V, x1: V, x2: V) -> V {
    // lane 0 = first row's lanes as bytes, lane 1 = second row's
    let a = _mm256_permute4x64_epi64::<0xD8>(_mm256_packus_epi16(x0, x1));
    let c = _mm256_permute4x64_epi64::<0xD8>(_mm256_packus_epi16(x1, x2));
    let ia = _mm256_setr_epi8(0, 1, 2, 4, 5, 6, 8, 9, 10, -1, -1, -1, -1, -1, -1, -1, 9, 10, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1);
    let ic = _mm256_setr_epi8(-1, -1, -1, -1, -1, -1, -1, -1, -1, 0, 1, 2, 4, 5, 6, 8, -1, -1, 0, 1, 2, 4, 5, 6, 8, 9, 10, -1, -1, -1, -1, -1);
    or(_mm256_shuffle_epi8(a, ia), _mm256_shuffle_epi8(c, ic))
}

/// Whether this build has the AVX-512 kernels of the cell-major parse and hand-over.
pub const HAS_WIDE: bool = cfg!(all(target_feature = "avx512bw", target_feature = "avx512vl", target_feature = "avx512vbmi"));

/// `W`: the AVX-512 kernel where the build has it (variant `_c5`; the AVX2 one is the default).
#[inline(always)]
unsafe fn load<const W: bool>(p: &[u8; 81], r: usize) -> V {
    #[cfg(all(target_feature = "avx512bw", target_feature = "avx512vl", target_feature = "avx512vbmi"))]
    if W {
        return load512(p, r);
    }
    load2(p, r)
}

#[inline(always)]
unsafe fn band_bytes<const W: bool>(x0: V, x1: V, x2: V) -> V {
    #[cfg(all(target_feature = "avx512bw", target_feature = "avx512vl", target_feature = "avx512vbmi"))]
    if W {
        return band_bytes512(x0, x1, x2);
    }
    band_bytes2(x0, x1, x2)
}

/// Decided cells (one-hot masks) -> ASCII digits, a band (27 bytes) at a time.
#[inline(always)]
unsafe fn save<const W: bool>(fixed: &[V; 9], out: &mut [u8; 81]) {
    // top nibble of the 16-bit product by 4945 is distinct for the nine one-hot masks; entry
    // 0 must stay 0 (the bytes past the band are 0)
    let lut = _mm256_broadcastsi128_si256(_mm_setr_epi8(0, 49, 50, 53, 51, 57, 54, 0, 0, 52, 56, 0, 0, 55, 0, 0));
    let h = |r: usize| _mm256_srli_epi16::<12>(_mm256_mullo_epi16(fixed[r], _mm256_set1_epi16(4945)));
    let p = out.as_mut_ptr();
    for b in 0..3 {
        let v = _mm256_shuffle_epi8(lut, band_bytes::<W>(h(3 * b), h(3 * b + 1), h(3 * b + 2)));
        if b < 2 {
            // bytes 27..31 land on the next band's first cells, written after this store
            _mm256_storeu_si256(p.add(27 * b) as *mut __m256i, v);
        } else {
            let lo = _mm256_castsi256_si128(v);
            _mm_storeu_si128(p.add(54) as *mut __m128i, lo);
            _mm_storeu_si128(p.add(65) as *mut __m128i, _mm_alignr_epi8::<11>(_mm256_extracti128_si256::<1>(v), lo));
        }
    }
}

/// Stuck state -> stage 2's band words: `poss[9 * band + digit]` and the undecided cells of
/// each band (`unsolved`), straight from the cell masks (no `Boards`).
#[inline(always)]
pub unsafe fn jcz_words<const W: bool>(cells: &[V; 9], fixed: &[V; 9]) -> ([u32; 27], [u32; 3]) {
    let mut poss = [0u32; 27];
    let mut unsolved = [0u32; 3];
    let low = _mm256_set1_epi16(0xff);
    // high byte: bit 0 = digit 8, bit 7 = undecided
    let high = |r: usize| or(_mm256_srli_epi16::<8>(cells[r]), and(eq0(fixed[r]), _mm256_set1_epi16(0x80)));
    for b in 0..3 {
        let r = 3 * b;
        let lo = band_bytes::<W>(and(cells[r], low), and(cells[r + 1], low), and(cells[r + 2], low));
        let hi = band_bytes::<W>(high(r), high(r + 1), high(r + 2));
        #[cfg(all(target_feature = "avx512bw", target_feature = "avx512vl"))]
        if W {
            for d in 0..8 {
                poss[9 * b + d] = _mm256_test_epi8_mask(lo, _mm256_set1_epi8(1 << d));
            }
            poss[9 * b + 8] = _mm256_test_epi8_mask(hi, _mm256_set1_epi8(1));
        }
        #[cfg(all(target_feature = "avx512bw", target_feature = "avx512vl"))]
        let narrow = !W;
        #[cfg(not(all(target_feature = "avx512bw", target_feature = "avx512vl")))]
        let narrow = true;
        if narrow {
            macro_rules! plane {
                ($($d:literal => $k:literal),*) => {$(
                    poss[9 * b + $d] = _mm256_movemask_epi8(_mm256_slli_epi16::<$k>(lo)) as u32;
                )*};
            }
            plane!(0 => 7, 1 => 6, 2 => 5, 3 => 4, 4 => 3, 5 => 2, 6 => 1, 7 => 0);
            poss[9 * b + 8] = _mm256_movemask_epi8(_mm256_slli_epi16::<7>(hi)) as u32;
        }
        unsolved[b] = _mm256_movemask_epi8(hi) as u32;
    }
    (poss, unsolved)
}

/// 9-bit mask of the cells of a row whose lane has bit 15 set.
#[inline(always)]
unsafe fn row_bits(x: V) -> u32 {
    _pext_u32(_mm256_movemask_epi8(x) as u32, 0x2a2a2a)
}

/// Two rows as bytes: the low (`HI = false`) or high byte of every lane, row a's 16 lanes
/// then row b's.
#[inline(always)]
unsafe fn pack2<const HI: bool>(a: V, b: V) -> V {
    let (a, b) = if HI { (_mm256_srli_epi16::<8>(a), _mm256_srli_epi16::<8>(b)) } else { (and(a, _mm256_set1_epi16(0xff)), and(b, _mm256_set1_epi16(0xff))) };
    _mm256_permute4x64_epi64::<0xD8>(_mm256_packus_epi16(a, b))
}

/// Bit k of every byte of a `pack2` result -> row a's 9 cells (bits 0..8), row b's (9..17).
#[inline(always)]
unsafe fn pair_bits<const K: i32>(p: V) -> u32 {
    _pext_u32(_mm256_movemask_epi8(_mm256_slli_epi16::<K>(p)) as u32, 0x0777_0777)
}

/// Cell masks -> per-digit band bitboards (bit 9 * row_in_band + column). Rows go two at a
/// time through bytes: (0,1), (3,4), (6,7) fill bits 0..17 of their band, (2,5) and (8, -)
/// the bits 18..26.
#[inline(never)]
pub(crate) unsafe fn to_boards(cells: &[V; 9], out: &mut Boards) {
    out.0 = [[0; 4]; 12];
    let c = cells;
    macro_rules! pass {
        ($hi:literal, $($d:literal => $k:literal),*) => {{
            let p = [pack2::<$hi>(c[0], c[1]), pack2::<$hi>(c[3], c[4]), pack2::<$hi>(c[6], c[7]), pack2::<$hi>(c[2], c[5]), pack2::<$hi>(c[8], zero())];
            $(
                let t = pair_bits::<$k>(p[3]);
                out.0[$d][0] = pair_bits::<$k>(p[0]) | (t & 0x1ff) << 18;
                out.0[$d][1] = pair_bits::<$k>(p[1]) | (t >> 9) << 18;
                out.0[$d][2] = pair_bits::<$k>(p[2]) | (pair_bits::<$k>(p[4]) & 0x1ff) << 18;
            )*
        }};
    }
    pass!(false, 0 => 7, 1 => 6, 2 => 5, 3 => 4, 4 => 3, 5 => 2, 6 => 1, 7 => 0);
    pass!(true, 8 => 7);
}

/// Decided cells as band words [band0, band1, band2, 0], and their number.
#[inline(always)]
unsafe fn decided_words(fixed: &[V; 9]) -> ([u32; 4], u32) {
    let mut w = [0u32; 4];
    for r in 0..9 {
        w[r / 3] |= (0x1ff ^ row_bits(eq0(fixed[r]))) << (9 * (r % 3));
    }
    (w, w[0].count_ones() + w[1].count_ones() + w[2].count_ones())
}

#[inline(always)]
pub(crate) unsafe fn clue_count(p: &[u8; 81]) -> u32 {
    let mut n = 0;
    for off in [0usize, 32, 49] {
        let v = _mm256_loadu_si256(p.as_ptr().add(off) as *const __m256i);
        let t = _mm256_sub_epi8(v, _mm256_set1_epi8(b'1' as i8));
        let mut k = _mm256_movemask_epi8(_mm256_cmpeq_epi8(_mm256_min_epu8(t, _mm256_set1_epi8(8)), t)) as u32;
        if off == 49 {
            k >>= 15; // bytes 49..63 were counted already
        }
        n += k.count_ones();
    }
    n
}

pub enum Front {
    Solved,
    Contradiction,
    /// Fixpoint with undecided cells: candidates as band bitboards, decided cells as band
    /// words, their number.
    Stuck(Boards, [u32; 4], u32),
}

/// Outcome of [`front_core`]. On `Stuck` the caller's `cells` (candidate masks) and `fixed`
/// (decided cells, one-hot) hold the state until it knows which hand-over it needs (passed
/// by reference: returning them in the enum cost a 576-byte memcpy call per puzzle).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Core {
    Solved,
    Contradiction,
    Stuck,
}

/// The cell-major front end on its own: (outcome, sweeps, logic steps). `out` receives the
/// solution when the outcome is `Solved`. `UPFRONT`: test the clues for duplicates before
/// the first sweep (variant `cmu`; conflict puzzles -62% instructions, kaggle +5.5%) instead
/// of at the first stall.
#[inline(always)]
pub unsafe fn front<const UPFRONT: bool>(p: &[u8; 81], out: &mut [u8; 81]) -> (Front, u32, u32) {
    front_with::<UPFRONT, true>(p, out)
}

/// [`front`] with `LOGIC = false` stops at the first stall of the naked-single sweeps (after
/// the consistency test of the decided cells) and returns that state as `Stuck`: every
/// decided cell is then removed from its peers, which is what the round front end needs to
/// take the state over with those cells marked as applied (variant `cmh`).
#[inline(always)]
pub unsafe fn front_with<const UPFRONT: bool, const LOGIC: bool>(p: &[u8; 81], out: &mut [u8; 81]) -> (Front, u32, u32) {
    let (mut cells, mut fixed) = ([zero(); 9], [zero(); 9]);
    let (c, sweeps, logical) = front_core::<UPFRONT, LOGIC, false, false>(p, out, &mut cells, &mut fixed);
    let f = match c {
        Core::Solved => Front::Solved,
        Core::Contradiction => Front::Contradiction,
        Core::Stuck => {
            let mut b = Boards([[0; 4]; 12]);
            to_boards(&cells, &mut b);
            let (w, n) = decided_words(&fixed);
            Front::Stuck(b, w, n)
        }
    };
    (f, sweeps, logical)
}

/// The front end proper. `OLD`: the round-2 parse and output code (variant `_oh`). `W`: the
/// AVX-512 kernels of parse and output where the build has them (variant `_c5`).
#[inline(always)]
pub unsafe fn front_core<const UPFRONT: bool, const LOGIC: bool, const OLD: bool, const W: bool>(p: &[u8; 81], out: &mut [u8; 81], cells: &mut [__m256i; 9], fixed: &mut [__m256i; 9]) -> (Core, u32, u32) {
    for r in 0..9 {
        cells[r] = if OLD { load_old(p, r) } else { load::<W>(p, r) };
        fixed[r] = single(cells[r]);
    }
    let mut cols: V;
    let mut boxes = [zero(); 3];
    macro_rules! refresh {
        () => {
            cols = zero();
            for b in 0..3 {
                let members = or(or(fixed[3 * b], fixed[3 * b + 1]), fixed[3 * b + 2]);
                boxes[b] = triples(members);
                cols = or(cols, members);
            }
        };
    }
    refresh!();
    if UPFRONT && !fixed_consistent(fixed) {
        return (Core::Contradiction, 0, 0);
    }
    let (mut sweeps, mut logical) = (0u32, 0u32);
    loop {
        sweeps += 1;
        let (mut empty, mut holes, mut gains) = (zero(), zero(), zero());
        for b in 0..3 {
            let mut band_delta = zero();
            for k in 0..3 {
                let r = 3 * b + k;
                let old = fixed[r];
                let taken = or(or(whole(old), boxes[b]), cols);
                let avail = or(old, andn(cells[r], taken));
                cells[r] = avail;
                empty = or(empty, eq0(avail));
                let now = single(avail);
                let delta = xor(now, old);
                fixed[r] = now;
                holes = or(holes, xor(avail, now));
                gains = or(gains, delta);
                band_delta = or(band_delta, delta);
            }
            cols = or(cols, band_delta);
            boxes[b] = or(boxes[b], triples(band_delta));
        }
        if !testz(empty, all()) {
            return (Core::Contradiction, sweeps, logical);
        }
        if testz(holes, holes) {
            // every cell decided: valid iff every column, box and row holds all nine digits
            // (two rows per band suffice once the boxes are complete)
            let mut common = and(and(cols, boxes[0]), and(boxes[1], boxes[2]));
            for b in 0..3 {
                common = and(common, and(whole(fixed[3 * b]), whole(fixed[3 * b + 1])));
            }
            if _mm256_testc_si256(common, all()) == 0 {
                return (Core::Contradiction, sweeps, logical);
            }
            if OLD {
                save_old(fixed, out);
            } else {
                save::<W>(fixed, out);
            }
            return (Core::Solved, sweeps, logical);
        }
        if !testz(gains, gains) {
            continue;
        }
        // stall: the sweeps never compare decided cells with each other, so test them
        // before the first logic step (duplicate clues end here) and before the hand-over
        // (the final test of a full grid covers the solved case)
        if !UPFRONT && logical == 0 && !fixed_consistent(fixed) {
            return (Core::Contradiction, sweeps, logical);
        }
        if !LOGIC {
            break;
        }
        logical += 1;
        match logic(cells) {
            -1 => return (Core::Contradiction, sweeps, logical),
            0 => break,
            _ => {}
        }
        for r in 0..9 {
            fixed[r] = single(cells[r]);
        }
        refresh!();
    }
    if logical > (if UPFRONT { 0 } else { 1 }) && !fixed_consistent(fixed) {
        return (Core::Contradiction, sweeps, logical);
    }
    (Core::Stuck, sweeps, logical)
}

/// `apex` with the cell-major front end; stages 2 and 3 as in `ApexWith::solve` (same gates).
/// `clues`: the puzzle's clue count (the caller has it from the front-end switch). `OLD`: the
/// round-2 parse, output and hand-over (cells -> `Boards` -> band-word state; variant `_oh`).
#[inline(always)]
pub(crate) unsafe fn solve<R: Reg, const NR: usize, const UPFRONT: bool, const OLD: bool, const W: bool>(a: &mut ApexWith<R, NR>, p: &[u8; 81], clues: u32, limit: u32, solution: &mut [u8; 81]) -> u32 {
    let (mut cells, mut fixed) = ([zero(); 9], [zero(); 9]);
    match front_core::<UPFRONT, true, OLD, W>(p, solution, &mut cells, &mut fixed).0 {
        Core::Solved => 1,
        Core::Contradiction => 0,
        Core::Stuck => {
            if a.cfg.template_clues > 0 {
                // read by stage 3's template gate, whichever path reaches it
                a.back.clues = if OLD { clue_count(p) } else { clues };
            }
            if !OLD && a.cfg.budget > 0 && a.cfg.jcz {
                // default path: band words straight from the cell masks
                let (poss, unsolved) = jcz_words::<W>(&cells, &fixed);
                let open = unsolved[0].count_ones() + unsolved[1].count_ones() + unsolved[2].count_ones();
                let gate2 = open <= a.cfg.max_open_for(limit) && (a.cfg.min_new == 0 || 81 - open - clues >= a.cfg.min_new);
                if gate2 || open <= a.cfg.jcz_open {
                    if let Some(c) = a.run_jcz_words(&poss, unsolved, limit, solution) {
                        return c;
                    }
                }
                // stage 3 (rare on this path: a stuck puzzle with 30+ clues outside the gate,
                // or out of budget in stage 2)
                return stage3_words(a, &poss, limit, solution);
            }
            stuck_legacy::<R, NR, OLD>(a, p, &cells, &fixed, limit, solution)
        }
    }
}

/// Stage 3 from the band words of the direct hand-over. Out of line (rare).
#[inline(never)]
#[cold]
unsafe fn stage3_words<R: Reg, const NR: usize>(a: &mut ApexWith<R, NR>, poss: &[u32; 27], limit: u32, solution: &mut [u8; 81]) -> u32 {
    let mut b = Boards([[0; 4]; 12]);
    for band in 0..3 {
        for d in 0..9 {
            b.0[d][band] = poss[9 * band + d];
        }
    }
    a.back.solve_boards(&b.0, limit, solution)
}

/// The hand-over of round 2 (cells -> `Boards`; variant `_oh`) and the paths the default
/// configuration does not take (no stage 2, the round-based stage 2). Out of line.
#[inline(never)]
#[cold]
unsafe fn stuck_legacy<R: Reg, const NR: usize, const OLD: bool>(a: &mut ApexWith<R, NR>, p: &[u8; 81], cells: &[V; 9], fixed: &[V; 9], limit: u32, solution: &mut [u8; 81]) -> u32 {
    let mut state = Boards([[0; 4]; 12]);
    to_boards(cells, &mut state);
    let (words, decided) = decided_words(fixed);
    if a.cfg.budget > 0 {
        let open = 81 - decided;
        let gate2 = open <= a.cfg.max_open_for(limit) && (a.cfg.min_new == 0 || decided - clue_count(p) >= a.cfg.min_new);
        if (gate2 && a.cfg.jcz) || (!gate2 && open <= a.cfg.jcz_open) {
            if let Some(c) = a.run_jcz(&state, limit, solution) {
                return c;
            }
            return a.back.solve_boards(&state.0, limit, solution);
        }
        if gate2 {
            let solved = front::x_from_words(words);
            let mut node = Node::<R, NR> { m: [R::zero(); NR], n: [R::zero(); NR], any: front::xo::zero(), solved };
            node.load(&state);
            (a.limit, a.count, a.guesses, a.tried, a.aborted) = (limit, 0, 0, 0, false);
            a.search(&mut node);
            if !a.aborted {
                a.stats.branch_nodes += a.guesses as u64;
                a.stats.candidates_tried += a.tried as u64;
                if a.count > 0 {
                    front::format(&a.first, front::allx(), b'0', solution);
                }
                return a.count;
            }
        }
    }
    a.back.solve_boards(&state.0, limit, solution)
}
