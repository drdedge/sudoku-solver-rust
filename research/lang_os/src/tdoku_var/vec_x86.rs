//! x86-64 vector types. V8 = 8 x u16 in an XMM register; V16 = 16 x u16 in a YMM
//! register when AVX2 is enabled at compile time (otherwise see `pair.rs`).
//! Mirrors tdoku's src/simd_vectors.h (BSD-2, (c) 2019 Tom Dillon), including its use of
//! AVX-512VL/BW/BITALG/VBMI2/VPOPCNTDQ instructions when the build enables them.
#![allow(unused_unsafe)]

use super::{A16, A8};
use core::arch::x86_64::*;

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct V8(pub __m128i);

impl V8 {
    #[inline(always)]
    pub fn load(a: &A8) -> Self {
        unsafe { V8(_mm_load_si128(a.0.as_ptr() as *const __m128i)) }
    }
    #[inline(always)]
    pub fn to_array(self) -> [u16; 8] {
        unsafe { core::mem::transmute(self.0) }
    }
    #[inline(always)]
    pub fn zero() -> Self {
        unsafe { V8(_mm_setzero_si128()) }
    }
    #[inline(always)]
    pub fn splat(v: u16) -> Self {
        unsafe { V8(_mm_set1_epi16(v as i16)) }
    }
    #[inline(always)]
    pub fn and(self, o: Self) -> Self {
        unsafe { V8(_mm_and_si128(self.0, o.0)) }
    }
    #[inline(always)]
    pub fn or(self, o: Self) -> Self {
        unsafe { V8(_mm_or_si128(self.0, o.0)) }
    }
    #[inline(always)]
    pub fn xor(self, o: Self) -> Self {
        unsafe { V8(_mm_xor_si128(self.0, o.0)) }
    }
    /// self & !o
    #[inline(always)]
    pub fn and_not(self, o: Self) -> Self {
        unsafe { V8(_mm_andnot_si128(o.0, self.0)) }
    }
    #[inline(always)]
    pub fn or3(x: Self, y: Self, z: Self) -> Self {
        #[cfg(all(target_feature = "avx512vl", target_feature = "avx512f"))]
        unsafe {
            V8(_mm_ternarylogic_epi32(x.0, y.0, z.0, 0b1111_1110))
        }
        #[cfg(not(all(target_feature = "avx512vl", target_feature = "avx512f")))]
        x.or(y).or(z)
    }
    /// (x & y) | z
    #[inline(always)]
    pub fn and_or(x: Self, y: Self, z: Self) -> Self {
        #[cfg(all(target_feature = "avx512vl", target_feature = "avx512f"))]
        unsafe {
            V8(_mm_ternarylogic_epi32(x.0, y.0, z.0, 0b1110_1010))
        }
        #[cfg(not(all(target_feature = "avx512vl", target_feature = "avx512f")))]
        x.and(y).or(z)
    }
    #[inline(always)]
    pub fn is_zero(self) -> bool {
        #[cfg(target_feature = "sse4.1")]
        unsafe {
            _mm_testz_si128(self.0, self.0) != 0
        }
        #[cfg(not(target_feature = "sse4.1"))]
        unsafe {
            _mm_movemask_epi8(_mm_cmpeq_epi8(self.0, _mm_setzero_si128())) == 0xffff
        }
    }
    #[inline(always)]
    pub fn intersects(self, o: Self) -> bool {
        #[cfg(target_feature = "sse4.1")]
        unsafe {
            _mm_testz_si128(self.0, o.0) == 0
        }
        #[cfg(not(target_feature = "sse4.1"))]
        {
            !self.and(o).is_zero()
        }
    }
    #[inline(always)]
    pub fn subset_of(self, o: Self) -> bool {
        #[cfg(target_feature = "sse4.1")]
        unsafe {
            _mm_testc_si128(o.0, self.0) != 0
        }
        #[cfg(not(target_feature = "sse4.1"))]
        {
            self.and_not(o).is_zero()
        }
    }
    #[inline(always)]
    pub fn cmpeq(self, o: Self) -> Self {
        unsafe { V8(_mm_cmpeq_epi16(self.0, o.0)) }
    }
    #[inline(always)]
    pub fn nonzero_mask(self) -> Self {
        unsafe { V8(_mm_cmpgt_epi16(self.0, _mm_setzero_si128())) }
    }
    #[inline(always)]
    pub fn any_lt(self, o: Self) -> bool {
        unsafe { _mm_movemask_epi8(_mm_cmpgt_epi16(o.0, self.0)) != 0 }
    }
    #[inline(always)]
    pub fn shuffle(self, ctrl: Self) -> Self {
        unsafe { V8(_mm_shuffle_epi8(self.0, ctrl.0)) }
    }
    #[inline(always)]
    pub fn popcounts9(self) -> Self {
        #[cfg(all(target_feature = "avx512bitalg", target_feature = "avx512vl"))]
        unsafe {
            V8(_mm_popcnt_epi16(self.0))
        }
        #[cfg(not(all(target_feature = "avx512bitalg", target_feature = "avx512vl")))]
        unsafe {
            let lookup = _mm_setr_epi8(0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4);
            let mask4 = _mm_set1_epi16(0x0f);
            let s03 = _mm_shuffle_epi8(lookup, _mm_and_si128(self.0, mask4));
            let s47 = _mm_shuffle_epi8(lookup, _mm_srli_epi16(self.0, 4));
            V8(_mm_add_epi16(_mm_add_epi16(s03, s47), _mm_srli_epi16(self.0, 8)))
        }
    }
    /// Rotate the four words of each 64-bit row by one position.
    #[inline(always)]
    pub fn rotate_rows(self) -> Self {
        unsafe { V8(_mm_shuffle_epi8(self.0, _mm_setr_epi8(2, 3, 4, 5, 6, 7, 0, 1, 10, 11, 12, 13, 14, 15, 8, 9))) }
    }
    #[inline(always)]
    pub fn rotate_rows2(self) -> Self {
        unsafe { V8(_mm_shuffle_epi32(self.0, 0b1011_0001)) }
    }
    /// Swap the two 64-bit halves.
    #[inline(always)]
    pub fn rotate_cols(self) -> Self {
        unsafe { V8(_mm_shuffle_epi32(self.0, 0b0100_1110)) }
    }
    /// [a.hi64, b.lo64]
    #[inline(always)]
    pub fn hi_lo(a: Self, b: Self) -> Self {
        unsafe { V8(_mm_alignr_epi8(b.0, a.0, 8)) }
    }
    /// Lowest set bit of every 16-bit lane.
    #[inline(always)]
    pub fn low_bit_per_lane(self) -> Self {
        unsafe { V8(_mm_and_si128(self.0, _mm_sign_epi16(self.0, _mm_set1_epi16(-1)))) }
    }
    #[inline(always)]
    pub fn to_u64x2(self) -> [u64; 2] {
        unsafe { core::mem::transmute(self.0) }
    }
    #[inline(always)]
    pub fn from_u64x2(a: [u64; 2]) -> Self {
        unsafe { V8(core::mem::transmute::<[u64; 2], __m128i>(a)) }
    }
    /// Total number of set bits.
    #[inline(always)]
    pub fn popcount(self) -> u32 {
        let a = self.to_u64x2();
        a[0].count_ones() + a[1].count_ones()
    }
}

