//! State injection: build the triad search state from per-digit candidate bitboards (the
//! fixpoint of the front end, `crate::apex::front`) instead of from clues, so that a puzzle
//! handed over to the search does not pay for the initial propagation a second time.
//!
//! `boards[d][band]` = 27-bit word, bit `9 * row_in_band + column`, of the cells where digit
//! `d` is still a candidate. The boards must be a fixpoint of naked/hidden singles and
//! locked candidates (what the front end's `Stuck` outcome guarantees): the boxes are
//! installed as given, intersected with what the band configurations allow, and nothing is
//! propagated here.

use super::{configurations_to_positive_triads, positive_triads_to_box_candidates, State, A16, A8, K, PEER_X_ELEM_TO_CONFIG_MASK, V16, V8};

/// Per-digit candidate boards: 9 digit lanes of `[band0, band1, band2, 0]` (lanes 9..12 are
/// padding so that the front end can store whole registers).
pub type Boards = [[u32; 4]; 12];

/// CONFIG_ELEMS[config][peer] = the element (mini-row / mini-column index) holding the digit.
const fn config_elems() -> [[usize; 3]; 6] {
    let mut t = [[0usize; 3]; 6];
    let mut c = 0;
    while c < 6 {
        let mut p = 0;
        while p < 3 {
            let mut e = 0;
            while e < 3 {
                if PEER_X_ELEM_TO_CONFIG_MASK[p][e].0[c] == 0 {
                    t[c][p] = e;
                }
                e += 1;
            }
            p += 1;
        }
        c += 1;
    }
    t
}
const CONFIG_ELEMS: [[usize; 3]; 6] = config_elems();

/// Configurations (6-bit mask) compatible with a 9-bit occupancy; `by_elem` selects the bit
/// order: false -> bit 3*peer + elem, true -> bit 3*elem + peer.
const fn configs_of_occ(by_elem: bool) -> [u8; 512] {
    let mut t = [0u8; 512];
    let mut occ = 0;
    while occ < 512 {
        let mut c = 0;
        while c < 6 {
            let mut ok = true;
            let mut p = 0;
            while p < 3 {
                let e = CONFIG_ELEMS[c][p];
                let bit = if by_elem { 3 * e + p } else { 3 * p + e };
                if occ >> bit & 1 == 0 {
                    ok = false;
                }
                p += 1;
            }
            if ok {
                t[occ] |= 1 << c;
            }
            c += 1;
        }
        occ += 1;
    }
    t
}
static CFG_BY_ELEM: [u8; 512] = configs_of_occ(true);
static CFG_BY_PEER: [u8; 512] = configs_of_occ(false);

/// 27-bit band word -> 9-bit mini-row occupancy (bit 3*row + box).
#[inline(always)]
fn shrink27(w: u32) -> usize {
    let o = w | (w >> 1) | (w >> 2);
    #[cfg(all(target_arch = "x86_64", target_feature = "bmi2"))]
    unsafe {
        core::arch::x86_64::_pext_u32(o, 0o111_111_111) as usize
    }
    #[cfg(not(all(target_arch = "x86_64", target_feature = "bmi2")))]
    {
        // per row: bits 0, 3, 6 -> 0, 1, 2
        let g = |r: u32| (r | (r >> 2) | (r >> 4)) & 7;
        (g(o & 0o111) | g((o >> 9) & 0o111) << 3 | g((o >> 18) & 0o111) << 6) as usize
    }
}

/// SPREAD6[m]: for a 6-bit configuration mask, bit 9*c set for every configuration c in m,
/// so that `SPREAD6[m] << d` accumulates digit d into six 9-bit fields at once.
const fn spread6() -> [u64; 64] {
    let mut t = [0u64; 64];
    let mut m = 0;
    while m < 64 {
        let mut c = 0;
        while c < 6 {
            if m >> c & 1 == 1 {
                t[m] |= 1 << (9 * c);
            }
            c += 1;
        }
        m += 1;
    }
    t
}
static SPREAD6: [u64; 64] = spread6();

