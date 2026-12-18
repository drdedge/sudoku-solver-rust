//! Round-based, data-parallel front end ("all deductions of this round at once").
//!
//! Representation: per digit, three 27-bit band words (bit = 9*row_in_band + column), held
//! in the three low 32-bit lanes of one 128-bit "digit lane" [band0, band1, band2, 0].
//! A register holds `Reg::N` digit lanes (1 for 128-bit backends, 4 for AVX-512), so the
//! whole 9x9x9 candidate cube is 9 x 128-bit or 3 x 512-bit registers.
//!
//! The band-word idea (27-bit words per digit and band, locked candidates from the 9-bit
//! mini-row occupancy) is the JCZSolve family's (zhouyundong_2012, described in the
//! hydrosudoku / fastdoku READMEs and sources, both BSD-2-Clause, read for this work:
//! third_party/competitors/hydrosudoku/src/subband.rs, .../fastdoku/src/jcz.rs).
//! Nothing here is copied from them: there are no tables and no worklist; every rule is
//! evaluated for all 27 (digit, band) words at once with shifts and boolean logic.
//!
//! One round =
//!   apply   : place the cells decided in the previous round (clues in round 1): remove
//!             the other digits from those cells and the digit from their row/box/column;
//!   closure : per (digit, band) keep only mini-rows that take part in one of the 6
//!             row->box arrangements still possible (locked candidates, both directions,
//!             plus row/box hidden singles);
//!   columns : pointing (a box's candidates lie in one column -> clear that column in the
//!             other two bands) and claiming (a column's candidates lie in one band ->
//!             clear the rest of that box);
//!   singles : row-hidden singles (which, after closure, includes box- and, after
//!             claiming, column-hidden singles) and naked singles (carry-save count
//!             across the 9 digits).
//! Rounds repeat until all 81 cells are decided (then the grid is verified), a
//! contradiction shows, or nothing changes (then the caller hands the reduced puzzle to
//! the search engine).

#![allow(clippy::needless_range_loop)]

#[cfg(target_arch = "wasm32")]
use core::arch::wasm32::*;
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::*;

/// One digit lane: [band0, band1, band2, 0].
#[cfg(target_arch = "x86_64")]
pub type X = __m128i;
#[cfg(target_arch = "wasm32")]
pub type X = v128;

#[cfg(target_arch = "x86_64")]
pub(crate) mod xo {
    use super::*;
    #[inline(always)]
    pub fn zero() -> X {
        unsafe { _mm_setzero_si128() }
    }
    #[inline(always)]
    pub fn or(a: X, b: X) -> X {
        unsafe { _mm_or_si128(a, b) }
    }
    #[inline(always)]
    pub fn and(a: X, b: X) -> X {
        unsafe { _mm_and_si128(a, b) }
    }
    #[inline(always)]
    pub fn xor(a: X, b: X) -> X {
        unsafe { _mm_xor_si128(a, b) }
    }
    /// a & !b
    #[inline(always)]
    pub fn andn(a: X, b: X) -> X {
        unsafe { _mm_andnot_si128(b, a) }
    }
    #[inline(always)]
    pub fn is_zero(x: X) -> bool {
        unsafe { _mm_movemask_epi8(_mm_cmpeq_epi8(x, _mm_setzero_si128())) == 0xffff }
    }
    #[inline(always)]
    pub fn from_words(w: [u32; 4]) -> X {
        unsafe { _mm_loadu_si128(w.as_ptr() as *const __m128i) }
    }
    #[inline(always)]
    pub fn to_words(x: X) -> [u32; 4] {
        let mut w = [0u32; 4];
        unsafe { _mm_storeu_si128(w.as_mut_ptr() as *mut __m128i, x) };
        w
    }
}
#[cfg(target_arch = "wasm32")]
pub(crate) mod xo {
    use super::*;
    #[inline(always)]
    pub fn zero() -> X {
        u32x4_splat(0)
    }
    #[inline(always)]
    pub fn or(a: X, b: X) -> X {
        v128_or(a, b)
    }
    #[inline(always)]
    pub fn and(a: X, b: X) -> X {
        v128_and(a, b)
    }
    #[inline(always)]
    pub fn xor(a: X, b: X) -> X {
        v128_xor(a, b)
    }
    #[inline(always)]
    pub fn andn(a: X, b: X) -> X {
        v128_andnot(a, b)
    }
    #[inline(always)]
    pub fn is_zero(x: X) -> bool {
        !v128_any_true(x)
    }
    #[inline(always)]
    pub fn from_words(w: [u32; 4]) -> X {
        u32x4(w[0], w[1], w[2], w[3])
    }
    #[inline(always)]
    pub fn to_words(x: X) -> [u32; 4] {
        [u32x4_extract_lane::<0>(x), u32x4_extract_lane::<1>(x), u32x4_extract_lane::<2>(x), u32x4_extract_lane::<3>(x)]
    }
}
pub use xo::{from_words as x_from_words, to_words as x_to_words};

pub const ALL: u32 = 0o777_777_777;
const M111: u32 = 0o111_111_111; // bit 3i: mini-row i (i = 3*row + box)
const R1: u32 = 0o001_001_001; // bit 9r
const B111: u32 = 0o111; // bits 0,3,6
const LOW9: u32 = 0x1ff;

const fn perms() -> ([u32; 6], [u32; 6]) {
    let p = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
    let (mut o, mut x) = ([0u32; 6], [0u32; 6]);
    let mut k = 0;
    while k < 6 {
        let mut r = 0;
        while r < 3 {
            o[k] |= 1 << (9 * r + 3 * p[k][r]);
            r += 1;
        }
        x[k] = o[k] * 7;
        k += 1;
    }
    (o, x)
}
const PERMO: [u32; 6] = perms().0;
const PERMX: [u32; 6] = perms().1;

/// A register of `N` digit lanes. All operations are lane-wise on 32-bit words unless
/// noted. Pad words (4th word of each digit lane, digit lanes beyond the 9th) stay zero.
pub trait Reg: Copy {
    const N: usize;
    unsafe fn load(p: *const u32) -> Self;
    unsafe fn store(self, p: *mut u32);
    fn splat(x: u32) -> Self;
    fn bcast(x: X) -> Self;
    fn zero() -> Self;
    fn and(self, o: Self) -> Self;
    fn or(self, o: Self) -> Self;
    fn xor(self, o: Self) -> Self;
    /// self & !o
    fn andn(self, o: Self) -> Self;
    fn sub(self, o: Self) -> Self;
    fn or3(a: Self, b: Self, c: Self) -> Self;
    /// bits set in exactly one of a, b, c
    fn one3(a: Self, b: Self, c: Self) -> Self;
    /// m & (!any | n)
    fn keep_or(m: Self, any: Self, n: Self) -> Self;
    /// (m & !fill) | n
    fn clear_or(m: Self, fill: Self, n: Self) -> Self;
    fn shr(self, k: u32) -> Self;
    fn shl(self, k: u32) -> Self;
    /// word i <- word (i+1)%3 within each digit lane (the other two bands)
    fn rot1(self) -> Self;
    fn rot2(self) -> Self;
    /// acc | (if noto & p == 0 { x } else { 0 }) per word
    fn sel_sup(acc: Self, noto: Self, p: u32, x: u32) -> Self;
    /// bit per 32-bit word that is zero
    fn zero_words(self) -> u32;
    fn is_zero(self) -> bool;
    /// OR of the digit lanes
    fn fold_or(self) -> X;
    /// (at least one, at least two) across the digit lanes, given the same per register
    fn fold_one_two(one: Self, two: Self) -> (X, X);

    // ---- layout hooks; the defaults describe the plain layout (digit d in lane d % N of
    // register d / N, word 3 of every lane a pad word). `Y2P` overrides them.
    /// Digit 8 lives in the pad words of registers 0 and 1 (see `Y2P`).
    const PACKED: bool = false;
    /// (register, word) of (digit, band)
    #[inline(always)]
    fn pos(d: usize, band: usize) -> (usize, usize) {
        (d / Self::N, 4 * (d % Self::N) + band)
    }
    /// `bcast` for register r: every word gets the band word of x it describes
    #[inline(always)]
    fn bcast_r(x: X, _r: usize) -> Self {
        Self::bcast(x)
    }
    /// per register of a pair (registers 0 and 1): the union of the other two bands of each
    /// word's digit (`rot1 | rot2`, corrected for digit 8 when packed)
    #[inline(always)]
    fn rr_pair(x0: Self, x1: Self) -> (Self, Self) {
        (x0.rot1().or(x0.rot2()), x1.rot1().or(x1.rot2()))
    }
    /// digit 8's band words [band0, band1, band2, 0] (packed layout only)
    #[inline(always)]
    fn digit8(_x0: Self, _x1: Self) -> X {
        xo::zero()
    }
    /// Packed layouts: how many leading registers hold digit 8 in their pad words (2 for
    /// `Y2P`, 3 for `W1P`; 0 when not packed). The rounds have one code path per value.
    const PK: usize = 0;
    /// `rr_pair` for a group of three registers (`PK == 3`)
    #[inline(always)]
    fn rr_triple(x: [Self; 3]) -> [Self; 3] {
        x.map(|y| y.rot1().or(y.rot2()))
    }
    /// `digit8` for a group of three registers (`PK == 3`)
    #[inline(always)]
    fn digit8_triple(_x: [Self; 3]) -> X {
        xo::zero()
    }
}

// ------------------------------------------------------------------ 128-bit backend
#[cfg(target_arch = "x86_64")]
#[derive(Clone, Copy)]
pub struct X1(pub __m128i);

