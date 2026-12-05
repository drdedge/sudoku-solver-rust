//! WebAssembly simd128 implementation of the 8 x u16 vector. wasm has no 256-bit
//! vectors, no ternary logic and no per-lane popcount for 16-bit lanes; `i8x16_swizzle`
//! stands in for pshufb and `i8x16_popcnt` for the nibble lookup.

use super::A8;
use core::arch::wasm32::*;

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct V8(pub v128);

impl V8 {
    #[inline(always)]
    pub fn load(a: &A8) -> Self {
        unsafe { V8(v128_load(a.0.as_ptr() as *const v128)) }
    }
    #[inline(always)]
    pub fn to_array(self) -> [u16; 8] {
        unsafe { core::mem::transmute(self.0) }
    }
    #[inline(always)]
    pub fn zero() -> Self {
        V8(u64x2_splat(0))
    }
    #[inline(always)]
    pub fn splat(v: u16) -> Self {
        V8(u16x8_splat(v))
    }
    #[inline(always)]
    pub fn and(self, o: Self) -> Self {
        V8(v128_and(self.0, o.0))
    }
    #[inline(always)]
    pub fn or(self, o: Self) -> Self {
        V8(v128_or(self.0, o.0))
    }
    #[inline(always)]
    pub fn xor(self, o: Self) -> Self {
        V8(v128_xor(self.0, o.0))
    }
    #[inline(always)]
    pub fn and_not(self, o: Self) -> Self {
        V8(v128_andnot(self.0, o.0))
    }
    #[inline(always)]
    pub fn or3(x: Self, y: Self, z: Self) -> Self {
        x.or(y).or(z)
    }
    #[inline(always)]
    pub fn and_or(x: Self, y: Self, z: Self) -> Self {
        x.and(y).or(z)
    }
    #[inline(always)]
    pub fn is_zero(self) -> bool {
        !v128_any_true(self.0)
    }
    #[inline(always)]
    pub fn intersects(self, o: Self) -> bool {
        v128_any_true(v128_and(self.0, o.0))
    }
    #[inline(always)]
    pub fn subset_of(self, o: Self) -> bool {
        !v128_any_true(v128_andnot(self.0, o.0))
    }
    #[inline(always)]
    pub fn cmpeq(self, o: Self) -> Self {
        V8(u16x8_eq(self.0, o.0))
    }
    #[inline(always)]
    pub fn nonzero_mask(self) -> Self {
        V8(u16x8_ne(self.0, u16x8_splat(0)))
    }
    #[inline(always)]
    pub fn any_lt(self, o: Self) -> bool {
        v128_any_true(u16x8_lt(self.0, o.0))
    }
    #[inline(always)]
    pub fn shuffle(self, ctrl: Self) -> Self {
        V8(u8x16_swizzle(self.0, ctrl.0))
    }
    #[inline(always)]
    pub fn popcounts9(self) -> Self {
        // per-byte popcount, then fold the high byte of each lane into the low byte
        let b = u8x16_popcnt(self.0);
        V8(u16x8_add(v128_and(b, u16x8_splat(0xff)), u16x8_shr(b, 8)))
    }
    #[inline(always)]
    pub fn rotate_rows(self) -> Self {
        V8(u16x8_shuffle::<1, 2, 3, 0, 5, 6, 7, 4>(self.0, self.0))
    }
    #[inline(always)]
    pub fn rotate_rows2(self) -> Self {
        V8(u32x4_shuffle::<1, 0, 3, 2>(self.0, self.0))
    }
    #[inline(always)]
    pub fn rotate_cols(self) -> Self {
        V8(u64x2_shuffle::<1, 0>(self.0, self.0))
    }
    #[inline(always)]
    pub fn hi_lo(a: Self, b: Self) -> Self {
        V8(u64x2_shuffle::<1, 2>(a.0, b.0))
    }
    #[inline(always)]
    pub fn low_bit_per_lane(self) -> Self {
        V8(v128_and(self.0, i16x8_neg(self.0)))
    }
    #[inline(always)]
    pub fn to_u64x2(self) -> [u64; 2] {
        [u64x2_extract_lane::<0>(self.0), u64x2_extract_lane::<1>(self.0)]
    }
    #[inline(always)]
    pub fn from_u64x2(a: [u64; 2]) -> Self {
        V8(u64x2(a[0], a[1]))
    }
    #[inline(always)]
    pub fn popcount(self) -> u32 {
        let a = self.to_u64x2();
        a[0].count_ones() + a[1].count_ones()
    }
}

#[inline(always)]
pub fn clue_mask(p: &[u8; 81]) -> u128 {
    unsafe {
        let one = u8x16_splat(b'1');
        let nine = u8x16_splat(9);
        let f = |off: usize| -> u128 {
            let x = u8x16_sub(v128_load(p.as_ptr().add(off) as *const v128), one);
            (u8x16_bitmask(u8x16_lt(x, nine)) as u128) << off
        };
        f(0) | f(16) | f(32) | f(48) | f(64) | f(65)
    }
}

#[inline(always)]
pub fn min_pos_sub(v: [u16; 8], sub: u16) -> u32 {
    super::min_pos_sub_scalar(v, sub)
}
