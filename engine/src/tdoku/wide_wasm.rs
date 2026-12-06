//! 32 bytes as two 16-byte lanes, WebAssembly simd128 backend (see `volume.rs`): a pair
//! of v128. All operations are lane-wise unless named otherwise.
use super::volume::B32;
use super::{V16, V8};
use core::arch::wasm32::*;

#[derive(Clone, Copy)]
pub struct W(pub v128, pub v128);

macro_rules! lanewise {
    ($($name:ident => $f:ident),* $(,)?) => {
        $(
            #[inline(always)]
            pub fn $name(self, o: W) -> W {
                W($f(self.0, o.0), $f(self.1, o.1))
            }
        )*
    };
}

#[allow(dead_code)]
impl W {
    #[inline(always)]
    pub fn load(t: &B32) -> W {
        unsafe { W(v128_load(t.0.as_ptr() as *const v128), v128_load(t.0.as_ptr().add(16) as *const v128)) }
    }
    #[inline(always)]
    pub fn zero() -> W {
        W(u64x2_splat(0), u64x2_splat(0))
    }
    #[inline(always)]
    pub fn splat8(v: u8) -> W {
        W(u8x16_splat(v), u8x16_splat(v))
    }
    #[inline(always)]
    pub fn set_lanes8(lo: u8, hi: u8) -> W {
        W(u8x16_splat(lo), u8x16_splat(hi))
    }
    #[inline(always)]
    pub fn from_halves(lo: V8, hi: V8) -> W {
        W(lo.0, hi.0)
    }
    #[inline(always)]
    pub fn from_v16(v: V16) -> W {
        W(v.lo().0, v.hi().0)
    }
    #[inline(always)]
    pub fn swap(self) -> W {
        W(self.1, self.0)
    }
    #[inline(always)]
    pub fn lo_lo(a: W, b: W) -> W {
        W(a.0, b.0)
    }
    #[inline(always)]
    pub fn hi_hi(a: W, b: W) -> W {
        W(a.1, b.1)
    }
    #[inline(always)]
    pub fn lo_hi(a: W, b: W) -> W {
        W(a.0, b.1)
    }
    #[inline(always)]
    pub fn perm_c02(self) -> W {
        W(i32x4_shuffle::<0, 2, 4, 7>(self.0, self.1), i32x4_shuffle::<1, 3, 5, 7>(self.0, self.1))
    }
    #[inline(always)]
    pub fn perm_r1c1(self) -> W {
        W(i32x4_shuffle::<2, 3, 7, 7>(self.0, self.1), i32x4_shuffle::<0, 2, 4, 7>(self.0, self.1))
    }
    lanewise! {
        and => v128_and, or => v128_or, xor => v128_xor, and_not => v128_andnot,
        cmpeq8 => i8x16_eq, min8 => u8x16_min, max8 => u8x16_max,
        adds8 => u8x16_add_sat, subs8 => u8x16_sub_sat, add8 => i8x16_add, sub8 => i8x16_sub,
        avg8 => u8x16_avgr,
    }
    #[inline(always)]
    pub fn shr8_3(self) -> W {
        W(u8x16_shr(self.0, 3), u8x16_shr(self.1, 3))
    }
    /// every index byte must be < 16 or >= 0x80 (which gives 0)
    #[inline(always)]
    pub fn shuffle(self, idx: W) -> W {
        W(i8x16_swizzle(self.0, idx.0), i8x16_swizzle(self.1, idx.1))
    }
    /// indices 0..=31: 0 for an index >= 16 (swizzle's own rule)
    #[inline(always)]
    pub fn lookup32(self, idx: W) -> W {
        self.shuffle(idx)
    }
    #[inline(always)]
    pub fn unpacklo64(a: W, b: W) -> W {
        W(i64x2_shuffle::<0, 2>(a.0, b.0), i64x2_shuffle::<0, 2>(a.1, b.1))
    }
    #[inline(always)]
    pub fn unpackhi64(a: W, b: W) -> W {
        W(i64x2_shuffle::<1, 3>(a.0, b.0), i64x2_shuffle::<1, 3>(a.1, b.1))
    }
    #[inline(always)]
    pub fn pop8(self) -> W {
        W(i8x16_popcnt(self.0), i8x16_popcnt(self.1))
    }
    /// a byte whose low nibble indexes a 16-byte table, ready for `shuffle` (swizzle gives 0
    /// for any index >= 16, so the high nibble is cleared)
    #[inline(always)]
    pub fn idx_lo(self) -> W {
        W(v128_and(self.0, u8x16_splat(0x0f)), v128_and(self.1, u8x16_splat(0x0f)))
    }
    /// each u16 >> 4
    #[inline(always)]
    pub fn shr16_4(self) -> W {
        W(u16x8_shr(self.0, 4), u16x8_shr(self.1, 4))
    }
    #[inline(always)]
    pub fn pop8_small(self) -> W {
        self.pop8()
    }
    /// per lane: (sum of the lane's bytes >> 1) in the bytes where `sel` is 0, 0 where it is 0x80
    #[inline(always)]
    pub fn lane_sum_half(self, sel: W) -> W {
        let (l, h) = self.lane_sums();
        W::set_lanes8((l >> 1) as u8, (h >> 1) as u8).shuffle(sel)
    }
    #[inline(always)]
    pub fn is_zero(self) -> bool {
        !v128_any_true(v128_or(self.0, self.1))
    }
    #[inline(always)]
    pub fn lane_sums(self) -> (u32, u32) {
        #[inline(always)]
        fn sum(v: v128) -> u32 {
            let s = u32x4_extadd_pairwise_u16x8(u16x8_extadd_pairwise_u8x16(v));
            let s = i32x4_add(s, i64x2_shuffle::<1, 0>(s, s));
            (u32x4_extract_lane::<0>(s)).wrapping_add(u32x4_extract_lane::<1>(s))
        }
        (sum(self.0), sum(self.1))
    }
    #[inline(always)]
    pub fn hmax8(self) -> u8 {
        let m = u8x16_max(self.0, self.1);
        let m = u8x16_max(m, i64x2_shuffle::<1, 0>(m, m));
        let m = u8x16_max(m, i32x4_shuffle::<1, 0, 3, 2>(m, m));
        let m = u8x16_max(m, i16x8_shuffle::<1, 0, 3, 2, 5, 4, 7, 6>(m, m));
        let x = u16x8_extract_lane::<0>(m);
        (x as u8).max((x >> 8) as u8)
    }
    #[inline(always)]
    pub fn movemask8(self) -> u32 {
        i8x16_bitmask(self.0) as u32 | (i8x16_bitmask(self.1) as u32) << 16
    }
    #[inline(always)]
    pub fn to_bytes(self) -> [u8; 32] {
        unsafe { core::mem::transmute([self.0, self.1]) }
    }
}