#[cfg(target_arch = "x86_64")]
impl Reg for X1 {
    const N: usize = 1;
    #[inline(always)]
    unsafe fn load(p: *const u32) -> Self {
        X1(_mm_loadu_si128(p as *const __m128i))
    }
    #[inline(always)]
    unsafe fn store(self, p: *mut u32) {
        _mm_storeu_si128(p as *mut __m128i, self.0)
    }
    #[inline(always)]
    fn splat(x: u32) -> Self {
        unsafe { X1(_mm_set1_epi32(x as i32)) }
    }
    #[inline(always)]
    fn bcast(x: X) -> Self {
        X1(x)
    }
    #[inline(always)]
    fn zero() -> Self {
        unsafe { X1(_mm_setzero_si128()) }
    }
    #[inline(always)]
    fn and(self, o: Self) -> Self {
        unsafe { X1(_mm_and_si128(self.0, o.0)) }
    }
    #[inline(always)]
    fn or(self, o: Self) -> Self {
        unsafe { X1(_mm_or_si128(self.0, o.0)) }
    }
    #[inline(always)]
    fn xor(self, o: Self) -> Self {
        unsafe { X1(_mm_xor_si128(self.0, o.0)) }
    }
    #[inline(always)]
    fn andn(self, o: Self) -> Self {
        unsafe { X1(_mm_andnot_si128(o.0, self.0)) }
    }
    #[inline(always)]
    fn sub(self, o: Self) -> Self {
        unsafe { X1(_mm_sub_epi32(self.0, o.0)) }
    }
    #[inline(always)]
    fn or3(a: Self, b: Self, c: Self) -> Self {
        a.or(b).or(c)
    }
    #[inline(always)]
    fn one3(a: Self, b: Self, c: Self) -> Self {
        // (a^b^c) & !(a&b): where a and b are both set the xor is c, and c is then excluded
        a.xor(b).xor(c).andn(a.and(b))
    }
    #[inline(always)]
    fn keep_or(m: Self, any: Self, n: Self) -> Self {
        m.andn(any.andn(n))
    }
    #[inline(always)]
    fn clear_or(m: Self, fill: Self, n: Self) -> Self {
        m.andn(fill).or(n)
    }
    #[inline(always)]
    fn shr(self, k: u32) -> Self {
        unsafe { X1(_mm_srl_epi32(self.0, _mm_cvtsi32_si128(k as i32))) }
    }
    #[inline(always)]
    fn shl(self, k: u32) -> Self {
        unsafe { X1(_mm_sll_epi32(self.0, _mm_cvtsi32_si128(k as i32))) }
    }
    #[inline(always)]
    fn rot1(self) -> Self {
        unsafe { X1(_mm_shuffle_epi32::<0xC9>(self.0)) }
    }
    #[inline(always)]
    fn rot2(self) -> Self {
        unsafe { X1(_mm_shuffle_epi32::<0xD2>(self.0)) }
    }
    #[inline(always)]
    fn sel_sup(acc: Self, noto: Self, p: u32, x: u32) -> Self {
        unsafe {
            let hit = _mm_cmpeq_epi32(_mm_and_si128(noto.0, _mm_set1_epi32(p as i32)), _mm_setzero_si128());
            X1(_mm_or_si128(acc.0, _mm_and_si128(hit, _mm_set1_epi32(x as i32))))
        }
    }
    #[inline(always)]
    fn zero_words(self) -> u32 {
        unsafe { _mm_movemask_ps(_mm_castsi128_ps(_mm_cmpeq_epi32(self.0, _mm_setzero_si128()))) as u32 }
    }
    #[inline(always)]
    fn is_zero(self) -> bool {
        unsafe { _mm_movemask_epi8(_mm_cmpeq_epi8(self.0, _mm_setzero_si128())) == 0xffff }
    }
    #[inline(always)]
    fn fold_or(self) -> X {
        self.0
    }
    #[inline(always)]
    fn fold_one_two(one: Self, two: Self) -> (X, X) {
        (one.0, two.0)
    }
}

// ------------------------------------------------------------------ AVX-512 backend
#[cfg(all(target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vl"))]
#[derive(Clone, Copy)]
pub struct Z4(pub __m512i);

#[cfg(all(target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vl"))]
impl Reg for Z4 {
    const N: usize = 4;
    #[inline(always)]
    unsafe fn load(p: *const u32) -> Self {
        Z4(_mm512_loadu_si512(p as *const __m512i))
    }
    #[inline(always)]
    unsafe fn store(self, p: *mut u32) {
        _mm512_storeu_si512(p as *mut __m512i, self.0)
    }
    #[inline(always)]
    fn splat(x: u32) -> Self {
        unsafe { Z4(_mm512_set1_epi32(x as i32)) }
    }
    #[inline(always)]
    fn bcast(x: X) -> Self {
        unsafe { Z4(_mm512_broadcast_i32x4(x)) }
    }
    #[inline(always)]
    fn zero() -> Self {
        unsafe { Z4(_mm512_setzero_si512()) }
    }
    #[inline(always)]
    fn and(self, o: Self) -> Self {
        unsafe { Z4(_mm512_and_si512(self.0, o.0)) }
    }
    #[inline(always)]
    fn or(self, o: Self) -> Self {
        unsafe { Z4(_mm512_or_si512(self.0, o.0)) }
    }
    #[inline(always)]
    fn xor(self, o: Self) -> Self {
        unsafe { Z4(_mm512_xor_si512(self.0, o.0)) }
    }
    #[inline(always)]
    fn andn(self, o: Self) -> Self {
        unsafe { Z4(_mm512_andnot_si512(o.0, self.0)) }
    }
    #[inline(always)]
    fn sub(self, o: Self) -> Self {
        unsafe { Z4(_mm512_sub_epi32(self.0, o.0)) }
    }
    #[inline(always)]
    fn or3(a: Self, b: Self, c: Self) -> Self {
        unsafe { Z4(_mm512_ternarylogic_epi32::<0xFE>(a.0, b.0, c.0)) }
    }
    #[inline(always)]
    fn one3(a: Self, b: Self, c: Self) -> Self {
        unsafe { Z4(_mm512_ternarylogic_epi32::<0x16>(a.0, b.0, c.0)) }
    }
    #[inline(always)]
    fn keep_or(m: Self, any: Self, n: Self) -> Self {
        unsafe { Z4(_mm512_ternarylogic_epi32::<0xB0>(m.0, any.0, n.0)) }
    }
    #[inline(always)]
    fn clear_or(m: Self, fill: Self, n: Self) -> Self {
        unsafe { Z4(_mm512_ternarylogic_epi32::<0xBA>(m.0, fill.0, n.0)) }
    }
    #[inline(always)]
    fn shr(self, k: u32) -> Self {
        unsafe { Z4(_mm512_srl_epi32(self.0, _mm_cvtsi32_si128(k as i32))) }
    }
    #[inline(always)]
    fn shl(self, k: u32) -> Self {
        unsafe { Z4(_mm512_sll_epi32(self.0, _mm_cvtsi32_si128(k as i32))) }
    }
    #[inline(always)]
    fn rot1(self) -> Self {
        unsafe { Z4(_mm512_shuffle_epi32::<0xC9>(self.0)) }
    }
    #[inline(always)]
    fn rot2(self) -> Self {
        unsafe { Z4(_mm512_shuffle_epi32::<0xD2>(self.0)) }
    }
    #[inline(always)]
    fn sel_sup(acc: Self, noto: Self, p: u32, x: u32) -> Self {
        unsafe {
            let k = _mm512_testn_epi32_mask(noto.0, _mm512_set1_epi32(p as i32));
            Z4(_mm512_mask_or_epi32(acc.0, k, acc.0, _mm512_set1_epi32(x as i32)))
        }
    }
    #[inline(always)]
    fn zero_words(self) -> u32 {
        unsafe { _mm512_testn_epi32_mask(self.0, self.0) as u32 }
    }
    #[inline(always)]
    fn is_zero(self) -> bool {
        unsafe { _mm512_test_epi32_mask(self.0, self.0) == 0 }
    }
    #[inline(always)]
    fn fold_or(self) -> X {
        unsafe {
            let y = _mm256_or_si256(_mm512_castsi512_si256(self.0), _mm512_extracti64x4_epi64::<1>(self.0));
            _mm_or_si128(_mm256_castsi256_si128(y), _mm256_extracti128_si256::<1>(y))
        }
    }
    #[inline(always)]
    fn fold_one_two(one: Self, two: Self) -> (X, X) {
        unsafe {
            let (oa, ob) = (_mm512_castsi512_si256(one.0), _mm512_extracti64x4_epi64::<1>(one.0));
            let (ta, tb) = (_mm512_castsi512_si256(two.0), _mm512_extracti64x4_epi64::<1>(two.0));
            // two' = ta | tb | (oa & ob)
            let t = _mm256_ternarylogic_epi32::<0xF8>(_mm256_or_si256(ta, tb), oa, ob);
            let o = _mm256_or_si256(oa, ob);
            let (oa, ob) = (_mm256_castsi256_si128(o), _mm256_extracti128_si256::<1>(o));
            let (ta, tb) = (_mm256_castsi256_si128(t), _mm256_extracti128_si256::<1>(t));
            (_mm_or_si128(oa, ob), _mm_ternarylogic_epi32::<0xF8>(_mm_or_si128(ta, tb), oa, ob))
        }
    }
}

// ------------------------------------------------------------------ 256-bit backend
/// Two digit lanes per YMM register (5 registers). Uses ternary logic when AVX-512VL is
/// available, plain AVX2 otherwise.
#[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
#[derive(Clone, Copy)]
pub struct Y2(pub __m256i);

