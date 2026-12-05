//! Portable scalar implementation of the 8 x u16 vector, used where no SIMD is
//! available at compile time (wasm without simd128, x86-64 below SSSE3, other CPUs).
//! The 128-bit value is held as two u64 so the bitwise operations stay word-parallel.

use super::A8;

#[derive(Clone, Copy)]
pub struct V8(pub [u64; 2]);

const LANE_LO: u64 = 0x0001_0001_0001_0001;

impl V8 {
    #[inline(always)]
    pub fn load(a: &A8) -> Self {
        Self::from_array(a.0)
    }
    #[inline(always)]
    pub fn from_array(a: [u16; 8]) -> Self {
        let f = |i: usize| a[i] as u64 | (a[i + 1] as u64) << 16 | (a[i + 2] as u64) << 32 | (a[i + 3] as u64) << 48;
        V8([f(0), f(4)])
    }
    #[inline(always)]
    pub fn to_array(self) -> [u16; 8] {
        let mut o = [0u16; 8];
        for i in 0..8 {
            o[i] = (self.0[i / 4] >> (16 * (i % 4))) as u16;
        }
        o
    }
    #[inline(always)]
    pub fn zero() -> Self {
        V8([0, 0])
    }
    #[inline(always)]
    pub fn splat(v: u16) -> Self {
        let x = v as u64 * LANE_LO;
        V8([x, x])
    }
    #[inline(always)]
    pub fn and(self, o: Self) -> Self {
        V8([self.0[0] & o.0[0], self.0[1] & o.0[1]])
    }
    #[inline(always)]
    pub fn or(self, o: Self) -> Self {
        V8([self.0[0] | o.0[0], self.0[1] | o.0[1]])
    }
    #[inline(always)]
    pub fn xor(self, o: Self) -> Self {
        V8([self.0[0] ^ o.0[0], self.0[1] ^ o.0[1]])
    }
    #[inline(always)]
    pub fn and_not(self, o: Self) -> Self {
        V8([self.0[0] & !o.0[0], self.0[1] & !o.0[1]])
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
        self.0[0] | self.0[1] == 0
    }
    #[inline(always)]
    pub fn intersects(self, o: Self) -> bool {
        !self.and(o).is_zero()
    }
    #[allow(dead_code)]
    #[inline(always)]
    pub fn subset_of(self, o: Self) -> bool {
        self.and_not(o).is_zero()
    }
    #[inline(always)]
    fn map2(self, o: Self, f: impl Fn(u16, u16) -> u16) -> Self {
        let (a, b) = (self.to_array(), o.to_array());
        let mut r = [0u16; 8];
        for i in 0..8 {
            r[i] = f(a[i], b[i]);
        }
        Self::from_array(r)
    }
    #[inline(always)]
    pub fn cmpeq(self, o: Self) -> Self {
        self.map2(o, |a, b| if a == b { 0xffff } else { 0 })
    }
    #[inline(always)]
    pub fn nonzero_mask(self) -> Self {
        // lanes hold at most 9 bits here, so (x + 0x7fff) sets bit 15 iff x != 0
        let f = |x: u64| ((x + 0x7fff * LANE_LO) >> 15 & LANE_LO) * 0xffff;
        V8([f(self.0[0]), f(self.0[1])])
    }
    #[inline(always)]
    pub fn any_lt(self, o: Self) -> bool {
        let (a, b) = (self.to_array(), o.to_array());
        (0..8).any(|i| a[i] < b[i])
    }
    #[inline(always)]
    pub fn shuffle(self, ctrl: Self) -> Self {
        let (a, c) = (self.to_array(), ctrl.to_array());
        let mut r = [0u16; 8];
        for i in 0..8 {
            r[i] = if c[i] & 0x80 != 0 { 0 } else { a[((c[i] & 0xf) >> 1) as usize] };
        }
        Self::from_array(r)
    }
    #[inline(always)]
    pub fn popcounts9(self) -> Self {
        // SWAR popcount per 16-bit lane
        let f = |x: u64| {
            let x = x - (x >> 1 & 0x5555_5555_5555_5555);
            let x = (x & 0x3333_3333_3333_3333) + (x >> 2 & 0x3333_3333_3333_3333);
            let x = (x + (x >> 4)) & 0x0f0f_0f0f_0f0f_0f0f;
            (x + (x >> 8)) & 0x00ff_00ff_00ff_00ff
        };
        V8([f(self.0[0]), f(self.0[1])])
    }
    #[inline(always)]
    pub fn rotate_rows(self) -> Self {
        V8([self.0[0].rotate_right(16), self.0[1].rotate_right(16)])
    }
    #[inline(always)]
    pub fn rotate_rows2(self) -> Self {
        V8([self.0[0].rotate_right(32), self.0[1].rotate_right(32)])
    }
    #[inline(always)]
    pub fn rotate_cols(self) -> Self {
        V8([self.0[1], self.0[0]])
    }
    #[inline(always)]
    pub fn hi_lo(a: Self, b: Self) -> Self {
        V8([a.0[1], b.0[0]])
    }
    #[inline(always)]
    pub fn low_bit_per_lane(self) -> Self {
        self.map2(self, |a, _| a & a.wrapping_neg())
    }
    #[inline(always)]
    pub fn to_u64x2(self) -> [u64; 2] {
        self.0
    }
    #[inline(always)]
    pub fn from_u64x2(a: [u64; 2]) -> Self {
        V8(a)
    }
    #[inline(always)]
    pub fn popcount(self) -> u32 {
        self.0[0].count_ones() + self.0[1].count_ones()
    }
}

#[inline(always)]
pub fn clue_mask(p: &[u8; 81]) -> u128 {
    let mut m = 0u128;
    for i in 0..81 {
        m |= ((p[i].wrapping_sub(b'1') < 9) as u128) << i;
    }
    m
}

#[inline(always)]
pub fn min_pos_sub(v: [u16; 8], sub: u16) -> u32 {
    super::min_pos_sub_scalar(v, sub)
}