/// Bitmask of cells holding a clue ('1'..='9').
#[inline(always)]
pub fn clue_mask(p: &[u8; 81]) -> u128 {
    unsafe {
        let one = _mm_set1_epi8(b'1' as i8);
        let eight = _mm_set1_epi8(8);
        let f = |off: usize| -> u128 {
            let x = _mm_sub_epi8(_mm_loadu_si128(p.as_ptr().add(off) as *const __m128i), one);
            // unsigned x <= 8
            (_mm_movemask_epi8(_mm_cmpeq_epi8(_mm_min_epu8(x, eight), x)) as u32 as u128) << off
        };
        f(0) | f(16) | f(32) | f(48) | f(64) | f(65)
    }
}

/// Index (bits 16..) and value (low 16 bits) of the minimum of `v[i] - sub` as u16.
#[inline(always)]
pub fn min_pos_sub(v: [u16; 8], sub: u16) -> u32 {
    #[cfg(target_feature = "sse4.1")]
    unsafe {
        let x: __m128i = core::mem::transmute(v);
        _mm_cvtsi128_si32(_mm_minpos_epu16(_mm_sub_epi16(x, _mm_set1_epi16(sub as i16)))) as u32
    }
    #[cfg(not(target_feature = "sse4.1"))]
    {
        super::min_pos_sub_scalar(v, sub)
    }
}