#[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
impl Reg for Y2 {
    const N: usize = 2;
    #[inline(always)]
    unsafe fn load(p: *const u32) -> Self {
        Y2(_mm256_loadu_si256(p as *const __m256i))
    }
    #[inline(always)]
    unsafe fn store(self, p: *mut u32) {
        _mm256_storeu_si256(p as *mut __m256i, self.0)
    }
    #[inline(always)]
    fn splat(x: u32) -> Self {
        unsafe { Y2(_mm256_set1_epi32(x as i32)) }
    }
    #[inline(always)]
    fn bcast(x: X) -> Self {
        unsafe { Y2(_mm256_broadcastsi128_si256(x)) }
    }
    #[inline(always)]
    fn zero() -> Self {
        unsafe { Y2(_mm256_setzero_si256()) }
    }
    #[inline(always)]
    fn and(self, o: Self) -> Self {
        unsafe { Y2(_mm256_and_si256(self.0, o.0)) }
    }
    #[inline(always)]
    fn or(self, o: Self) -> Self {
        unsafe { Y2(_mm256_or_si256(self.0, o.0)) }
    }
    #[inline(always)]
    fn xor(self, o: Self) -> Self {
        unsafe { Y2(_mm256_xor_si256(self.0, o.0)) }
    }
    #[inline(always)]
    fn andn(self, o: Self) -> Self {
        unsafe { Y2(_mm256_andnot_si256(o.0, self.0)) }
    }
    #[inline(always)]
    fn sub(self, o: Self) -> Self {
        unsafe { Y2(_mm256_sub_epi32(self.0, o.0)) }
    }
    #[inline(always)]
    fn or3(a: Self, b: Self, c: Self) -> Self {
        a.or(b).or(c)
    }
    #[inline(always)]
    fn one3(a: Self, b: Self, c: Self) -> Self {
        // (a^b^c) & !(a&b), 4 operations (see X1)
        a.xor(b).xor(c).andn(a.and(b))
    }
    #[inline(always)]
    fn keep_or(m: Self, any: Self, n: Self) -> Self {
        m.andn(any.andn(n))
    }
    #[inline(always)]
    fn clear_or(m: Self, fill: Self, n: Self) -> Self {
        m.andn(fill).or(n)
    }
    #[inline(always)]
    fn shr(self, k: u32) -> Self {
        unsafe { Y2(_mm256_srl_epi32(self.0, _mm_cvtsi32_si128(k as i32))) }
    }
    #[inline(always)]
    fn shl(self, k: u32) -> Self {
        unsafe { Y2(_mm256_sll_epi32(self.0, _mm_cvtsi32_si128(k as i32))) }
    }
    #[inline(always)]
    fn rot1(self) -> Self {
        unsafe { Y2(_mm256_shuffle_epi32::<0xC9>(self.0)) }
    }
    #[inline(always)]
    fn rot2(self) -> Self {
        unsafe { Y2(_mm256_shuffle_epi32::<0xD2>(self.0)) }
    }
    #[inline(always)]
    fn sel_sup(acc: Self, noto: Self, p: u32, x: u32) -> Self {
        unsafe {
            let hit = _mm256_cmpeq_epi32(_mm256_and_si256(noto.0, _mm256_set1_epi32(p as i32)), _mm256_setzero_si256());
            Y2(_mm256_or_si256(acc.0, _mm256_and_si256(hit, _mm256_set1_epi32(x as i32))))
        }
    }
    #[inline(always)]
    fn zero_words(self) -> u32 {
        unsafe { _mm256_movemask_ps(_mm256_castsi256_ps(_mm256_cmpeq_epi32(self.0, _mm256_setzero_si256()))) as u32 }
    }
    #[inline(always)]
    fn is_zero(self) -> bool {
        unsafe { _mm256_testz_si256(self.0, self.0) != 0 }
    }
    #[inline(always)]
    fn fold_or(self) -> X {
        unsafe { _mm_or_si128(_mm256_castsi256_si128(self.0), _mm256_extracti128_si256::<1>(self.0)) }
    }
    #[inline(always)]
    fn fold_one_two(one: Self, two: Self) -> (X, X) {
        unsafe {
            let (oa, ob) = (_mm256_castsi256_si128(one.0), _mm256_extracti128_si256::<1>(one.0));
            let (ta, tb) = (_mm256_castsi256_si128(two.0), _mm256_extracti128_si256::<1>(two.0));
            (_mm_or_si128(oa, ob), _mm_or_si128(_mm_or_si128(ta, tb), _mm_and_si128(oa, ob)))
        }
    }
}

// ------------------------------------------------------------------ packed 256-bit backend
/// AVX2 without AVX-512: the plain `Y2` layout uses 5 registers of which 27 of 40 words
/// are real (word 3 of every digit lane is a pad word, register 4 holds only digit 8). `Y2P`
/// moves digit 8 into the pad words of registers 0 and 1 and needs 4 registers (27 of 32
/// words real): word 3 of (register 0, lane 0) = digit 8 band 0, (register 0, lane 1) =
/// band 1, (register 1, lane 0) = band 2; (register 1, lane 1) word 3 and registers 2 and 3
/// keep zero pad words. Every operation of a round is word-wise except "the other two bands
/// of the same digit" (`rr_pair`), the broadcast of per-band words (`bcast_r`) and the folds
/// across digits (`digit8`), which correct for the moved digit. One register-round fewer
/// costs about 20 extra operations: AVX2 builds have no ternary logic, so a register-round
/// is about 140 instructions there (DECISIONS.md, avx2 track). It is the default in AVX-512
/// builds too, where it measured 5-17% faster than `Y2` on the front-end-bound datasets.
#[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
#[derive(Clone, Copy)]
pub struct Y2P(pub __m256i);

#[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
impl Reg for Y2P {
    const N: usize = 2;
    const PACKED: bool = true;
    const PK: usize = 2;
    #[inline(always)]
    unsafe fn load(p: *const u32) -> Self {
        Y2P(Y2::load(p).0)
    }
    #[inline(always)]
    unsafe fn store(self, p: *mut u32) {
        Y2(self.0).store(p)
    }
    #[inline(always)]
    fn splat(x: u32) -> Self {
        Y2P(Y2::splat(x).0)
    }
    #[inline(always)]
    fn bcast(x: X) -> Self {
        Y2P(Y2::bcast(x).0)
    }
    #[inline(always)]
    fn zero() -> Self {
        Y2P(Y2::zero().0)
    }
    #[inline(always)]
    fn and(self, o: Self) -> Self {
        Y2P(Y2(self.0).and(Y2(o.0)).0)
    }
    #[inline(always)]
    fn or(self, o: Self) -> Self {
        Y2P(Y2(self.0).or(Y2(o.0)).0)
    }
    #[inline(always)]
    fn xor(self, o: Self) -> Self {
        Y2P(Y2(self.0).xor(Y2(o.0)).0)
    }
    #[inline(always)]
    fn andn(self, o: Self) -> Self {
        Y2P(Y2(self.0).andn(Y2(o.0)).0)
    }
    #[inline(always)]
    fn sub(self, o: Self) -> Self {
        Y2P(Y2(self.0).sub(Y2(o.0)).0)
    }
    #[inline(always)]
    fn or3(a: Self, b: Self, c: Self) -> Self {
        Y2P(Y2::or3(Y2(a.0), Y2(b.0), Y2(c.0)).0)
    }
    #[inline(always)]
    fn one3(a: Self, b: Self, c: Self) -> Self {
        Y2P(Y2::one3(Y2(a.0), Y2(b.0), Y2(c.0)).0)
    }
    #[inline(always)]
    fn keep_or(m: Self, any: Self, n: Self) -> Self {
        Y2P(Y2::keep_or(Y2(m.0), Y2(any.0), Y2(n.0)).0)
    }
    #[inline(always)]
    fn clear_or(m: Self, fill: Self, n: Self) -> Self {
        Y2P(Y2::clear_or(Y2(m.0), Y2(fill.0), Y2(n.0)).0)
    }
    #[inline(always)]
    fn shr(self, k: u32) -> Self {
        Y2P(Y2(self.0).shr(k).0)
    }
    #[inline(always)]
    fn shl(self, k: u32) -> Self {
        Y2P(Y2(self.0).shl(k).0)
    }
    #[inline(always)]
    fn rot1(self) -> Self {
        Y2P(Y2(self.0).rot1().0)
    }
    #[inline(always)]
    fn rot2(self) -> Self {
        Y2P(Y2(self.0).rot2().0)
    }
    #[inline(always)]
    fn sel_sup(acc: Self, noto: Self, p: u32, x: u32) -> Self {
        Y2P(Y2::sel_sup(Y2(acc.0), Y2(noto.0), p, x).0)
    }
    #[inline(always)]
    fn zero_words(self) -> u32 {
        Y2(self.0).zero_words()
    }
    #[inline(always)]
    fn is_zero(self) -> bool {
        Y2(self.0).is_zero()
    }
    #[inline(always)]
    fn fold_or(self) -> X {
        Y2(self.0).fold_or()
    }
    #[inline(always)]
    fn fold_one_two(one: Self, two: Self) -> (X, X) {
        Y2::fold_one_two(Y2(one.0), Y2(two.0))
    }
    #[inline(always)]
    fn pos(d: usize, band: usize) -> (usize, usize) {
        if d < 8 {
            (d / 2, 4 * (d % 2) + band)
        } else {
            (band / 2, 4 * (band % 2) + 3)
        }
    }
    #[inline(always)]
    fn bcast_r(x: X, r: usize) -> Self {
        unsafe {
            match r {
                0 => Y2P(_mm256_permutevar8x32_epi32(_mm256_castsi128_si256(x), _mm256_setr_epi32(0, 1, 2, 0, 0, 1, 2, 1))),
                // word 7 reads word 3 of x, which is zero: register 1's last word is a pad
                1 => Y2P(_mm256_permutevar8x32_epi32(_mm256_castsi128_si256(x), _mm256_setr_epi32(0, 1, 2, 2, 0, 1, 2, 3))),
                _ => Self::bcast(x),
            }
        }
    }
    #[inline(always)]
    fn rr_pair(x0: Self, x1: Self) -> (Self, Self) {
        unsafe {
            let (y0, y1) = (Y2(x0.0), Y2(x1.0));
            let p0 = y0.rot1().or(y0.rot2()).0; // word 3 / 7 wrong (they hold digit 8)
            let p1 = y1.rot1().or(y1.rot2()).0; // word 3 wrong, word 7 pad (stays zero)
            // digit 8: band0 = x0[3], band1 = x0[7], band2 = x1[3]
            let a = _mm256_permutevar8x32_epi32(x0.0, _mm256_setr_epi32(7, 7, 7, 7, 3, 3, 3, 3)); // [b1 x4 | b0 x4]
            let b = _mm256_permutevar8x32_epi32(x1.0, _mm256_setr_epi32(3, 3, 3, 3, 3, 3, 3, 3)); // b2
            let c = _mm256_permutevar8x32_epi32(x0.0, _mm256_setr_epi32(3, 3, 3, 3, 3, 3, 3, 3)); // b0
            let f0 = _mm256_or_si256(a, b); // word 3: b1|b2, word 7: b0|b2
            let f1 = _mm256_or_si256(a, c); // word 3: b1|b0
            (Y2P(_mm256_blend_epi32::<0x88>(p0, f0)), Y2P(_mm256_blend_epi32::<0x08>(p1, f1)))
        }
    }
    #[inline(always)]
    fn digit8(x0: Self, x1: Self) -> X {
        unsafe {
            let a = _mm256_permutevar8x32_epi32(x0.0, _mm256_setr_epi32(3, 7, 3, 7, 3, 7, 3, 7));
            let b = _mm256_permutevar8x32_epi32(x1.0, _mm256_setr_epi32(3, 7, 3, 7, 3, 7, 3, 7));
            // [x0[3], x0[7], x1[3], x1[7] = 0]
            _mm256_castsi256_si128(_mm256_blend_epi32::<0x0c>(a, b))
        }
    }
}