#[inline(always)]
fn fields_to_configs(acc: u64) -> V8 {
    let f = |c: usize| (acc >> (9 * c)) as u16 & K;
    V8::load(&A8([f(0), f(1), f(2), f(3), f(4), f(5), 0, 0]))
}

/// Source index in the 32-lane band row (9*row + column) for the 9 cells of box column
/// `bj`, in 4x4 lane order; lanes that are not cells read index 31 (always zero).
const fn box_gather() -> [[u8; 16]; 3] {
    let mut t = [[31u8; 16]; 3];
    let mut bj = 0;
    while bj < 3 {
        let mut r = 0;
        while r < 3 {
            let mut c = 0;
            while c < 3 {
                t[bj][r * 4 + c] = (r * 9 + bj * 3 + c) as u8;
                c += 1;
            }
            r += 1;
        }
        bj += 1;
    }
    t
}
static BOX_GATHER: [[u8; 16]; 3] = box_gather();

static LANE_BIT: A16 = A16([1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768]);
static TRIADS_K: A16 = A16([0, 0, 0, K, 0, 0, 0, K, 0, 0, 0, K, K, K, K, K]);

/// The injection used by the search: the AVX2 version where the build has AVX2, the
/// portable one (`inject_ref`) elsewhere. Both write the same state (test `inject_matches_ref`).
#[inline(always)]
pub(super) fn inject(b: &Boards, state: &mut State) {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
    unsafe {
        avx2::inject(b, state)
    }
    #[cfg(not(all(target_arch = "x86_64", target_feature = "avx2")))]
    inject_ref(b, state)
}

/// Portable injection: band configurations from per-digit occupancy tables, cell candidates
/// by a lane transpose and a scalar gather (about 1,450 instructions on x86-64 AVX2).
pub(super) fn inject_ref(b: &Boards, state: &mut State) {
    // 1. band configurations from mini-row / mini-column occupancy
    for band in 0..3 {
        let mut acc = 0u64;
        for d in 0..9 {
            // shrink bit = 3*row + box = 3*elem + peer
            acc |= SPREAD6[CFG_BY_ELEM[shrink27(b[d][band])] as usize] << d;
        }
        state.bands[0][band].configurations = fields_to_configs(acc);
    }
    let mut vacc = [0u64; 3];
    for d in 0..9 {
        let c = |band: usize| {
            let w = b[d][band];
            (w | (w >> 9) | (w >> 18)) & 0x1ff
        };
        let (c0, c1, c2) = (c(0), c(1), c(2));
        for stack in 0..3 {
            let sh = 3 * stack;
            // bit = 3*band + column = 3*peer + elem
            let occ = (c0 >> sh & 7) | (c1 >> sh & 7) << 3 | (c2 >> sh & 7) << 6;
            vacc[stack] |= SPREAD6[CFG_BY_PEER[occ as usize] as usize] << d;
        }
    }
    for stack in 0..3 {
        state.bands[1][stack].configurations = fields_to_configs(vacc[stack]);
    }
    let ht = [
        configurations_to_positive_triads(state.bands[0][0].configurations),
        configurations_to_positive_triads(state.bands[0][1].configurations),
        configurations_to_positive_triads(state.bands[0][2].configurations),
    ];
    let vt = [
        configurations_to_positive_triads(state.bands[1][0].configurations),
        configurations_to_positive_triads(state.bands[1][1].configurations),
        configurations_to_positive_triads(state.bands[1][2].configurations),
    ];
    let peer = |t: V16, p: usize| match p {
        0 => t.lo(),
        1 => t.lo().rotate_cols(),
        _ => t.hi(),
    };
    // 2. cell candidates: transpose 9 x 27 bits into 27 9-bit lanes per band, then gather
    //    each box's 9 cells into its 4x4 matrix (triad lanes start unrestricted)
    let lane_bit = V16::load(&LANE_BIT);
    let triads_k = V16::load(&TRIADS_K);
    for band in 0..3 {
        let (mut lo, mut hi) = (V16::splat(0), V16::splat(0));
        for d in 0..9 {
            let w = b[d][band];
            let dv = V16::splat(1 << d);
            lo = V16::and_or(V16::splat(w as u16).and(lane_bit).cmpeq(lane_bit), dv, lo);
            hi = V16::and_or(V16::splat((w >> 16) as u16).and(lane_bit).cmpeq(lane_bit), dv, hi);
        }
        let (lo, hi) = (lo.to_array(), hi.to_array());
        let mut row = [0u16; 32];
        row[..16].copy_from_slice(&lo);
        row[16..].copy_from_slice(&hi);
        for bj in 0..3 {
            let g = &BOX_GATHER[bj];
            let mut a = A16([0; 16]);
            for i in 0..16 {
                a.0[i] = row[g[i] as usize];
            }
            state.boxen[band * 3 + bj] = V16::load(&a)
                .or(triads_k)
                .and(positive_triads_to_box_candidates(peer(ht[band], bj), 0))
                .and(positive_triads_to_box_candidates(peer(vt[bj], band), 1));
        }
    }
}

