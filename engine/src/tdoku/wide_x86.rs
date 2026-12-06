//! 32 bytes as two 16-byte lanes, AVX2 backend (see `volume.rs`). All operations are
//! lane-wise unless named otherwise.
use super::volume::B32;
use super::{V16, V8};
use core::arch::x86_64::*;

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct W(pub __m256i);

#[allow(dead_code)]
impl W {
    #[inline(always)]
    pub fn load(t: &B32) -> W {
        unsafe { W(_mm256_load_si256(t as *const B32 as *const __m256i)) }
    }
    #[inline(always)]
    pub fn zero() -> W {
        unsafe { W(_mm256_setzero_si256()) }
    }
    #[inline(always)]
    pub fn splat8(v: u8) -> W {
        unsafe { W(_mm256_set1_epi8(v as i8)) }
    }
    /// byte `lo` in every byte of lane 0, `hi` in every byte of lane 1
    #[inline(always)]
    pub fn set_lanes8(lo: u8, hi: u8) -> W {
        unsafe { W(_mm256_set_m128i(_mm_set1_epi8(hi as i8), _mm_set1_epi8(lo as i8))) }
    }
    #[inline(always)]
    pub fn from_halves(lo: V8, hi: V8) -> W {
        unsafe { W(_mm256_set_m128i(hi.0, lo.0)) }
    }
    #[inline(always)]
    pub fn from_v16(v: V16) -> W {
        W(v.0)
    }
    #[inline(always)]
    pub fn swap(self) -> W {
        unsafe { W(_mm256_permute2x128_si256(self.0, self.0, 0x01)) }
    }
    /// [a.lane0 | b.lane0]
    #[inline(always)]
    pub fn lo_lo(a: W, b: W) -> W {
        unsafe { W(_mm256_permute2x128_si256(a.0, b.0, 0x20)) }
    }
    /// [a.lane1 | b.lane1]
    #[inline(always)]
    pub fn hi_hi(a: W, b: W) -> W {
        unsafe { W(_mm256_permute2x128_si256(a.0, b.0, 0x31)) }
    }
    /// [a.lane0 | b.lane1]
    #[inline(always)]
    pub fn lo_hi(a: W, b: W) -> W {
        unsafe { W(_mm256_blend_epi32(a.0, b.0, 0xf0)) }
    }
    /// dwords (0, 2, 4, 7 | 1, 3, 5, 7) of the 8
    #[inline(always)]
    pub fn perm_c02(self) -> W {
        unsafe { W(_mm256_permutevar8x32_epi32(self.0, _mm256_setr_epi32(0, 2, 4, 7, 1, 3, 5, 7))) }
    }
    /// dwords (2, 3, 7, 7 | 0, 2, 4, 7) of the 8
    #[inline(always)]
    pub fn perm_r1c1(self) -> W {
        unsafe { W(_mm256_permutevar8x32_epi32(self.0, _mm256_setr_epi32(2, 3, 7, 7, 0, 2, 4, 7))) }
    }
    #[inline(always)]
    pub fn and(self, o: W) -> W {
        unsafe { W(_mm256_and_si256(self.0, o.0)) }
    }
    #[inline(always)]
    pub fn or(self, o: W) -> W {
        unsafe { W(_mm256_or_si256(self.0, o.0)) }
    }
    #[inline(always)]
    pub fn xor(self, o: W) -> W {
        unsafe { W(_mm256_xor_si256(self.0, o.0)) }
    }
    /// self & !o
    #[inline(always)]
    pub fn and_not(self, o: W) -> W {
        unsafe { W(_mm256_andnot_si256(o.0, self.0)) }
    }
    #[inline(always)]
    pub fn cmpeq8(self, o: W) -> W {
        unsafe { W(_mm256_cmpeq_epi8(self.0, o.0)) }
    }
    #[inline(always)]
    pub fn min8(self, o: W) -> W {
        unsafe { W(_mm256_min_epu8(self.0, o.0)) }
    }
    #[inline(always)]
    pub fn max8(self, o: W) -> W {
        unsafe { W(_mm256_max_epu8(self.0, o.0)) }
    }
    #[inline(always)]
    pub fn adds8(self, o: W) -> W {
        unsafe { W(_mm256_adds_epu8(self.0, o.0)) }
    }
    #[inline(always)]
    pub fn subs8(self, o: W) -> W {
        unsafe { W(_mm256_subs_epu8(self.0, o.0)) }
    }
    #[inline(always)]
    pub fn add8(self, o: W) -> W {
        unsafe { W(_mm256_add_epi8(self.0, o.0)) }
    }
    #[inline(always)]
    pub fn sub8(self, o: W) -> W {
        unsafe { W(_mm256_sub_epi8(self.0, o.0)) }
    }
    #[inline(always)]
    pub fn avg8(self, o: W) -> W {
        unsafe { W(_mm256_avg_epu8(self.0, o.0)) }
    }
    /// each byte >> 3
    #[inline(always)]
    pub fn shr8_3(self) -> W {
        unsafe { W(_mm256_and_si256(_mm256_srli_epi16(self.0, 3), _mm256_set1_epi8(0x1f))) }
    }
    /// table lookup per lane; every index byte must be < 16 or >= 0x80 (which gives 0)
    #[inline(always)]
    pub fn shuffle(self, idx: W) -> W {
        unsafe { W(_mm256_shuffle_epi8(self.0, idx.0)) }
    }
    /// table lookup per lane for indices 0..=31: 0 for an index >= 16
    #[inline(always)]
    pub fn lookup32(self, idx: W) -> W {
        unsafe { W(_mm256_shuffle_epi8(self.0, _mm256_adds_epu8(idx.0, _mm256_set1_epi8(0x70)))) }
    }
    #[inline(always)]
    pub fn unpacklo64(a: W, b: W) -> W {
        unsafe { W(_mm256_unpacklo_epi64(a.0, b.0)) }
    }
    #[inline(always)]
    pub fn unpackhi64(a: W, b: W) -> W {
        unsafe { W(_mm256_unpackhi_epi64(a.0, b.0)) }
    }
    /// popcount of every byte (bytes hold at most 6 bits)
    #[inline(always)]
    pub fn pop8(self) -> W {
        #[cfg(all(target_feature = "avx512bitalg", target_feature = "avx512vl"))]
        unsafe {
            W(_mm256_popcnt_epi8(self.0))
        }
        #[cfg(not(all(target_feature = "avx512bitalg", target_feature = "avx512vl")))]
        unsafe {
            let lo4 = _mm256_set1_epi8(0x0f);
            let t = _mm256_setr_epi8(0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4, 0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4);
            let lo = _mm256_shuffle_epi8(t, _mm256_and_si256(self.0, lo4));
            let hi = _mm256_shuffle_epi8(t, _mm256_and_si256(_mm256_srli_epi16(self.0, 4), lo4));
            W(_mm256_add_epi8(lo, hi))
        }
    }
    /// popcount of every byte, for bytes below 64 (bit 7 clear: the low-nibble lookup needs no mask)
    #[inline(always)]
    pub fn pop8_small(self) -> W {
        #[cfg(all(target_feature = "avx512bitalg", target_feature = "avx512vl"))]
        unsafe {
            W(_mm256_popcnt_epi8(self.0))
        }
        #[cfg(not(all(target_feature = "avx512bitalg", target_feature = "avx512vl")))]
        unsafe {
            let t = _mm256_setr_epi8(0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4, 0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4);
            let lo = _mm256_shuffle_epi8(t, self.0);
            let hi = _mm256_shuffle_epi8(t, _mm256_and_si256(_mm256_srli_epi16(self.0, 4), _mm256_set1_epi8(0x0f)));
            W(_mm256_add_epi8(lo, hi))
        }
    }
    /// a byte whose low nibble indexes a 16-byte table, ready for `shuffle` (bit 7 clear here)
    #[inline(always)]
    pub fn idx_lo(self) -> W {
        self
    }
    /// each u16 >> 4
    #[inline(always)]
    pub fn shr16_4(self) -> W {
        unsafe { W(_mm256_srli_epi16(self.0, 4)) }
    }
    /// 8x8 bit-matrix transpose of each qword without GFNI: byte r bit c -> byte c bit r
    /// (Hacker's Delight, transpose8)
    #[inline(always)]
    pub fn transpose8x8(self) -> W {
        unsafe {
            let mut x = self.0;
            let t = _mm256_and_si256(_mm256_xor_si256(x, _mm256_srli_epi64(x, 7)), _mm256_set1_epi64x(0x00AA00AA00AA00AA));
            x = _mm256_xor_si256(x, _mm256_xor_si256(t, _mm256_slli_epi64(t, 7)));
            let t = _mm256_and_si256(_mm256_xor_si256(x, _mm256_srli_epi64(x, 14)), _mm256_set1_epi64x(0x0000CCCC0000CCCC));
            x = _mm256_xor_si256(x, _mm256_xor_si256(t, _mm256_slli_epi64(t, 14)));
            let t = _mm256_and_si256(_mm256_xor_si256(x, _mm256_srli_epi64(x, 28)), _mm256_set1_epi64x(0x00000000F0F0F0F0));
            W(_mm256_xor_si256(x, _mm256_xor_si256(t, _mm256_slli_epi64(t, 28))))
        }
    }
    /// per lane: ((byte 0 + byte 8 of `self`) >> 1) in bytes 0..8 (`sel` = 0 in 0..8, 0x80
    /// elsewhere), from the lane sums `sad` leaves in qwords
    #[inline(always)]
    pub fn lane_sum_half(self, sel: W) -> W {
        unsafe {
            let sad = _mm256_sad_epu8(self.0, _mm256_setzero_si256());
            let r = _mm256_srli_epi16(_mm256_add_epi64(sad, _mm256_bsrli_epi128(sad, 8)), 1);
            W(_mm256_shuffle_epi8(r, sel.0))
        }
    }
    #[inline(always)]
    pub fn is_zero(self) -> bool {
        unsafe { _mm256_testz_si256(self.0, self.0) != 0 }
    }
    /// sum of the 16 bytes of each lane
    #[inline(always)]
    pub fn lane_sums(self) -> (u32, u32) {
        unsafe {
            let sad = _mm256_sad_epu8(self.0, _mm256_setzero_si256());
            let r = _mm256_add_epi64(sad, _mm256_bsrli_epi128(sad, 8));
            (_mm256_extract_epi16(r, 0) as u32, _mm256_extract_epi16(r, 8) as u32)
        }
    }
    /// maximum of the 32 bytes
    #[inline(always)]
    pub fn hmax8(self) -> u8 {
        unsafe {
            let m = _mm_max_epu8(_mm256_castsi256_si128(self.0), _mm256_extracti128_si256(self.0, 1));
            // max of bytes = 255 - min of (255 - byte); phminposuw works on u16, so fold pairs first
            let inv = _mm_xor_si128(m, _mm_set1_epi8(-1));
            let pair = _mm_min_epu8(inv, _mm_srli_epi16(inv, 8));
            let mp = _mm_minpos_epu16(_mm_and_si128(pair, _mm_set1_epi16(0x00ff)));
            255 - (_mm_cvtsi128_si32(mp) as u8)
        }
    }
    #[inline(always)]
    pub fn movemask8(self) -> u32 {
        unsafe { _mm256_movemask_epi8(self.0) as u32 }
    }
    #[inline(always)]
    pub fn to_bytes(self) -> [u8; 32] {
        unsafe { core::mem::transmute(self.0) }
    }
    /// 8x8 bit-matrix transpose of each qword (GFNI)
    #[cfg(target_feature = "gfni")]
    #[inline(always)]
    pub fn gf_transpose(self) -> W {
        unsafe { W(_mm256_gf2p8affine_epi64_epi8(_mm256_set1_epi64x(0x8040201008040201u64 as i64), self.0, 0)) }
    }
}