// ------------------------------------------------------------------ wasm simd128 backend
#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy)]
pub struct W1(pub v128);

#[cfg(target_arch = "wasm32")]
impl Reg for W1 {
    const N: usize = 1;
    #[inline(always)]
    unsafe fn load(p: *const u32) -> Self {
        W1(v128_load(p as *const v128))
    }
    #[inline(always)]
    unsafe fn store(self, p: *mut u32) {
        v128_store(p as *mut v128, self.0)
    }
    #[inline(always)]
    fn splat(x: u32) -> Self {
        W1(u32x4_splat(x))
    }
    #[inline(always)]
    fn bcast(x: X) -> Self {
        W1(x)
    }
    #[inline(always)]
    fn zero() -> Self {
        W1(u32x4_splat(0))
    }
    #[inline(always)]
    fn and(self, o: Self) -> Self {
        W1(v128_and(self.0, o.0))
    }
    #[inline(always)]
    fn or(self, o: Self) -> Self {
        W1(v128_or(self.0, o.0))
    }
    #[inline(always)]
    fn xor(self, o: Self) -> Self {
        W1(v128_xor(self.0, o.0))
    }
    #[inline(always)]
    fn andn(self, o: Self) -> Self {
        W1(v128_andnot(self.0, o.0))
    }
    #[inline(always)]
    fn sub(self, o: Self) -> Self {
        W1(i32x4_sub(self.0, o.0))
    }
    #[inline(always)]
    fn or3(a: Self, b: Self, c: Self) -> Self {
        a.or(b).or(c)
    }
    #[inline(always)]
    fn one3(a: Self, b: Self, c: Self) -> Self {
        // (a^b^c) & !(a&b), 4 operations (see X1)
        a.xor(b).xor(c).andn(a.and(b))
    }
    #[inline(always)]
    fn keep_or(m: Self, any: Self, n: Self) -> Self {
        m.andn(any.andn(n))
    }
    #[inline(always)]
    fn clear_or(m: Self, fill: Self, n: Self) -> Self {
        m.andn(fill).or(n)
    }
    #[inline(always)]
    fn shr(self, k: u32) -> Self {
        W1(u32x4_shr(self.0, k))
    }
    #[inline(always)]
    fn shl(self, k: u32) -> Self {
        W1(u32x4_shl(self.0, k))
    }
    #[inline(always)]
    fn rot1(self) -> Self {
        W1(i32x4_shuffle::<1, 2, 0, 3>(self.0, self.0))
    }
    #[inline(always)]
    fn rot2(self) -> Self {
        W1(i32x4_shuffle::<2, 0, 1, 3>(self.0, self.0))
    }
    #[inline(always)]
    fn sel_sup(acc: Self, noto: Self, p: u32, x: u32) -> Self {
        let hit = i32x4_eq(v128_and(noto.0, u32x4_splat(p)), u32x4_splat(0));
        W1(v128_or(acc.0, v128_and(hit, u32x4_splat(x))))
    }
    #[inline(always)]
    fn zero_words(self) -> u32 {
        i32x4_bitmask(i32x4_eq(self.0, u32x4_splat(0))) as u32
    }
    #[inline(always)]
    fn is_zero(self) -> bool {
        !v128_any_true(self.0)
    }
    #[inline(always)]
    fn fold_or(self) -> X {
        self.0
    }
    #[inline(always)]
    fn fold_one_two(one: Self, two: Self) -> (X, X) {
        (one.0, two.0)
    }
}

// ------------------------------------------------------------------ packed wasm backend
/// simd128, packed: `W1` keeps every digit in its own register with word 3 a pad word, so
/// 9 registers hold 27 real words of 36. `W1P` moves digit 8 into the pad words of
/// registers 0, 1 and 2 (word 3 of register b = digit 8, band b) and needs 8 registers.
/// The memory image (`Boards`) is the one of `Y2P`, so `store`, `load` and the root tables
/// are shared. Corrections: "the other two bands" of registers 0..3 (`rr_triple`), the
/// broadcast of per-band words into their word 3 (`bcast_r`) and the folds across digits
/// (`digit8_triple`).
#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy)]
pub struct W1P(pub v128);

#[cfg(target_arch = "wasm32")]
impl Reg for W1P {
    const N: usize = 1;
    const PACKED: bool = true;
    const PK: usize = 3;
    #[inline(always)]
    unsafe fn load(p: *const u32) -> Self {
        W1P(W1::load(p).0)
    }
    #[inline(always)]
    unsafe fn store(self, p: *mut u32) {
        W1(self.0).store(p)
    }
    #[inline(always)]
    fn splat(x: u32) -> Self {
        W1P(u32x4_splat(x))
    }
    #[inline(always)]
    fn bcast(x: X) -> Self {
        W1P(x)
    }
    #[inline(always)]
    fn zero() -> Self {
        W1P(u32x4_splat(0))
    }
    #[inline(always)]
    fn and(self, o: Self) -> Self {
        W1P(v128_and(self.0, o.0))
    }
    #[inline(always)]
    fn or(self, o: Self) -> Self {
        W1P(v128_or(self.0, o.0))
    }
    #[inline(always)]
    fn xor(self, o: Self) -> Self {
        W1P(v128_xor(self.0, o.0))
    }
    #[inline(always)]
    fn andn(self, o: Self) -> Self {
        W1P(v128_andnot(self.0, o.0))
    }
    #[inline(always)]
    fn sub(self, o: Self) -> Self {
        W1P(i32x4_sub(self.0, o.0))
    }
    #[inline(always)]
    fn or3(a: Self, b: Self, c: Self) -> Self {
        a.or(b).or(c)
    }
    #[inline(always)]
    fn one3(a: Self, b: Self, c: Self) -> Self {
        W1P(W1::one3(W1(a.0), W1(b.0), W1(c.0)).0)
    }
    #[inline(always)]
    fn keep_or(m: Self, any: Self, n: Self) -> Self {
        W1P(W1::keep_or(W1(m.0), W1(any.0), W1(n.0)).0)
    }
    #[inline(always)]
    fn clear_or(m: Self, fill: Self, n: Self) -> Self {
        W1P(W1::clear_or(W1(m.0), W1(fill.0), W1(n.0)).0)
    }
    #[inline(always)]
    fn shr(self, k: u32) -> Self {
        W1P(u32x4_shr(self.0, k))
    }
    #[inline(always)]
    fn shl(self, k: u32) -> Self {
        W1P(u32x4_shl(self.0, k))
    }
    #[inline(always)]
    fn rot1(self) -> Self {
        W1P(W1(self.0).rot1().0)
    }
    #[inline(always)]
    fn rot2(self) -> Self {
        W1P(W1(self.0).rot2().0)
    }
    #[inline(always)]
    fn sel_sup(acc: Self, noto: Self, p: u32, x: u32) -> Self {
        W1P(W1::sel_sup(W1(acc.0), W1(noto.0), p, x).0)
    }
    #[inline(always)]
    fn zero_words(self) -> u32 {
        W1(self.0).zero_words()
    }
    #[inline(always)]
    fn is_zero(self) -> bool {
        !v128_any_true(self.0)
    }
    #[inline(always)]
    fn fold_or(self) -> X {
        self.0
    }
    #[inline(always)]
    fn fold_one_two(one: Self, two: Self) -> (X, X) {
        (one.0, two.0)
    }
    #[inline(always)]
    fn pos(d: usize, band: usize) -> (usize, usize) {
        if d < 8 {
            (d, band)
        } else {
            (band, 3)
        }
    }
    #[inline(always)]
    fn bcast_r(x: X, r: usize) -> Self {
        match r {
            0 => W1P(i32x4_shuffle::<0, 1, 2, 0>(x, x)),
            1 => W1P(i32x4_shuffle::<0, 1, 2, 1>(x, x)),
            2 => W1P(i32x4_shuffle::<0, 1, 2, 2>(x, x)),
            _ => Self::bcast(x),
        }
    }
    #[inline(always)]
    fn rr_triple(x: [Self; 3]) -> [Self; 3] {
        // words 0..2 as usual (rot1/rot2 leave word 3 in place: it ends up wrong); word 3 of
        // register b: digit 8's other two bands
        let p = x.map(|y| y.rot1().or(y.rot2()).0);
        let d8 = Self::digit8_triple(x);
        let q = v128_or(i32x4_shuffle::<1, 2, 0, 3>(d8, d8), i32x4_shuffle::<2, 0, 1, 3>(d8, d8));
        [W1P(i32x4_shuffle::<0, 1, 2, 4>(p[0], q)), W1P(i32x4_shuffle::<0, 1, 2, 5>(p[1], q)), W1P(i32x4_shuffle::<0, 1, 2, 6>(p[2], q))]
    }
    #[inline(always)]
    fn digit8_triple(x: [Self; 3]) -> X {
        // [x0[3], x1[3], x2[3], 0]
        let a = i32x4_shuffle::<3, 7, 3, 7>(x[0].0, x[1].0);
        v128_and(i32x4_shuffle::<0, 1, 7, 3>(a, x[2].0), u32x4(!0, !0, !0, 0))
    }
}

