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

pub(super) fn inject(b: &Boards, state: &mut State) {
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