/// AVX2 injection (about a third of `inject_ref`'s instructions). Cell candidates first: per
/// band, each digit's 27-bit word is spread to 32 byte lanes (one per cell, a byte-select
/// shuffle and a bit test), digits 0-7 accumulate as bits of the byte and digit 8 in a second
/// vector; interleaving the two gives 16-bit cell masks in band-row order, which two or three
/// byte shuffles per box move into tdoku's 4x4 box matrix. The band configurations then come
/// from the boxes: a configuration of a digit survives iff each of its three mini-rows
/// (mini-columns) holds a candidate of the digit, i.e. the AND over the three peers of the
/// mini-row (mini-column) unions, picked out by one byte shuffle per peer. Same state as
/// `inject_ref`, bit for bit.
#[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
mod avx2 {
    use super::super::{configurations_to_positive_triads, positive_triads_to_box_candidates, State, V16, V8};
    use super::{Boards, CONFIG_ELEMS, TRIADS_K};
    use core::arch::x86_64::*;

    #[repr(C, align(32))]
    struct B32([u8; 32]);
    #[repr(C, align(16))]
    struct B16([u8; 16]);

    const fn byte_sel() -> B32 {
        let mut t = [0u8; 32];
        let mut l = 0;
        while l < 32 {
            t[l] = (l >> 3) as u8;
            l += 1;
        }
        B32(t)
    }
    const fn bit_sel() -> B32 {
        let mut t = [0u8; 32];
        let mut l = 0;
        while l < 32 {
            t[l] = 1 << (l & 7);
            l += 1;
        }
        B32(t)
    }
    static BYTE_SEL: B32 = byte_sel();
    static BIT_SEL: B32 = bit_sel();

    /// After `unpack{lo,hi}_epi8(A, B)`: X = [cells 0-7 | cells 16-23], Y = [cells 8-15 |
    /// cells 24-31] as 16-bit words; S = X with its halves swapped ([16-23 | 0-7]).
    /// BOX_SHUF[bj][src] (src 0 = X, 1 = Y, 2 = S): pshufb control that moves the source's
    /// words into the lanes 4r+c of box column bj (cell 9r+3bj+c), zero elsewhere.
    const fn box_shuf() -> [[B32; 3]; 3] {
        let mut t = [[B32([0x80; 32]), B32([0x80; 32]), B32([0x80; 32])], [B32([0x80; 32]), B32([0x80; 32]), B32([0x80; 32])], [B32([0x80; 32]), B32([0x80; 32]), B32([0x80; 32])]];
        let mut bj = 0;
        while bj < 3 {
            let mut r = 0;
            while r < 3 {
                let mut c = 0;
                while c < 3 {
                    let cell = 9 * r + 3 * bj + c;
                    let lane = 4 * r + c; // destination word
                    let half = lane / 8; // 128-bit half of the destination
                    // which 8-cell block, and where it sits: X = [P0|P2], Y = [P1|P3], S = [P2|P0]
                    let blk = cell / 8;
                    let src = if half == 0 {
                        match blk {
                            0 => 0,
                            1 => 1,
                            _ => 2,
                        }
                    } else {
                        match blk {
                            2 => 0,
                            3 => 1,
                            _ => 2, // P0 in S's high half (not needed by any box)
                        }
                    };
                    let w = cell % 8; // word inside the 128-bit block
                    let dst = 2 * lane;
                    t[bj][src].0[dst] = (2 * w) as u8;
                    t[bj][src].0[dst + 1] = (2 * w + 1) as u8;
                    c += 1;
                }
                r += 1;
            }
            bj += 1;
        }
        t
    }
    static BOX_SHUF: [[B32; 3]; 3] = box_shuf();