// ------------------------------------------------------------------ the round
#[inline(always)]
pub(crate) fn apply<R: Reg>(m: R, n: R, any: R) -> R {
    let m = R::keep_or(m, any, n);
    let on = R::or3(n, n.shr(1), n.shr(2)).and(R::splat(M111));
    let rowocc = R::or3(on, on.shr(3), on.shr(6)).and(R::splat(R1));
    let rowfill = rowocc.shl(9).sub(rowocc);
    let boxocc = R::or3(on, on.shr(9), on.shr(18)).and(R::splat(B111));
    let boxfill = boxocc.shl(3).sub(boxocc);
    let colocc = R::or3(n, n.shr(9), n.shr(18)).and(R::splat(LOW9));
    let cb = R::or3(colocc, colocc.rot1(), colocc.rot2()).or(boxfill);
    let fill = R::or3(cb, cb.shl(9), cb.shl(18)).or(rowfill);
    R::clear_or(m, fill, n)
}

/// Returns (reduced candidates, row-hidden-single cells).
#[inline(always)]
pub(crate) fn band_logic<R: Reg>(m: R) -> (R, R) {
    let m111 = R::splat(M111);
    let b111 = R::splat(B111);
    // closure over the 6 arrangements
    let o = R::or3(m, m.shr(1), m.shr(2)).and(m111);
    let noto = o.xor(m111);
    let mut allowed = R::zero();
    for k in 0..6 {
        allowed = R::sel_sup(allowed, noto, PERMO[k], PERMX[k]);
    }
    let m = m.and(allowed);
    // columns: pointing and claiming
    let cols = R::or3(m, m.shr(9), m.shr(18)).and(R::splat(LOW9));
    let (a, b, c) = (cols.and(b111), cols.shr(1).and(b111), cols.shr(2).and(b111));
    let one = R::one3(a, b, c);
    let lock = cols.and(one.shl(3).sub(one));
    let e = cols.andn(cols.rot1().or(cols.rot2()));
    let n = R::or3(e, e.shr(1), e.shr(2)).and(b111);
    let clr = n.shl(3).sub(n).andn(e);
    let cc = R::or3(clr, lock.rot1(), lock.rot2());
    let m = m.andn(R::or3(cc, cc.shl(9), cc.shl(18)));
    // row-hidden singles
    let (s1, s2) = (m.shr(1), m.shr(2));
    let o = R::or3(m, s1, s2).and(m111);
    let f = R::one3(o, o.shr(3), o.shr(6)).and(R::splat(R1));
    let sm = R::one3(m, s1, s2).and(m111);
    let hs = m.and(f.shl(9).sub(f)).and(sm.shl(3).sub(sm));
    (m, hs)
}

/// Every digit present in every row, box and column? (Only meaningful when every cell
/// has exactly one candidate; then it is equivalent to "valid solution".)
#[inline(always)]
pub(crate) fn complete<R: Reg>(m: R) -> R {
    // returns a register that is zero iff complete (for real lanes; pad words are forced ok)
    let o = R::or3(m, m.shr(1), m.shr(2)).and(R::splat(M111));
    let rowocc = R::or3(o, o.shr(3), o.shr(6)).and(R::splat(R1));
    let boxocc = R::or3(o, o.shr(9), o.shr(18)).and(R::splat(B111));
    let cols = R::or3(m, m.shr(9), m.shr(18)).and(R::splat(LOW9));
    let colall = R::or3(cols, cols.rot1(), cols.rot2());
    R::or3(rowocc.xor(R::splat(R1)), boxocc.xor(R::splat(B111)), colall.xor(R::splat(LOW9)))
}

// Packed layout (`Y2P`): the same three functions, split where they need the other bands
// of a digit, which for registers 0 and 1 is a computation over the pair (`Reg::rr_pair`).
// Each composition below is equal, operation for operation, to the function it splits.

/// `apply`, part 1: (m kept, column occupancy, boxfill | rowfill pieces)
#[inline(always)]
fn apply_a<R: Reg>(m: R, n: R, any: R) -> (R, R, R, R) {
    let m = R::keep_or(m, any, n);
    let on = R::or3(n, n.shr(1), n.shr(2)).and(R::splat(M111));
    let rowocc = R::or3(on, on.shr(3), on.shr(6)).and(R::splat(R1));
    let rowfill = rowocc.shl(9).sub(rowocc);
    let boxocc = R::or3(on, on.shr(9), on.shr(18)).and(R::splat(B111));
    let boxfill = boxocc.shl(3).sub(boxocc);
    let colocc = R::or3(n, n.shr(9), n.shr(18)).and(R::splat(LOW9));
    (m, colocc, boxfill, rowfill)
}
/// `apply`, part 2, given `rr` = the column occupancy of the digit's other two bands
#[inline(always)]
fn apply_b<R: Reg>(m: R, n: R, colocc: R, rr: R, boxfill: R, rowfill: R) -> R {
    let cb = colocc.or(rr).or(boxfill);
    let fill = R::or3(cb, cb.shl(9), cb.shl(18)).or(rowfill);
    R::clear_or(m, fill, n)
}
/// `band_logic`, part 1: (m after the closure, column sets, claiming locks)
#[inline(always)]
fn band_a<R: Reg>(m: R) -> (R, R, R) {
    let m111 = R::splat(M111);
    let b111 = R::splat(B111);
    let o = R::or3(m, m.shr(1), m.shr(2)).and(m111);
    let noto = o.xor(m111);
    let mut allowed = R::zero();
    for k in 0..6 {
        allowed = R::sel_sup(allowed, noto, PERMO[k], PERMX[k]);
    }
    let m = m.and(allowed);
    let cols = R::or3(m, m.shr(9), m.shr(18)).and(R::splat(LOW9));
    let (a, b, c) = (cols.and(b111), cols.shr(1).and(b111), cols.shr(2).and(b111));
    let one = R::one3(a, b, c);
    let lock = cols.and(one.shl(3).sub(one));
    (m, cols, lock)
}
/// `band_logic`, part 2, given the other bands' column sets and locks
#[inline(always)]
fn band_b<R: Reg>(m: R, cols: R, rr_cols: R, rr_lock: R) -> (R, R) {
    let m111 = R::splat(M111);
    let b111 = R::splat(B111);
    let e = cols.andn(rr_cols);
    let n = R::or3(e, e.shr(1), e.shr(2)).and(b111);
    let clr = n.shl(3).sub(n).andn(e);
    let cc = clr.or(rr_lock);
    let m = m.andn(R::or3(cc, cc.shl(9), cc.shl(18)));
    let (s1, s2) = (m.shr(1), m.shr(2));
    let o = R::or3(m, s1, s2).and(m111);
    let f = R::one3(o, o.shr(3), o.shr(6)).and(R::splat(R1));
    let sm = R::one3(m, s1, s2).and(m111);
    let hs = m.and(f.shl(9).sub(f)).and(sm.shl(3).sub(sm));
    (m, hs)
}
/// `complete` for registers 0 and 1 of the packed layout
#[inline(always)]
fn complete_pair<R: Reg>(m0: R, m1: R) -> (R, R) {
    let part = |m: R| {
        let o = R::or3(m, m.shr(1), m.shr(2)).and(R::splat(M111));
        let rowocc = R::or3(o, o.shr(3), o.shr(6)).and(R::splat(R1));
        let boxocc = R::or3(o, o.shr(9), o.shr(18)).and(R::splat(B111));
        let cols = R::or3(m, m.shr(9), m.shr(18)).and(R::splat(LOW9));
        (rowocc, boxocc, cols)
    };
    let ((r0, b0, c0), (r1, b1, c1)) = (part(m0), part(m1));
    let (q0, q1) = R::rr_pair(c0, c1);
    let fin = |rowocc: R, boxocc: R, cols: R, rr: R| R::or3(rowocc.xor(R::splat(R1)), boxocc.xor(R::splat(B111)), cols.or(rr).xor(R::splat(LOW9)));
    (fin(r0, b0, c0, q0), fin(r1, b1, c1, q1))
}
/// `complete` for registers 0..3 of the `W1P` layout
#[inline(always)]
fn complete_triple<R: Reg>(m: [R; 3]) -> [R; 3] {
    let part = |m: R| {
        let o = R::or3(m, m.shr(1), m.shr(2)).and(R::splat(M111));
        let rowocc = R::or3(o, o.shr(3), o.shr(6)).and(R::splat(R1));
        let boxocc = R::or3(o, o.shr(9), o.shr(18)).and(R::splat(B111));
        let cols = R::or3(m, m.shr(9), m.shr(18)).and(R::splat(LOW9));
        (rowocc, boxocc, cols)
    };
    let p = m.map(part);
    let q = R::rr_triple([p[0].2, p[1].2, p[2].2]);
    let fin = |(rowocc, boxocc, cols): (R, R, R), rr: R| R::or3(rowocc.xor(R::splat(R1)), boxocc.xor(R::splat(B111)), cols.or(rr).xor(R::splat(LOW9)));
    [fin(p[0], q[0]), fin(p[1], q[1]), fin(p[2], q[2])]
}
/// Bad real words of a full assignment candidate (see `complete`), any layout.
#[inline(always)]
fn complete_badw<R: Reg, const NR: usize>(m: &[R; NR], real: &[u32; NR]) -> u32 {
    let mut badw = 0u32;
    if R::PK == 3 {
        for (r, q) in complete_triple([m[0], m[1], m[2]]).into_iter().enumerate() {
            badw |= !q.zero_words() & real[r];
        }
        for r in 3..NR {
            badw |= !complete(m[r]).zero_words() & real[r];
        }
    } else if R::PACKED {
        let (q0, q1) = complete_pair(m[0], m[1]);
        badw |= !q0.zero_words() & real[0];
        badw |= !q1.zero_words() & real[1];
        for r in 2..NR {
            badw |= !complete(m[r]).zero_words() & real[r];
        }
    } else {
        for r in 0..NR {
            badw |= !complete(m[r]).zero_words() & real[r];
        }
    }
    badw
}
/// Digit counts (>= 1, >= 2) per cell, corrected for the packed layout's digit 8.
#[inline(always)]
fn counts<R: Reg, const NR: usize>(one: R, two: R, m: &[R; NR]) -> (X, X) {
    let (c1, c2) = R::fold_one_two(one, two);
    if R::PACKED {
        // words 0..2 counted digits 0..7; word 3 mixed digit 8's bands: drop it, add digit 8
        let keep = xo::from_words([!0, !0, !0, 0]);
        let d8 = if R::PK == 3 { R::digit8_triple([m[0], m[1], m[2]]) } else { R::digit8(m[0], m[1]) };
        let c2 = xo::and(xo::or(c2, xo::and(c1, d8)), keep);
        let c1 = xo::or(xo::and(c1, keep), d8);
        (c1, c2)
    } else {
        (c1, c2)
    }
}

