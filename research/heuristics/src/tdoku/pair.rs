//! V16 as two V8 halves, for targets without 256-bit vectors (SSE-only x86, wasm
//! simd128, scalar). Same operations as the AVX2 type in `vec_x86.rs`.

use super::vecimpl::V8;
use super::A16;

#[derive(Clone, Copy)]
pub struct V16 {
    l: V8,
    h: V8,
}

impl V16 {
    #[inline(always)]
    pub fn load(a: &A16) -> Self {
        let lo: &super::A8 = unsafe { &*(a.0.as_ptr() as *const super::A8) };
        let hi: &super::A8 = unsafe { &*(a.0.as_ptr().add(8) as *const super::A8) };
        V16 { l: V8::load(lo), h: V8::load(hi) }
    }
    #[allow(dead_code)]
    #[inline(always)]
    pub fn to_array(self) -> [u16; 16] {
        let (a, b) = (self.l.to_array(), self.h.to_array());
        let mut o = [0u16; 16];
        o[..8].copy_from_slice(&a);
        o[8..].copy_from_slice(&b);
        o
    }
    #[inline(always)]
    pub fn from_halves(lo: V8, hi: V8) -> Self {
        V16 { l: lo, h: hi }
    }
    #[inline(always)]
    pub fn dup(x: V8) -> Self {
        V16 { l: x, h: x }
    }
    #[inline(always)]
    pub fn splat(v: u16) -> Self {
        Self::dup(V8::splat(v))
    }
    #[inline(always)]
    pub fn lo(self) -> V8 {
        self.l
    }
    #[inline(always)]
    pub fn hi(self) -> V8 {
        self.h
    }
    #[inline(always)]
    pub fn and(self, o: Self) -> Self {
        V16 { l: self.l.and(o.l), h: self.h.and(o.h) }
    }
    #[inline(always)]
    pub fn or(self, o: Self) -> Self {
        V16 { l: self.l.or(o.l), h: self.h.or(o.h) }
    }
    #[inline(always)]
    pub fn and_not(self, o: Self) -> Self {
        V16 { l: self.l.and_not(o.l), h: self.h.and_not(o.h) }
    }
    #[inline(always)]
    pub fn or3(x: Self, y: Self, z: Self) -> Self {
        x.or(y).or(z)
    }
    #[inline(always)]
    pub fn xor_or(x: Self, y: Self, z: Self) -> Self {
        V16 { l: x.l.xor(y.l).or(z.l), h: x.h.xor(y.h).or(z.h) }
    }
    #[inline(always)]
    pub fn and_or(x: Self, y: Self, z: Self) -> Self {
        x.and(y).or(z)
    }
    #[inline(always)]
    pub fn andnot_or(x: Self, y: Self, z: Self) -> Self {
        x.and_not(y).or(z)
    }
    #[inline(always)]
    pub fn intersects(self, o: Self) -> bool {
        !self.l.and(o.l).or(self.h.and(o.h)).is_zero()
    }
    #[inline(always)]
    pub fn subset_of(self, o: Self) -> bool {
        self.l.and_not(o.l).or(self.h.and_not(o.h)).is_zero()
    }
    #[inline(always)]
    pub fn cmpeq(self, o: Self) -> Self {
        V16 { l: self.l.cmpeq(o.l), h: self.h.cmpeq(o.h) }
    }
    #[inline(always)]
    pub fn nonzero_mask(self) -> Self {
        V16 { l: self.l.nonzero_mask(), h: self.h.nonzero_mask() }
    }
    #[inline(always)]
    pub fn any_lt(self, o: Self) -> bool {
        self.l.any_lt(o.l) | self.h.any_lt(o.h)
    }
    #[inline(always)]
    pub fn popcounts9(self) -> Self {
        V16 { l: self.l.popcounts9(), h: self.h.popcounts9() }
    }
    #[inline(always)]
    pub fn shuffle(self, c: Self) -> Self {
        V16 { l: self.l.shuffle(c.l), h: self.h.shuffle(c.h) }
    }
    #[inline(always)]
    pub fn rotate_rows(self) -> Self {
        V16 { l: self.l.rotate_rows(), h: self.h.rotate_rows() }
    }
    #[inline(always)]
    pub fn rotate_rows2(self) -> Self {
        V16 { l: self.l.rotate_rows2(), h: self.h.rotate_rows2() }
    }
    /// 64-bit rows q0..q3 become q1,q2,q3,q0.
    #[inline(always)]
    pub fn rotate_cols(self) -> Self {
        V16 { l: V8::hi_lo(self.l, self.h), h: V8::hi_lo(self.h, self.l) }
    }
    #[inline(always)]
    pub fn rotate_cols2(self) -> Self {
        V16 { l: self.h, h: self.l }
    }
    #[inline(always)]
    pub fn to_u64x4(self) -> [u64; 4] {
        let (a, b) = (self.l.to_u64x2(), self.h.to_u64x2());
        [a[0], a[1], b[0], b[1]]
    }
}