    /// Row unions: m = [row0 row0 row2 row2 row1 row1 row1 row1] (words); GH[p] picks, for
    /// configuration c, the row CONFIG_ELEMS[c][p]. Column unions: u = [col0 col1 col2 ...];
    /// GV[p] picks column CONFIG_ELEMS[c][p]. Lanes 6, 7 read zero.
    const fn gsel(vertical: bool) -> [B16; 3] {
        let mut t = [B16([0x80; 16]), B16([0x80; 16]), B16([0x80; 16])];
        let mut p = 0;
        while p < 3 {
            let mut c = 0;
            while c < 6 {
                let e = CONFIG_ELEMS[c][p];
                let w = if vertical {
                    e
                } else {
                    match e {
                        0 => 0,
                        1 => 4,
                        _ => 2,
                    }
                };
                t[p].0[2 * c] = (2 * w) as u8;
                t[p].0[2 * c + 1] = (2 * w + 1) as u8;
                c += 1;
            }
            p += 1;
        }
        t
    }
    static GH: [B16; 3] = gsel(false);
    static GV: [B16; 3] = gsel(true);

    #[inline(always)]
    unsafe fn ld(t: &B32) -> __m256i {
        _mm256_load_si256(t.0.as_ptr() as *const __m256i)
    }
    #[inline(always)]
    unsafe fn ld16(t: &B16) -> __m128i {
        _mm_load_si128(t.0.as_ptr() as *const __m128i)
    }