/// Skip registers that this round cannot change (see `run`).
pub const SKIP_STABLE: bool = false; // measured: -2.5% instructions but +62 mispredictions per 17-clue puzzle (Y2), a net loss

/// Skip the last (apply-only) round when the queued placements complete a valid grid.
pub const FINISH_EARLY: bool = true;

/// At the root, test for a cell emptied by the clues before the band logic (`run_root`).
pub const EMPTY_CELL_FIRST: bool = true;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    /// Exactly one solution; the state holds it.
    Solved,
    /// No solution.
    Contradiction,
    /// Fixpoint without a full grid: `ones` marks the cells that are decided.
    Stuck,
}

#[repr(C, align(64))]
pub struct Boards(pub [[u32; 4]; 12]);

static ALL_REAL: Boards = {
    let mut b = [[0u32; 4]; 12];
    let mut d = 0;
    while d < 9 {
        b[d] = [ALL, ALL, ALL, 0];
        d += 1;
    }
    Boards(b)
};

#[inline(always)]
fn x_is_zero(x: X) -> bool {
    xo::is_zero(x)
}

/// Propagation state: candidates `m`, the cells decided but not yet applied `n` (per
/// digit) with their union `any`, and all cells ever queued for placement `solved`.
#[derive(Clone, Copy)]
pub struct Node<R: Reg, const NR: usize> {
    pub m: [R; NR],
    pub n: [R; NR],
    pub any: X,
    pub solved: X,
}

#[inline(always)]
pub fn allx() -> X {
    xo::from_words([ALL, ALL, ALL, 0])
}

impl<R: Reg, const NR: usize> Node<R, NR> {
    #[inline(always)]
    pub unsafe fn store(&self, out: &mut Boards) {
        for r in 0..NR {
            self.m[r].store(out.0.as_mut_ptr().add(r * R::N) as *mut u32);
        }
        if R::PACKED {
            // digit 8 from the pad words of digits 0..2 to its own row
            let b = &mut out.0;
            b[8] = [b[0][3], b[1][3], b[2][3], 0];
            b[0][3] = 0;
            b[1][3] = 0;
            b[2][3] = 0;
        }
    }
    #[inline(always)]
    pub unsafe fn load(&mut self, b: &Boards) {
        if R::PACKED {
            let mut t = Boards(b.0);
            t.0[0][3] = b.0[8][0];
            t.0[1][3] = b.0[8][1];
            t.0[2][3] = b.0[8][2];
            for r in 0..NR {
                self.m[r] = R::load(t.0.as_ptr().add(r * R::N) as *const u32);
            }
        } else {
            for r in 0..NR {
                self.m[r] = R::load(b.0.as_ptr().add(r * R::N) as *const u32);
            }
        }
    }

    /// One register that is zero except for `bit` of `band` in digit lane `d`.
    #[inline(always)]
    unsafe fn single(r: usize, d: usize, band: usize, bit: u32) -> R {
        let mut b = [0u32; 16];
        let (rr, w) = R::pos(d, band);
        // every register layout puts (digit < 9, band < 4) in one of its 16 words
        index_hint!(w < 16);
        if rr == r {
            b[w] = bit;
        }
        R::load(b.as_ptr())
    }
    /// Queue "cell (band, bit) is digit d" for the next `run`.
    #[inline(always)]
    pub unsafe fn place(&mut self, d: usize, band: usize, bit: u32) {
        for r in 0..NR {
            self.n[r] = Self::single(r, d, band, bit);
        }
        let mut w = [0u32; 4];
        w[band] = bit;
        self.any = xo::from_words(w);
        self.solved = xo::or(self.solved, self.any);
    }
    /// Remove candidate d from cell (band, bit).
    #[inline(always)]
    pub unsafe fn remove(&mut self, d: usize, band: usize, bit: u32) {
        let r = R::pos(d, band).0;
        // every register layout puts (digit < 9, band < 4) in one of its NR registers
        index_hint!(r < NR);
        self.m[r] = self.m[r].andn(Self::single(r, d, band, bit));
    }

    /// Run rounds to a fixpoint. Returns (outcome, decided cells, rounds).
    #[inline(always)]
    pub unsafe fn run(&mut self) -> (Outcome, X, u32) {
        self.rounds::<false>()
    }

    /// `run` for a root state (clues queued): the first round's placements are applied to
    /// all registers before any band logic, and a cell left without candidates ends the
    /// puzzle there. On gen_puzzles (97.5% without solution) 78% of the puzzles are refuted
    /// by this test alone, so they skip the band logic of round 1. Same rounds, same result.
    #[inline(always)]
    pub unsafe fn run_root(&mut self) -> (Outcome, X, u32) {
        if EMPTY_CELL_FIRST {
            let mut one = R::zero();
            let mut first = 0;
            if R::PK == 3 {
                let a = [0, 1, 2].map(|r| apply_a(self.m[r], self.n[r], R::bcast_r(self.any, r)));
                let q = R::rr_triple([a[0].1, a[1].1, a[2].1]);
                for r in 0..3 {
                    let (k, c, bf, rf) = a[r];
                    self.m[r] = apply_b(k, self.n[r], c, q[r], bf, rf);
                    one = one.or(self.m[r]);
                }
                first = 3;
            } else if R::PACKED {
                let (k0, c0, bf0, rf0) = apply_a(self.m[0], self.n[0], R::bcast_r(self.any, 0));
                let (k1, c1, bf1, rf1) = apply_a(self.m[1], self.n[1], R::bcast_r(self.any, 1));
                let (q0, q1) = R::rr_pair(c0, c1);
                self.m[0] = apply_b(k0, self.n[0], c0, q0, bf0, rf0);
                self.m[1] = apply_b(k1, self.n[1], c1, q1, bf1, rf1);
                one = self.m[0].or(self.m[1]);
                first = 2;
            }
            let anyr = R::bcast(self.any);
            for r in first..NR {
                self.m[r] = apply(self.m[r], self.n[r], anyr);
                one = one.or(self.m[r]);
            }
            let mut c1 = one.fold_or();
            if R::PK == 3 {
                c1 = xo::or(xo::and(c1, xo::from_words([!0, !0, !0, 0])), R::digit8_triple([self.m[0], self.m[1], self.m[2]]));
            } else if R::PACKED {
                c1 = xo::or(xo::and(c1, xo::from_words([!0, !0, !0, 0])), R::digit8(self.m[0], self.m[1]));
            }
            if !x_is_zero(xo::xor(c1, allx())) {
                return (Outcome::Contradiction, xo::zero(), 1);
            }
            self.rounds::<true>()
        } else {
            self.rounds::<false>()
        }
    }