#[cfg(target_feature = "avx2")]
mod wide {
    use super::*;

    #[derive(Clone, Copy)]
    #[repr(transparent)]
    pub struct V16(pub __m256i);

    impl V16 {
        #[inline(always)]
        pub fn load(a: &A16) -> Self {
            unsafe { V16(_mm256_load_si256(a.0.as_ptr() as *const __m256i)) }
        }
        #[inline(always)]
        pub fn to_array(self) -> [u16; 16] {
            unsafe { core::mem::transmute(self.0) }
        }
        #[inline(always)]
        pub fn from_halves(lo: V8, hi: V8) -> Self {
            unsafe { V16(_mm256_set_m128i(hi.0, lo.0)) }
        }
        #[inline(always)]
        pub fn dup(x: V8) -> Self {
            unsafe { V16(_mm256_broadcastsi128_si256(x.0)) }
        }
        #[inline(always)]
        pub fn splat(v: u16) -> Self {
            unsafe { V16(_mm256_set1_epi16(v as i16)) }
        }
        #[inline(always)]
        pub fn lo(self) -> V8 {
            unsafe { V8(_mm256_castsi256_si128(self.0)) }
        }
        #[inline(always)]
        pub fn hi(self) -> V8 {
            unsafe { V8(_mm256_extracti128_si256(self.0, 1)) }
        }
        #[inline(always)]
        pub fn and(self, o: Self) -> Self {
            unsafe { V16(_mm256_and_si256(self.0, o.0)) }
        }
        #[inline(always)]
        pub fn or(self, o: Self) -> Self {
            unsafe { V16(_mm256_or_si256(self.0, o.0)) }
        }
        #[inline(always)]
        pub fn and_not(self, o: Self) -> Self {
            unsafe { V16(_mm256_andnot_si256(o.0, self.0)) }
        }
        #[inline(always)]
        pub fn or3(x: Self, y: Self, z: Self) -> Self {
            #[cfg(all(target_feature = "avx512vl", target_feature = "avx512f"))]
            unsafe {
                V16(_mm256_ternarylogic_epi32(x.0, y.0, z.0, 0b1111_1110))
            }
            #[cfg(not(all(target_feature = "avx512vl", target_feature = "avx512f")))]
            x.or(y).or(z)
        }
        /// (x ^ y) | z
        #[inline(always)]
        pub fn xor_or(x: Self, y: Self, z: Self) -> Self {
            #[cfg(all(target_feature = "avx512vl", target_feature = "avx512f"))]
            unsafe {
                V16(_mm256_ternarylogic_epi32(x.0, y.0, z.0, 0b1011_1110))
            }
            #[cfg(not(all(target_feature = "avx512vl", target_feature = "avx512f")))]
            unsafe {
                V16(_mm256_or_si256(_mm256_xor_si256(x.0, y.0), z.0))
            }
        }
        /// (x & y) | z
        #[inline(always)]
        pub fn and_or(x: Self, y: Self, z: Self) -> Self {
            #[cfg(all(target_feature = "avx512vl", target_feature = "avx512f"))]
            unsafe {
                V16(_mm256_ternarylogic_epi32(x.0, y.0, z.0, 0b1110_1010))
            }
            #[cfg(not(all(target_feature = "avx512vl", target_feature = "avx512f")))]
            x.and(y).or(z)
        }
        /// (x & !y) | z
        #[inline(always)]
        pub fn andnot_or(x: Self, y: Self, z: Self) -> Self {
            #[cfg(all(target_feature = "avx512vl", target_feature = "avx512f"))]
            unsafe {
                V16(_mm256_ternarylogic_epi32(x.0, y.0, z.0, 0b1011_1010))
            }
            #[cfg(not(all(target_feature = "avx512vl", target_feature = "avx512f")))]
            x.and_not(y).or(z)
        }
        #[inline(always)]
        pub fn intersects(self, o: Self) -> bool {
            unsafe { _mm256_testz_si256(self.0, o.0) == 0 }
        }
        #[inline(always)]
        pub fn subset_of(self, o: Self) -> bool {
            unsafe { _mm256_testc_si256(o.0, self.0) != 0 }
        }
        #[inline(always)]
        pub fn cmpeq(self, o: Self) -> Self {
            unsafe { V16(_mm256_cmpeq_epi16(self.0, o.0)) }
        }
        #[inline(always)]
        pub fn nonzero_mask(self) -> Self {
            unsafe { V16(_mm256_cmpgt_epi16(self.0, _mm256_setzero_si256())) }
        }
        #[inline(always)]
        pub fn any_lt(self, o: Self) -> bool {
            #[cfg(all(target_feature = "avx512vl", target_feature = "avx512bw"))]
            unsafe {
                _mm256_cmplt_epi16_mask(self.0, o.0) != 0
            }
            #[cfg(not(all(target_feature = "avx512vl", target_feature = "avx512bw")))]
            unsafe {
                _mm256_movemask_epi8(_mm256_cmpgt_epi16(o.0, self.0)) != 0
            }
        }
        #[inline(always)]
        pub fn popcounts9(self) -> Self {
            #[cfg(all(target_feature = "avx512bitalg", target_feature = "avx512vl"))]
            unsafe {
                V16(_mm256_popcnt_epi16(self.0))
            }
            #[cfg(not(all(target_feature = "avx512bitalg", target_feature = "avx512vl")))]
            unsafe {
                let lookup = _mm256_setr_epi8(0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4, 0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4);
                let mask4 = _mm256_set1_epi16(0x0f);
                let s03 = _mm256_shuffle_epi8(lookup, _mm256_and_si256(self.0, mask4));
                let s47 = _mm256_shuffle_epi8(lookup, _mm256_srli_epi16(self.0, 4));
                V16(_mm256_add_epi16(_mm256_add_epi16(s03, s47), _mm256_srli_epi16(self.0, 8)))
            }
        }
        #[inline(always)]
        pub fn shuffle(self, ctrl: Self) -> Self {
            unsafe { V16(_mm256_shuffle_epi8(self.0, ctrl.0)) }
        }
        #[inline(always)]
        pub fn rotate_rows(self) -> Self {
            #[cfg(all(target_feature = "avx512vbmi2", target_feature = "avx512vl"))]
            unsafe {
                V16(_mm256_shldi_epi64(self.0, self.0, 16))
            }
            #[cfg(not(all(target_feature = "avx512vbmi2", target_feature = "avx512vl")))]
            unsafe {
                V16(_mm256_shuffle_epi8(
                    self.0,
                    _mm256_setr_epi8(2, 3, 4, 5, 6, 7, 0, 1, 10, 11, 12, 13, 14, 15, 8, 9, 2, 3, 4, 5, 6, 7, 0, 1, 10, 11, 12, 13, 14, 15, 8, 9),
                ))
            }
        }
        #[inline(always)]
        pub fn rotate_rows2(self) -> Self {
            unsafe { V16(_mm256_shuffle_epi32(self.0, 0b1011_0001)) }
        }
        #[inline(always)]
        pub fn rotate_cols(self) -> Self {
            unsafe { V16(_mm256_permute4x64_epi64(self.0, 0b0011_1001)) }
        }
        #[inline(always)]
        pub fn rotate_cols2(self) -> Self {
            unsafe { V16(_mm256_permute4x64_epi64(self.0, 0b0100_1110)) }
        }
        #[inline(always)]
        pub fn to_u64x4(self) -> [u64; 4] {
            unsafe { core::mem::transmute(self.0) }
        }
    }
}
#[cfg(target_feature = "avx2")]
pub use wide::V16;