    #[inline(always)]
    pub(super) unsafe fn inject(b: &Boards, state: &mut State) {
        let byte_sel = ld(&BYTE_SEL);
        let bit_sel = ld(&BIT_SEL);
        let one = _mm256_set1_epi8(1);
        // 1. cell candidates of the 9 boxes (no triad lanes yet)
        let mut cells = [_mm256_setzero_si256(); 9];
        for band in 0..3 {
            let mut a = _mm256_setzero_si256();
            for d in 0..8 {
                let w = _mm256_set1_epi32(b[d][band] as i32);
                let t = _mm256_and_si256(_mm256_shuffle_epi8(w, byte_sel), bit_sel);
                let hit = _mm256_cmpeq_epi8(t, bit_sel);
                a = _mm256_or_si256(a, _mm256_and_si256(hit, _mm256_set1_epi8(1 << d)));
            }
            let w = _mm256_set1_epi32(b[8][band] as i32);
            let t = _mm256_and_si256(_mm256_shuffle_epi8(w, byte_sel), bit_sel);
            let h = _mm256_and_si256(_mm256_cmpeq_epi8(t, bit_sel), one);
            let x = _mm256_unpacklo_epi8(a, h);
            let y = _mm256_unpackhi_epi8(a, h);
            let s = _mm256_permute4x64_epi64(x, 0b01_00_11_10);
            for bj in 0..3 {
                let sh = &BOX_SHUF[bj];
                let mut v = _mm256_or_si256(_mm256_shuffle_epi8(x, ld(&sh[0])), _mm256_shuffle_epi8(y, ld(&sh[1])));
                if bj == 2 {
                    v = _mm256_or_si256(v, _mm256_shuffle_epi8(s, ld(&sh[2])));
                }
                cells[band * 3 + bj] = v;
            }
        }
        // 2. mini-row and mini-column unions per box
        let mut rows = [_mm_setzero_si128(); 9];
        let mut cols = [_mm_setzero_si128(); 9];
        for k in 0..9 {
            let x = V16(cells[k]);
            let y = x.or(x.rotate_rows());
            let z = y.or(y.rotate_rows2());
            rows[k] = _mm_blend_epi16(z.lo().0, z.hi().0, 0b0000_1100);
            let t = _mm_or_si128(x.lo().0, x.hi().0);
            cols[k] = _mm_or_si128(t, _mm_srli_si128(t, 8));
        }
        // 3. band configurations
        let (gh, gv) = ([ld16(&GH[0]), ld16(&GH[1]), ld16(&GH[2])], [ld16(&GV[0]), ld16(&GV[1]), ld16(&GV[2])]);
        for i in 0..3 {
            let h = _mm_and_si128(_mm_and_si128(_mm_shuffle_epi8(rows[3 * i], gh[0]), _mm_shuffle_epi8(rows[3 * i + 1], gh[1])), _mm_shuffle_epi8(rows[3 * i + 2], gh[2]));
            state.bands[0][i].configurations = V8(h);
            let v = _mm_and_si128(_mm_and_si128(_mm_shuffle_epi8(cols[i], gv[0]), _mm_shuffle_epi8(cols[3 + i], gv[1])), _mm_shuffle_epi8(cols[6 + i], gv[2]));
            state.bands[1][i].configurations = V8(v);
        }
        // 4. boxes: cells plus unrestricted triad lanes, restricted by both bands' triads
        let ht = [
            configurations_to_positive_triads(state.bands[0][0].configurations),
            configurations_to_positive_triads(state.bands[0][1].configurations),
            configurations_to_positive_triads(state.bands[0][2].configurations),
        ];
        let vt = [
            configurations_to_positive_triads(state.bands[1][0].configurations),
            configurations_to_positive_triads(state.bands[1][1].configurations),
            configurations_to_positive_triads(state.bands[1][2].configurations),
        ];
        let peer = |t: V16, p: usize| match p {
            0 => t.lo(),
            1 => t.lo().rotate_cols(),
            _ => t.hi(),
        };
        let triads_k = V16::load(&TRIADS_K);
        for band in 0..3 {
            for bj in 0..3 {
                state.boxen[band * 3 + bj] = V16(cells[band * 3 + bj])
                    .or(triads_k)
                    .and(positive_triads_to_box_candidates(peer(ht[band], bj), 0))
                    .and(positive_triads_to_box_candidates(peer(vt[bj], band), 1));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(s: &State) -> [u8; core::mem::size_of::<State>()] {
        unsafe { core::mem::transmute_copy(s) }
    }

    /// The build's injection writes the same state as the portable one, on random boards
    /// (any bits, not only fixpoints) and on sparse ones.
    #[test]
    fn inject_matches_ref() {
        let mut x = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        for i in 0..20_000 {
            let mut b: Boards = [[0; 4]; 12];
            for d in 0..12 {
                for band in 0..4 {
                    let mut w = next() as u32;
                    // sparser boards in some rounds, so that configurations die
                    if i % 3 == 1 {
                        w &= next() as u32;
                    }
                    if i % 3 == 2 {
                        w &= (next() as u32) & (next() as u32);
                    }
                    b[d][band] = w;
                }
            }
            let (mut s1, mut s2) = (State::new(), State::new());
            inject(&b, &mut s1);
            inject_ref(&b, &mut s2);
            assert!(bytes(&s1) == bytes(&s2), "state differs on round {i}");
        }
    }
}