    /// The round loop; `APPLIED`: the first round's placements are already applied to `m`
    /// (`n`, `any` still describe them, for the hidden-single bookkeeping).
    #[inline(always)]
    unsafe fn rounds<const APPLIED: bool>(&mut self) -> (Outcome, X, u32) {
        let allx = allx();
        // words that must be non-zero: 3 per real digit lane
        let mut real = [0u32; NR];
        for d in 0..9 {
            for band in 0..3 {
                let (r, w) = R::pos(d, band);
                real[r] |= 1 << w;
            }
        }
        let mut m = self.m;
        let mut n = self.n;
        let mut any = self.any;
        let mut solved = self.solved;
        let mut rounds = 0u32;
        // per register: hidden singles of the last evaluation, and whether the band logic
        // left the register unchanged then (so that it can be skipped while untouched)
        let mut hs = [R::zero(); NR];
        let mut stable = [false; NR];
        let (outcome, ones) = loop {
            rounds += 1;
            let anyr = R::bcast(any);
            let mut changed = R::zero();
            let mut zw = 0u32;
            let (mut one, mut two) = (R::zero(), R::zero());
            if R::PK == 3 {
                // registers 0..3 as a group (digit 8 spans them), the others as usual
                let skip = APPLIED && rounds == 1;
                let a = if skip {
                    [m[0], m[1], m[2]]
                } else {
                    let k = [0, 1, 2].map(|r| apply_a(m[r], n[r], R::bcast_r(any, r)));
                    let q = R::rr_triple([k[0].1, k[1].1, k[2].1]);
                    [0, 1, 2].map(|r| apply_b(k[r].0, n[r], k[r].1, q[r], k[r].2, k[r].3))
                };
                let b = a.map(band_a);
                let qc = R::rr_triple([b[0].1, b[1].1, b[2].1]);
                let ql = R::rr_triple([b[0].2, b[1].2, b[2].2]);
                for r in 0..3 {
                    let (br, h) = band_b(b[r].0, b[r].1, qc[r], ql[r]);
                    changed = changed.or(a[r].xor(br));
                    zw |= br.zero_words() & real[r];
                    m[r] = br;
                    hs[r] = h;
                    two = two.or(one.and(m[r]));
                    one = one.or(m[r]);
                }
            } else if R::PACKED {
                // registers 0 and 1 as a pair (digit 8 spans them), the others as usual
                let skip = APPLIED && rounds == 1;
                let (a0, a1) = if skip {
                    (m[0], m[1])
                } else {
                    let (k0, c0, bf0, rf0) = apply_a(m[0], n[0], R::bcast_r(any, 0));
                    let (k1, c1, bf1, rf1) = apply_a(m[1], n[1], R::bcast_r(any, 1));
                    let (q0, q1) = R::rr_pair(c0, c1);
                    (apply_b(k0, n[0], c0, q0, bf0, rf0), apply_b(k1, n[1], c1, q1, bf1, rf1))
                };
                let (b0, cols0, lock0) = band_a(a0);
                let (b1, cols1, lock1) = band_a(a1);
                let (qc0, qc1) = R::rr_pair(cols0, cols1);
                let (ql0, ql1) = R::rr_pair(lock0, lock1);
                let (b0, h0) = band_b(b0, cols0, qc0, ql0);
                let (b1, h1) = band_b(b1, cols1, qc1, ql1);
                for (r, a, b, h) in [(0, a0, b0, h0), (1, a1, b1, h1)] {
                    let ch = a.xor(b);
                    changed = changed.or(ch);
                    zw |= b.zero_words() & real[r];
                    m[r] = b;
                    hs[r] = h;
                    two = two.or(one.and(m[r]));
                    one = one.or(m[r]);
                }
            }
            for r in (if R::PK == 3 { 3 } else if R::PACKED { 2 } else { 0 })..NR {
                // A register whose candidates are not hit by this round's placements and
                // whose band logic was at a fixpoint has nothing to do.
                if !(SKIP_STABLE && stable[r] && n[r].is_zero() && m[r].and(anyr).is_zero()) {
                    let a = if APPLIED && rounds == 1 { m[r] } else { apply(m[r], n[r], anyr) };
                    let (b, h) = band_logic(a);
                    let ch = a.xor(b);
                    stable[r] = ch.is_zero();
                    changed = changed.or(ch);
                    zw |= b.zero_words() & real[r];
                    m[r] = b;
                    hs[r] = h;
                }
                two = two.or(one.and(m[r]));
                one = one.or(m[r]);
            }
            let (c1, c2) = counts(one, two, &m);
            if zw != 0 || !x_is_zero(xo::xor(c1, allx)) {
                break (Outcome::Contradiction, xo::zero());
            }
            let ones = xo::andn(c1, c2);
            if x_is_zero(c2) {
                // every cell has exactly one candidate: verify
                let badw = complete_badw(&m, &real);
                break (if badw == 0 { Outcome::Solved } else { Outcome::Contradiction }, ones);
            }
            let mut acc = R::zero();
            let mut fin = [R::zero(); NR];
            for r in 0..NR {
                fin[r] = m[r].and(R::bcast_r(ones, r)).or(hs[r]);
                n[r] = fin[r].andn(R::bcast_r(solved, r));
                acc = acc.or(n[r]);
            }
            any = acc.fold_or();
            if R::PK == 3 {
                any = xo::or(xo::and(any, xo::from_words([!0, !0, !0, 0])), R::digit8_triple([n[0], n[1], n[2]]));
            } else if R::PACKED {
                any = xo::or(xo::and(any, xo::from_words([!0, !0, !0, 0])), R::digit8(n[0], n[1]));
            }
            solved = xo::or(solved, any);
            if FINISH_EARLY && x_is_zero(xo::xor(solved, allx)) {
                // Every cell is decided or queued: `fin` is a full assignment candidate. If
                // it has exactly one digit per cell and every digit in every row, box and
                // column it is the (forced, hence unique) solution and the round that would
                // merely apply it can be skipped. Otherwise carry on as usual.
                let (mut one, mut two) = (R::zero(), R::zero());
                for r in 0..NR {
                    two = two.or(one.and(fin[r]));
                    one = one.or(fin[r]);
                }
                let badw = complete_badw(&fin, &real);
                let (c1, c2) = counts(one, two, &fin);
                if badw == 0 && x_is_zero(c2) && x_is_zero(xo::xor(c1, allx)) {
                    m = fin;
                    break (Outcome::Solved, allx);
                }
            }
            if x_is_zero(any) && changed.is_zero() {
                break (Outcome::Stuck, ones);
            }
        };
        self.m = m;
        self.n = [R::zero(); NR];
        self.any = xo::zero();
        self.solved = solved;
        (outcome, ones, rounds)
    }
}

// ------------------------------------------------------------------ parse / format
/// Bit j of (digit index + 1), as an XOR mask per digit lane: all-ones where the bit is 0.
static SLICE_FLIP: [Boards; 4] = {
    let mut t = [[[0u32; 4]; 12]; 4];
    let mut j = 0;
    while j < 4 {
        let mut d = 0;
        while d < 12 {
            if (d + 1) >> j & 1 == 0 {
                t[j][d] = [ALL, ALL, ALL, 0];
            }
            d += 1;
        }
        j += 1;
    }
    [Boards(t[0]), Boards(t[1]), Boards(t[2]), Boards(t[3])]
};

/// `ALL_REAL` and `SLICE_FLIP` in the packed layout (`Y2P`): digit 8's band b sits in word 3
/// of digit lane b.
static ALL_REAL_P: Boards = {
    let mut b = ALL_REAL.0;
    b[8] = [0; 4];
    b[0][3] = ALL;
    b[1][3] = ALL;
    b[2][3] = ALL;
    Boards(b)
};
static SLICE_FLIP_P: [Boards; 4] = {
    let mut t = [SLICE_FLIP[0].0, SLICE_FLIP[1].0, SLICE_FLIP[2].0, SLICE_FLIP[3].0];
    let mut j = 0;
    while j < 4 {
        let f = t[j][8][0]; // digit 8 (value 9): ALL where bit j of 9 is 0
        t[j][8] = [0; 4];
        t[j][0][3] = f;
        t[j][1][3] = f;
        t[j][2][3] = f;
        j += 1;
    }
    [Boards(t[0]), Boards(t[1]), Boards(t[2]), Boards(t[3])]
};

/// ASCII puzzle -> [clue cells, bit 0, bit 1, bit 2, bit 3 of the clue value], each as band
/// words [band0, band1, band2, 0]. Any byte other than '1'..='9' is a blank.
#[cfg(all(target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vl"))]
#[inline(always)]
pub unsafe fn slices(p: &[u8; 81]) -> [X; 5] {
    #[inline(always)]
    unsafe fn bands_x(lo: u64, hi: u64) -> X {
        // lo: cells 0..63; hi: cells 17..80
        let w0 = lo as u32 & ALL;
        let w1 = (lo >> 27) as u32 & ALL;
        let w2 = (hi >> 37) as u32 & ALL;
        _mm_setr_epi32(w0 as i32, w1 as i32, w2 as i32, 0)
    }
    let v0 = _mm512_loadu_si512(p.as_ptr() as *const __m512i);
    let v1 = _mm512_loadu_si512(p.as_ptr().add(17) as *const __m512i);
    let one = _mm512_set1_epi8(b'1' as i8);
    let nine = _mm512_set1_epi8(9);
    let k0 = _mm512_cmplt_epu8_mask(_mm512_sub_epi8(v0, one), nine);
    let k1 = _mm512_cmplt_epu8_mask(_mm512_sub_epi8(v1, one), nine);
    let mut s = [bands_x(k0, k1); 5];
    for j in 0..4 {
        let bit = _mm512_set1_epi8(1 << j);
        s[j + 1] = bands_x(_mm512_mask_test_epi8_mask(k0, v0, bit), _mm512_mask_test_epi8_mask(k1, v1, bit));
    }
    s
}

#[cfg(all(target_feature = "avx2", not(all(target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vl"))))]
#[inline(always)]
pub unsafe fn slices(p: &[u8; 81]) -> [X; 5] {
    let mut w = [[0u32; 4]; 5];
    for band in 0..3 {
        // band 2 is loaded 5 bytes early so the 32-byte load stays inside the puzzle
        let (off, sh) = if band < 2 { (27 * band, 0) } else { (49, 5) };
        let v = _mm256_loadu_si256(p.as_ptr().add(off) as *const __m256i);
        let x = _mm256_sub_epi8(v, _mm256_set1_epi8(b'1' as i8));
        let k = _mm256_movemask_epi8(_mm256_cmpeq_epi8(_mm256_min_epu8(x, _mm256_set1_epi8(8)), x)) as u32;
        w[0][band] = (k >> sh) & ALL;
        w[1][band] = ((_mm256_movemask_epi8(_mm256_slli_epi16::<7>(v)) as u32 & k) >> sh) & ALL;
        w[2][band] = ((_mm256_movemask_epi8(_mm256_slli_epi16::<6>(v)) as u32 & k) >> sh) & ALL;
        w[3][band] = ((_mm256_movemask_epi8(_mm256_slli_epi16::<5>(v)) as u32 & k) >> sh) & ALL;
        w[4][band] = ((_mm256_movemask_epi8(_mm256_slli_epi16::<4>(v)) as u32 & k) >> sh) & ALL;
    }
    [xo::from_words(w[0]), xo::from_words(w[1]), xo::from_words(w[2]), xo::from_words(w[3]), xo::from_words(w[4])]
}

impl<R: Reg, const NR: usize> Node<R, NR> {
    /// Root state for a puzzle: all candidates, clues queued for placement.
    #[inline(always)]
    pub unsafe fn root(s: &[X; 5]) -> Self {
        let mut m = [R::zero(); NR];
        let mut n = [R::zero(); NR];
        let (all, flip) = if R::PACKED { (&ALL_REAL_P, &SLICE_FLIP_P) } else { (&ALL_REAL, &SLICE_FLIP) };
        for r in 0..NR {
            m[r] = R::load(all.0.as_ptr().add(r * R::N) as *const u32);
            let f = |j: usize| R::bcast_r(s[j + 1], r).xor(R::load(flip[j].0.as_ptr().add(r * R::N) as *const u32));
            n[r] = f(0).and(f(1)).and(f(2).and(f(3)));
        }
        Node { m, n, any: s[0], solved: s[0] }
    }
}

/// For each band: the four bit-slices of (digit index) over the decided cells, and the
/// decided cells themselves: w[j][band], j = 0..3 slices, j = 4 mask.
#[inline(always)]
fn slice_words(b: &Boards, mask: X) -> [[u32; 4]; 5] {
    let mk = xo::to_words(mask);
    let mut w = [[0u32; 4]; 5];
    for band in 0..3 {
        let p = |d: usize| b.0[d][band];
        let hi = p(4) | p(5) | p(6) | p(7);
        w[0][band] = (p(1) | p(3) | p(5) | p(7)) & mk[band];
        w[1][band] = (p(2) | p(3) | p(6) | p(7)) & mk[band];
        w[2][band] = hi & mk[band];
        w[3][band] = p(8) & mk[band];
        w[4][band] = mk[band];
    }
    w
}

/// Write the cells of [`Boards`] (`mask`: the decided ones; other cells get `blank`).
#[inline(always)]
pub unsafe fn format(b: &Boards, mask: X, blank: u8, out: &mut [u8; 81]) {
    format_slices(&slice_words(b, mask), blank, out)
}

/// Write a full grid given as stage 2's band words (`words[9 * band + digit]`, every cell
/// decided) without going through [`Boards`].
#[inline(always)]
pub unsafe fn format_band_words(words: &[u32; 27], out: &mut [u8; 81]) {
    let mut w = [[0u32; 4]; 5];
    for band in 0..3 {
        let p = |d: usize| words[9 * band + d];
        w[0][band] = p(1) | p(3) | p(5) | p(7);
        w[1][band] = p(2) | p(3) | p(6) | p(7);
        w[2][band] = p(4) | p(5) | p(6) | p(7);
        w[3][band] = p(8);
        w[4][band] = ALL;
    }
    format_slices(&w, b'0', out)
}

/// Bit-slices (see [`slice_words`]) as ASCII digits; cells outside slice 4 get `blank`.
#[cfg(all(target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vl"))]
#[inline(always)]
unsafe fn format_slices(w: &[[u32; 4]; 5], blank: u8, out: &mut [u8; 81]) {
    let p = out.as_mut_ptr();
    for band in 0..3 {
        let mut v = _mm256_mask_blend_epi8(w[4][band], _mm256_set1_epi8(blank as i8), _mm256_set1_epi8(b'1' as i8));
        for j in 0..4 {
            v = _mm256_mask_add_epi8(v, w[j][band], v, _mm256_set1_epi8(1 << j));
        }
        if band < 2 {
            _mm256_storeu_si256(p.add(27 * band) as *mut __m256i, v);
        } else {
            _mm256_mask_storeu_epi8(p.add(54) as *mut i8, 0x07ff_ffff, v);
        }
    }
}

#[cfg(all(target_feature = "avx2", not(all(target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vl"))))]
#[inline(always)]
unsafe fn format_slices(w: &[[u32; 4]; 5], blank: u8, out: &mut [u8; 81]) {
    // bit i of a 32-bit word -> byte i (the expansion used by hydrosudoku's extract, BSD-2)
    let spread = _mm256_setr_epi8(0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3);
    let bits = _mm256_set1_epi64x(0x8040_2010_0804_0201u64 as i64);
    let hit = |x: u32| _mm256_cmpeq_epi8(_mm256_and_si256(_mm256_shuffle_epi8(_mm256_set1_epi32(x as i32), spread), bits), bits);
    let p = out.as_mut_ptr();
    for band in 0..3 {
        let mut v = _mm256_blendv_epi8(_mm256_set1_epi8(blank as i8), _mm256_set1_epi8(b'1' as i8), hit(w[4][band]));
        for j in 0..4 {
            v = _mm256_add_epi8(v, _mm256_and_si256(hit(w[j][band]), _mm256_set1_epi8(1 << j)));
        }
        if band < 2 {
            _mm256_storeu_si256(p.add(27 * band) as *mut __m256i, v);
        } else {
            let mut buf = [0u8; 32];
            _mm256_storeu_si256(buf.as_mut_ptr() as *mut __m256i, v);
            core::ptr::copy_nonoverlapping(buf.as_ptr(), p.add(54), 27);
        }
    }
}

#[cfg(target_arch = "wasm32")]
#[inline(always)]
pub unsafe fn slices(p: &[u8; 81]) -> [X; 5] {
    // six 16-byte chunks; the last starts at 65 so that it ends at cell 80
    let mut m = [0u128; 5];
    for (i, off) in [0usize, 16, 32, 48, 64, 65].into_iter().enumerate() {
        let v = v128_load(p.as_ptr().add(off) as *const v128);
        let k = u8x16_bitmask(u8x16_le(u8x16_sub(v, u8x16_splat(b'1')), u8x16_splat(8))) as u128;
        let _ = i;
        m[0] |= k << off;
        m[1] |= (u8x16_bitmask(u16x8_shl(v, 7)) as u128 & k) << off;
        m[2] |= (u8x16_bitmask(u16x8_shl(v, 6)) as u128 & k) << off;
        m[3] |= (u8x16_bitmask(u16x8_shl(v, 5)) as u128 & k) << off;
        m[4] |= (u8x16_bitmask(u16x8_shl(v, 4)) as u128 & k) << off;
    }
    let x = |v: u128| xo::from_words([v as u32 & ALL, (v >> 27) as u32 & ALL, (v >> 54) as u32 & ALL, 0]);
    [x(m[0]), x(m[1]), x(m[2]), x(m[3]), x(m[4])]
}

#[cfg(target_arch = "wasm32")]
#[inline(always)]
unsafe fn format_slices(w: &[[u32; 4]; 5], blank: u8, out: &mut [u8; 81]) {
    let bits = u64x2_splat(0x8040_2010_0804_0201);
    let idx = [u8x16(0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1), u8x16(2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3)];
    let p = out.as_mut_ptr();
    for band in 0..3 {
        for h in 0..2 {
            let hit = |x: u32| i8x16_eq(v128_and(u8x16_swizzle(u32x4_splat(x), idx[h]), bits), bits);
            let mut v = v128_bitselect(u8x16_splat(b'1'), u8x16_splat(blank), hit(w[4][band]));
            for j in 0..4 {
                v = u8x16_add(v, v128_and(hit(w[j][band]), u8x16_splat(1 << j)));
            }
            if band == 2 && h == 1 {
                let mut buf = [0u8; 16];
                v128_store(buf.as_mut_ptr() as *mut v128, v);
                core::ptr::copy_nonoverlapping(buf.as_ptr(), p.add(70), 11);
            } else {
                v128_store(p.add(27 * band + 16 * h) as *mut v128, v);
            }
        }
    }
}
