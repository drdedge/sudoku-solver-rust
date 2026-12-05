//! Rust port of tdoku's `solver_dpll_triad_simd.cc`.
//!
//! Original: tdoku, Copyright (c) 2019, Tom Dillon. BSD 2-Clause License (reproduced in
//! `engine/LICENSE-tdoku`). Source: https://github.com/t-dillon/tdoku at commit
//! af426180dc53aef89b82868e7b3fdfcf42165654, files `src/solver_dpll_triad_simd.cc` and
//! `src/simd_vectors.h`. This file is a translation of that algorithm and its tables; the
//! representation, propagation order and branching heuristic are the original author's.
//!
//! Summary of the representation (see the original for the full commentary):
//! * Each box is a 4x4 matrix of 9-bit candidate sets held in 16 u16 lanes: a 3x3 block
//!   of cells plus a column of horizontal and a row of vertical *negative triads* (a
//!   negative triad bit is cleared once the digit is known to lie in that mini-row or
//!   mini-column).
//! * Each band (3 horizontal, 3 vertical) holds, per digit, which of the 6 possible
//!   arrangements of that digit across the band's mini-rows are still possible, as 6
//!   lanes of 9 bits, plus pending eliminations.
//! * Propagation passes elimination messages between boxes and bands (DPLL unit
//!   propagation over the triad encoding). Search branches on a band configuration.
//!
//! Differences from the original, all outside the algorithm:
//! * any byte other than '1'..='9' is a blank (the original requires '.');
//! * with `limit > 1` the first solution found is retained and returned (the original
//!   only returns a solution when `limit == 1` or when `limit` solutions exist);
//! * pencilmark input, enumeration callbacks and the generator are not ported;
//! * it reports `candidates_tried` in addition to tdoku's `num_guesses`.

#![allow(clippy::needless_range_loop)]

#[cfg(all(target_arch = "x86_64", target_feature = "ssse3"))]
#[path = "vec_x86.rs"]
mod vecimpl;
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
#[path = "vec_wasm.rs"]
mod vecimpl;
#[cfg(not(any(all(target_arch = "x86_64", target_feature = "ssse3"), all(target_arch = "wasm32", target_feature = "simd128"))))]
#[path = "vec_scalar.rs"]
mod vecimpl;

#[cfg(not(all(target_arch = "x86_64", target_feature = "avx2")))]
mod pair;
#[cfg(not(all(target_arch = "x86_64", target_feature = "avx2")))]
use pair::V16;
#[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
use vecimpl::V16;
use vecimpl::V8;

use sudoku_engine::{Solver, Stats};

/// Instrumentation (research/simd only): [box_restrict calls, early exits, loop iterations,
/// band_eliminate calls, early exits, clues, contradictions in box, puzzles]
pub static mut CNT: [u64; 12] = [0; 12];
#[inline(always)]
fn bump(i: usize) {
    #[cfg(feature = "tdcount")]
    unsafe {
        CNT[i] += 1;
    }
    let _ = i;
}

macro_rules! cnt {
    ($i:expr) => {
        #[cfg(feature = "tdcount")]
        unsafe {
            $crate::tdoku_instr::CNT[$i] += 1;
        }
    };
}

#[cfg(feature = "wave")]
pub mod wave;

/// Which vector backend this build of the port uses.
pub const BACKEND: &str = if cfg!(all(target_arch = "x86_64", target_feature = "avx512bitalg", target_feature = "avx512vl")) {
    "x86-64 AVX2 + AVX-512VL/BITALG"
} else if cfg!(all(target_arch = "x86_64", target_feature = "avx2")) {
    "x86-64 AVX2"
} else if cfg!(all(target_arch = "x86_64", target_feature = "ssse3")) {
    "x86-64 SSSE3/SSE4 (128-bit)"
} else if cfg!(all(target_arch = "wasm32", target_feature = "simd128")) {
    "wasm simd128"
} else {
    "scalar (u64 SWAR)"
};

#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub struct A8(pub [u16; 8]);
#[derive(Clone, Copy)]
#[repr(C, align(32))]
pub struct A16(pub [u16; 16]);

#[allow(dead_code)]
#[inline(always)]
fn min_pos_sub_scalar(v: [u16; 8], sub: u16) -> u32 {
    let (mut min, mut pos) = (0xffffu32, 0u32);
    for i in 0..8 {
        let x = v[i].wrapping_sub(sub) as u32;
        if x < min {
            min = x;
            pos = i as u32;
        }
    }
    pos << 16 | min
}

const K: u16 = 0x1ff;
const Z: u16 = 0xffff;
// pshufb control words addressing 16-bit lanes 0..7
const S0: u16 = 0x0100;
const S1: u16 = 0x0302;
const S2: u16 = 0x0504;
const S3: u16 = 0x0706;
const S4: u16 = 0x0908;
const S5: u16 = 0x0b0a;
const S6: u16 = 0x0d0c;
const S7: u16 = 0x0f0e;

const DIV3: [usize; 9] = [0, 0, 0, 1, 1, 1, 2, 2, 2];
const MOD3: [usize; 9] = [0, 1, 2, 0, 1, 2, 0, 1, 2];
const BOX_PEERS: [[[usize; 3]; 3]; 2] = [[[0, 1, 2], [3, 4, 5], [6, 7, 8]], [[0, 3, 6], [1, 4, 7], [2, 5, 8]]];

//   config       0       1       2       3       4       5
//    elem      0 1 2   0 1 2   0 1 2   0 1 2   0 1 2   0 1 2
//            +-------+-------+-------+-------+-------+-------+
//   peer0    | X . . | . X . | . . X | . . X | X . . | . X . |
//   peer1    | . X . | . . X | X . . | . X . | . . X | X . . |
//   peer2    | . . X | X . . | . X . | X . . | . X . | . . X |
//            +-------+-------+-------+-------+-------+-------+
const PEER_X_ELEM_TO_CONFIG_MASK: [[A8; 4]; 3] = [
    [A8([0, K, K, K, 0, K, 0, 0]), A8([K, 0, K, K, K, 0, 0, 0]), A8([K, K, 0, 0, K, K, 0, 0]), A8([0; 8])],
    [A8([K, K, 0, K, K, 0, 0, 0]), A8([0, K, K, 0, K, K, 0, 0]), A8([K, 0, K, K, 0, K, 0, 0]), A8([0; 8])],
    [A8([K, 0, K, 0, K, K, 0, 0]), A8([K, K, 0, K, 0, K, 0, 0]), A8([0, K, K, K, K, 0, 0, 0]), A8([0; 8])],
];
const SHIFT0: [A8; 3] = [A8([S4, S5, S6, S6, S4, S5, Z, Z]), A8([S5, S6, S4, S5, S6, S4, Z, Z]), A8([S6, S4, S5, S4, S5, S6, Z, Z])];
const SHIFT1: [A8; 3] = [A8([S5, S6, S4, S4, S5, S6, Z, Z]), A8([S6, S4, S5, S6, S4, S5, Z, Z]), A8([S4, S5, S6, S5, S6, S4, Z, Z])];
const SHIFT2: [A8; 3] = [A8([S6, S4, S5, S5, S6, S4, Z, Z]), A8([S4, S5, S6, S4, S5, S6, Z, Z]), A8([S5, S6, S4, S6, S4, S5, Z, Z])];

const fn pair16(t: &[A8; 3]) -> [A16; 9] {
    let mut out = [A16([0; 16]); 9];
    let mut i = 0;
    while i < 3 {
        let mut j = 0;
        while j < 3 {
            let mut k = 0;
            while k < 8 {
                out[i * 3 + j].0[k] = t[i].0[k];
                out[i * 3 + j].0[8 + k] = t[j].0[k];
                k += 1;
            }
            j += 1;
        }
        i += 1;
    }
    out
}
const SHIFT0_16: [A16; 9] = pair16(&SHIFT0);
const SHIFT1_16: [A16; 9] = pair16(&SHIFT1);
const SHIFT2_16: [A16; 9] = pair16(&SHIFT2);

const SHUFFLE_CONFIGS_TO_TRIADS: [A16; 2] = [
    A16([S0, S1, S2, Z, S2, S0, S1, Z, S1, S2, S0, Z, Z, Z, Z, Z]),
    A16([S4, S5, S3, Z, S5, S3, S4, Z, S3, S4, S5, Z, Z, Z, Z, Z]),
];
const POS_TRIADS_TO_CANDIDATES: [[A16; 2]; 2] = [
    // horizontal
    [
        A16([S0, S0, S0, S1, S1, S1, S1, S2, S2, S2, S2, S0, S3, S3, S3, S3]),
        A16([S0, S0, S0, S2, S1, S1, S1, S0, S2, S2, S2, S1, S3, S3, S3, S3]),
    ],
    // vertical
    [
        A16([S0, S1, S2, S3, S0, S1, S2, S3, S0, S1, S2, S3, S1, S2, S0, S3]),
        A16([S0, S1, S2, S3, S0, S1, S2, S3, S0, S1, S2, S3, S2, S0, S1, S3]),
    ],
];
const CELL3X3_MASK: A16 = A16([K, K, K, 0, K, K, K, 0, K, K, K, 0, 0, 0, 0, 0]);
const ROW_ROTATE_3X3_1: A16 = A16([S1, S2, S0, S3, S5, S6, S4, S7, S1, S2, S0, S3, S4, S5, S6, S7]);
const ROW_ROTATE_3X3_2: A16 = A16([S2, S0, S1, S3, S6, S4, S5, S7, S2, S0, S1, S3, S4, S5, S6, S7]);
const BOX_MINIMUMS: A16 = A16([1, 1, 1, 6, 1, 1, 1, 6, 1, 1, 1, 6, 6, 6, 6, 0]);
const HORIZONTAL_TRIADS_SHUFFLE: A16 = A16([Z, Z, Z, Z, S3, S7, Z, Z, Z, Z, Z, Z, Z, Z, S3, Z]);
const TRIADS_KALL: A8 = A8([0, 0, 0, K, 0, 0, 0, 0]);
const CONFIG_ROTATE: A8 = A8([S1, S2, S3, S4, S5, S0, Z, Z]);
const INIT_CONFIGS: A8 = A8([K, K, K, K, K, K, 0, 0]);

/// `CELL_ASSIGNMENT_ELIMS[digit][elem]`: what to clear in a box when `digit` is given in
/// cell `elem` (elem = row * 4 + col in the 4x4 box matrix).
const fn cell_assignment_eliminations() -> [[A16; 16]; 9] {
    let mut t = [[A16([0; 16]); 16]; 9];
    let mut value = 0;
    while value < 9 {
        let mut i = 0;
        while i < 11 {
            if i % 4 < 3 {
                let mut j = 0;
                while j < 15 {
                    if j == i {
                        t[value][i].0[j] = K ^ (1 << value);
                    } else if (j / 4 < 3 && j % 4 < 3) || j / 4 == i / 4 || j % 4 == i % 4 {
                        t[value][i].0[j] = 1 << value;
                    }
                    j += 1;
                }
            }
            i += 1;
        }
        value += 1;
    }
    t
}
static CELL_ASSIGNMENT_ELIMS: [[A16; 16]; 9] = cell_assignment_eliminations();

#[derive(Clone, Copy)]
struct BoxIndexing {
    box_i: u8,
    box_j: u8,
    bx: u8,
    elem_i: u8,
    elem_j: u8,
    elem: u8,
}
const fn box_indexing() -> [BoxIndexing; 81] {
    let mut t = [BoxIndexing { box_i: 0, box_j: 0, bx: 0, elem_i: 0, elem_j: 0, elem: 0 }; 81];
    let mut c = 0;
    while c < 81 {
        let (box_i, box_j) = (c / 27, (c % 9) / 3);
        let (elem_i, elem_j) = ((c / 9) % 3, c % 3);
        t[c] = BoxIndexing { box_i: box_i as u8, box_j: box_j as u8, bx: (box_i * 3 + box_j) as u8, elem_i: elem_i as u8, elem_j: elem_j as u8, elem: (elem_i * 4 + elem_j) as u8 };
        c += 1;
    }
    t
}
static BOX_INDEXING: [BoxIndexing; 81] = box_indexing();

#[derive(Clone, Copy)]
struct Band {
    configurations: V8,
    eliminations: V8,
}

#[derive(Clone, Copy)]
struct State {
    bands: [[Band; 3]; 2],
    boxen: [V16; 9],
}

impl State {
    #[inline(always)]
    fn new() -> Self {
        let band = Band { configurations: V8::load(&INIT_CONFIGS), eliminations: V8::zero() };
        State { bands: [[band; 3]; 2], boxen: [V16::splat(K); 9] }
    }
}

const NONE: u32 = u32::MAX;

/// Development counters (feature `count`): [band visits, band work, box visits, box work, box inner iterations, band assert iterations].



pub struct Tdoku {
    solution: State,
    limit: u32,
    num_solutions: u32,
    stats: Stats,
}

impl Default for Tdoku {
    fn default() -> Self {
        Self::new()
    }
}

/// Restrict the cell, mini-row and mini-column clauses of a box to the given candidates.
fn box_restrict<const FROM_VERTICAL: usize>(state: &mut State, box_idx: usize, candidates: V16) -> bool {
    let mut cells = state.boxen[box_idx];
    cnt!(2);
    // return immediately if there are no new eliminations
    if cells.subset_of(candidates) {
        return true;
    }
    cnt!(3);
    let mut eliminating = cells.and_not(candidates);
    let (box_i, box_j) = (DIV3[box_idx], MOD3[box_idx]);
    let mut h_elims = state.bands[0][box_i].eliminations;
    let mut v_elims = state.bands[1][box_j].eliminations;
    let box_minimums = V16::load(&BOX_MINIMUMS);
    loop {
        cnt!(4);
        // apply eliminations and check that no cell clause now violates its minimum
        cells = cells.and_not(eliminating);
        let counts = cells.popcounts9();
        if counts.any_lt(box_minimums) {
            return false;
        }
        // gather literals asserted by triggered cell clauses
        let triggered = counts.cmpeq(box_minimums);
        let mut all_assertions = cells.and(triggered);
        // and add literals asserted by triggered triad definition clauses
        gather_triad_clause_assertions(cells, V16::rotate_rows, &mut all_assertions);
        gather_triad_clause_assertions(cells, V16::rotate_cols, &mut all_assertions);
        // construct elimination messages for this box and for our band peers
        assertions_to_eliminations(all_assertions, box_i, box_j, &mut eliminating, &mut h_elims, &mut v_elims);
        if !eliminating.intersects(cells) {
            break;
        }
    }
    state.boxen[box_idx] = cells;
    state.bands[0][box_i].eliminations = h_elims;
    state.bands[1][box_j].eliminations = v_elims;
    // send elimination messages to horizontal and vertical peers. Prefer to send the first
    // of these messages to the peer whose orientation is opposite that of the inbound peer.
    if FROM_VERTICAL == 1 {
        band_eliminate::<0>(state, box_i, box_j) && band_eliminate::<1>(state, box_j, box_i)
    } else {
        band_eliminate::<1>(state, box_j, box_i) && band_eliminate::<0>(state, box_i, box_j)
    }
}

/// `assertions` holds zeros where nothing is asserted, a single candidate for asserted
/// cells, and 1 or 6 candidates for asserted negative triad literals.
#[inline(always)]
fn assertions_to_eliminations(assertions: V16, box_i: usize, box_j: usize, box_eliminations: &mut V16, h_band_eliminations: &mut V8, v_band_eliminations: &mut V8) {
    // update the self eliminations for new assertions in the box.
    let cell_assertions_only = assertions.and(V16::load(&CELL3X3_MASK));
    // broadcast assertions across the rows and columns in which they occur.
    let mut across_rows = cell_assertions_only;
    across_rows = across_rows.or(across_rows.rotate_rows());
    across_rows = across_rows.or(across_rows.rotate_rows2());
    let mut across_cols = cell_assertions_only;
    across_cols = across_cols.or(across_cols.rotate_cols());
    across_cols = across_cols.or(across_cols.rotate_cols2());
    // let the 3x3 submatrix have assertions occurring anywhere
    let mut new_box_eliminations = V16::or3(across_cols, across_cols.shuffle(V16::load(&ROW_ROTATE_3X3_1)), across_cols.shuffle(V16::load(&ROW_ROTATE_3X3_2)));
    // join 3x3 submatrix, row/col margins, and all elimination bits in asserted cells
    new_box_eliminations = V16::or3(new_box_eliminations, across_rows, cell_assertions_only.nonzero_mask());
    // then apply after clearing elimination bits for the asserted candidates.
    *box_eliminations = V16::xor_or(new_box_eliminations, cell_assertions_only, *box_eliminations);

    // asserted negative triads eliminate the corresponding positive triads in the band
    // (at shift 0); asserted positive literals imply shift-0 positive triads, so the
    // triads at shifts 1 and 2 are eliminated in the band.
    let hv_neg_triad_assertions = V16::from_halves(horizontal_triads(assertions), assertions.hi());
    let hv_pos_triad_assertions = V16::from_halves(horizontal_triads(new_box_eliminations), new_box_eliminations.hi());
    let k = box_j * 3 + box_i;
    let new_eliminations = V16::or3(
        hv_neg_triad_assertions.shuffle(V16::load(&SHIFT0_16[k])),
        hv_pos_triad_assertions.shuffle(V16::load(&SHIFT1_16[k])),
        hv_pos_triad_assertions.shuffle(V16::load(&SHIFT2_16[k])),
    );
    *h_band_eliminations = h_band_eliminations.or(new_eliminations.lo());
    *v_band_eliminations = v_band_eliminations.or(new_eliminations.hi());
}

/// Horizontal triad literals moved to lanes 4, 5, 6 of a V8 (vertical triads already sit
/// there in the high half of the box vector).
#[inline(always)]
fn horizontal_triads(cells: V16) -> V8 {
    let split = cells.shuffle(V16::load(&HORIZONTAL_TRIADS_SHUFFLE));
    split.lo().or(split.hi())
}

#[inline(always)]
fn gather_triad_clause_assertions(cells: V16, rotate: impl Fn(V16) -> V16, assertions: &mut V16) {
    // one_or_more / two_or_more: bits that occur 1+ / 2+ times across the 4 lanes of
    // each row (or column) of the box matrix.
    let mut one_or_more = cells;
    let mut rotated = rotate(cells);
    let mut two_or_more = one_or_more.and(rotated);
    one_or_more = one_or_more.or(rotated);
    rotated = rotate(rotated);
    two_or_more = V16::and_or(one_or_more, rotated, two_or_more);
    one_or_more = one_or_more.or(rotated);
    rotated = rotate(rotated);
    two_or_more = V16::and_or(one_or_more, rotated, two_or_more);
    // assert (in cells where they remain) candidates that occur only once in a row/col.
    *assertions = V16::andnot_or(cells, two_or_more, *assertions);
}

fn band_eliminate<const VERTICAL: usize>(state: &mut State, band_idx: usize, from_peer: usize) -> bool {
    let band = &mut state.bands[VERTICAL][band_idx];
    cnt!(0);
    if !band.configurations.intersects(band.eliminations) {
        return true;
    }
    cnt!(1);
    cnt!(5);
    let mut configurations = band.configurations.and_not(band.eliminations);

    let triads = configurations_to_positive_triads(configurations);
    let counts = triads.popcounts9();
    // a mini-row/col with exactly 3 positive triad candidates has them asserted
    let asserting = triads.and(counts.cmpeq(V16::splat(3)));
    let (lo, hi) = (asserting.lo(), asserting.hi());
    let (lo_r, hi_r) = (lo.rotate_cols(), hi.rotate_cols());
    configurations = configurations.and_not(V8::or3(lo_r.shuffle(V8::load(&SHIFT1[0])), lo_r.shuffle(V8::load(&SHIFT2[0])), lo.shuffle(V8::load(&SHIFT1[1]))));
    configurations = configurations.and_not(V8::or3(lo.shuffle(V8::load(&SHIFT2[1])), hi_r.shuffle(V8::load(&SHIFT1[2])), hi_r.shuffle(V8::load(&SHIFT2[2]))));
    band.configurations = configurations;
    let triads = configurations_to_positive_triads(configurations);

    // convert positive triads to box restriction messages and send to the three box
    // peers, in an order that returns to the inbound peer last.
    let peer = [MOD3[from_peer + 1], MOD3[from_peer + 2], from_peer];
    let box_peers = &BOX_PEERS[VERTICAL][band_idx];
    let peer_triads = [triads.lo(), triads.lo().rotate_cols(), triads.hi()];
    box_restrict::<VERTICAL>(state, box_peers[peer[0]], positive_triads_to_box_candidates(peer_triads[peer[0]], VERTICAL))
        && box_restrict::<VERTICAL>(state, box_peers[peer[1]], positive_triads_to_box_candidates(peer_triads[peer[1]], VERTICAL))
        && box_restrict::<VERTICAL>(state, box_peers[peer[2]], positive_triads_to_box_candidates(peer_triads[peer[2]], VERTICAL))
}

/// Band configurations to a 3x3 matrix of positive triad candidates (one row per peer).
#[inline(always)]
fn configurations_to_positive_triads(configurations: V8) -> V16 {
    let tmp = V16::dup(configurations);
    tmp.shuffle(V16::load(&SHUFFLE_CONFIGS_TO_TRIADS[0])).or(tmp.shuffle(V16::load(&SHUFFLE_CONFIGS_TO_TRIADS[1])))
}

/// Three positive triads (lanes 0,1,2) to a restriction mask for the corresponding box.
#[inline(always)]
fn positive_triads_to_box_candidates(triads: V8, orientation: usize) -> V16 {
    let tmp = V16::dup(triads.or(V8::load(&TRIADS_KALL)));
    tmp.shuffle(V16::load(&POS_TRIADS_TO_CANDIDATES[orientation][0])).or(tmp.shuffle(V16::load(&POS_TRIADS_TO_CANDIDATES[orientation][1])))
}

#[inline(always)]
fn choose_band_and_value_to_branch(state: &State) -> (u32, V8) {
    // the unfixed band with the fewest configurations across all values: an unfixed band
    // has count >= 10, a fixed one exactly 9.
    let counts = [
        state.bands[0][0].configurations.popcount() as u16,
        state.bands[0][1].configurations.popcount() as u16,
        state.bands[0][2].configurations.popcount() as u16,
        state.bands[1][0].configurations.popcount() as u16,
        state.bands[1][1].configurations.popcount() as u16,
        state.bands[1][2].configurations.popcount() as u16,
        0xffff,
        0xffff,
    ];
    let config_minpos = vecimpl::min_pos_sub(counts, 10);
    if config_minpos & 0xff00 == 0 {
        let best_band = config_minpos >> 16;
        let configurations = state.bands[DIV3[best_band as usize]][MOD3[best_band as usize]].configurations;
        // count, per digit, how many of the 6 configurations remain (saturating at 4)
        let shuffle_rotate = V8::load(&CONFIG_ROTATE);
        let mut one = configurations;
        let mut rotated = one.shuffle(shuffle_rotate); // 1
        let mut two = one.and(rotated);
        one = one.or(rotated);
        rotated = rotated.shuffle(shuffle_rotate); // 2
        let mut three = two.and(rotated);
        two = two.or(one.and(rotated));
        one = one.or(rotated);
        rotated = rotated.shuffle(shuffle_rotate); // 3
        let mut four = three.and(rotated);
        three = three.or(two.and(rotated));
        two = two.or(one.and(rotated));
        one = one.or(rotated);
        rotated = rotated.shuffle(shuffle_rotate); // 4
        four = four.or(three.and(rotated));
        three = three.or(two.and(rotated));
        two = two.or(one.and(rotated));
        one = one.or(rotated);
        rotated = rotated.shuffle(shuffle_rotate); // 5
        four = four.or(three.and(rotated));
        three = three.or(two.and(rotated));
        two = two.or(one.and(rotated));

        let only_two = two.and_not(three);
        if !only_two.is_zero() {
            return (best_band, only_two.low_bit_per_lane());
        }
        let only_three = three.and_not(four);
        if !only_three.is_zero() {
            return (best_band, only_three.low_bit_per_lane());
        }
        return (best_band, four.low_bit_per_lane());
    }
    (NONE, V8::zero())
}

/// Clear the lowest set bit of the 128-bit value.
#[inline(always)]
fn clear_low_bit(v: V8) -> V8 {
    let [lo, hi] = v.to_u64x2();
    if lo != 0 {
        V8::from_u64x2([lo & (lo - 1), hi])
    } else {
        V8::from_u64x2([0, hi & hi.wrapping_sub(1)])
    }
}

impl Tdoku {
    pub fn new() -> Self {
        Tdoku { solution: State::new(), limit: 1, num_solutions: 0, stats: Stats::default() }
    }

    fn branch_on_band_and_value<const VERTICAL: usize>(&mut self, band_idx: usize, value_mask: V8, state: &mut State) {
        // we enter with two or more possible configurations for this value
        let value_configurations = state.bands[VERTICAL][band_idx].configurations.and(value_mask);
        // assign the first configuration by eliminating the others
        self.stats.branch_nodes += 1;
        self.stats.candidates_tried += 1;
        let mut state_copy = *state;
        let assignment_elims = clear_low_bit(value_configurations);
        let b = &mut state_copy.bands[VERTICAL][band_idx];
        b.eliminations = b.eliminations.or(assignment_elims);
        if band_eliminate::<VERTICAL>(&mut state_copy, band_idx, 0) {
            self.count_solutions(&mut state_copy);
            if self.num_solutions == self.limit {
                return;
            }
        }
        // now negate the first configuration
        self.stats.candidates_tried += 1;
        let negation_elims = value_configurations.xor(assignment_elims);
        let b = &mut state.bands[VERTICAL][band_idx];
        b.eliminations = b.eliminations.or(negation_elims);
        if band_eliminate::<VERTICAL>(state, band_idx, 0) {
            self.count_solutions(state);
        }
    }

    #[inline(never)]
    fn count_solutions(&mut self, state: &mut State) {
        let (band, value_mask) = choose_band_and_value_to_branch(state);
        if band == NONE {
            self.num_solutions += 1;
            if self.num_solutions == 1 {
                self.solution = *state;
            }
        } else if band < 3 {
            self.branch_on_band_and_value::<0>(MOD3[band as usize], value_mask, state);
        } else {
            self.branch_on_band_and_value::<1>(MOD3[band as usize], value_mask, state);
        }
    }
}

#[inline(always)]
fn init_clue(digit: usize, state: &mut State, pos: usize) {
    let ix = &BOX_INDEXING[pos];
    let candidate = V8::splat(1 << digit);
    // perform eliminations for the clue in its own box, but don't propagate.
    let b = &mut state.boxen[ix.bx as usize];
    *b = b.and_not(V16::load(&CELL_ASSIGNMENT_ELIMS[digit][ix.elem as usize]));
    // merge band eliminations; we'll propagate after all clues are processed.
    let h = &mut state.bands[0][ix.box_i as usize];
    h.eliminations = V8::and_or(V8::load(&PEER_X_ELEM_TO_CONFIG_MASK[ix.box_j as usize][ix.elem_i as usize]), candidate, h.eliminations);
    let v = &mut state.bands[1][ix.box_j as usize];
    v.eliminations = V8::and_or(V8::load(&PEER_X_ELEM_TO_CONFIG_MASK[ix.box_i as usize][ix.elem_j as usize]), candidate, v.eliminations);
}

#[inline(never)]
fn init_vanilla_by_band(input: &[u8; 81], state: &mut State) -> bool {
    init_clues_only(input, state);
    init_cascade(state)
}
#[inline(never)]
fn init_clues_only(input: &[u8; 81], state: &mut State) {
    let mut clues = vecimpl::clue_mask(input);
    while clues != 0 {
        let pos = clues.trailing_zeros() as usize;
        bump(6);
        init_clue((input[pos] - b'1') as usize, state, pos);
        clues &= clues - 1;
    }
}
#[inline(never)]
fn init_cascade(state: &mut State) -> bool {
    band_eliminate::<0>(state, 0, 1)
        && band_eliminate::<1>(state, 0, 1)
        && band_eliminate::<0>(state, 1, 2)
        && band_eliminate::<1>(state, 1, 2)
        && band_eliminate::<0>(state, 2, 0)
        && band_eliminate::<1>(state, 2, 0)
}
#[allow(dead_code)]
fn init_vanilla_by_band_orig(input: &[u8; 81], state: &mut State) -> bool {
    let mut clues = vecimpl::clue_mask(input);
    while clues != 0 {
        let pos = clues.trailing_zeros() as usize;
        init_clue((input[pos] - b'1') as usize, state, pos);
        clues &= clues - 1;
    }
    band_eliminate::<0>(state, 0, 1)
        && band_eliminate::<1>(state, 0, 1)
        && band_eliminate::<0>(state, 1, 2)
        && band_eliminate::<1>(state, 1, 2)
        && band_eliminate::<0>(state, 2, 0)
        && band_eliminate::<1>(state, 2, 0)
}

#[inline(never)]
fn extract_solution(state: &State, solution: &mut [u8; 81]) {
    for box_idx in 0..9 {
        let rows = state.boxen[box_idx].to_u64x4();
        let base = DIV3[box_idx] * 27 + MOD3[box_idx] * 3;
        for r in 0..3 {
            let m = rows[r];
            solution[base + r * 9] = b'1' + (m as u16).trailing_zeros() as u8;
            solution[base + r * 9 + 1] = b'1' + ((m >> 16) as u16).trailing_zeros() as u8;
            solution[base + r * 9 + 2] = b'1' + ((m >> 32) as u16).trailing_zeros() as u8;
        }
    }
}

impl Solver for Tdoku {
    fn name(&self) -> &'static str {
        "tdoku_instr"
    }

    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        self.limit = limit;
        self.num_solutions = 0;
        let mut state = State::new();
        if init_vanilla_by_band(puzzle, &mut state) {
            self.count_solutions(&mut state);
            if self.num_solutions > 0 {
                extract_solution(&self.solution, solution);
            }
        }
        self.num_solutions
    }

    fn stats(&self) -> Stats {
        self.stats
    }
    fn reset_stats(&mut self) {
        self.stats = Stats::default();
    }
}

// ---------------------------------------------------------------------------------------
// research/simd: state injection. Build the propagation state from per-digit candidate
// bitboards (the front end's fixpoint) instead of from clues, so that a handed-off puzzle
// does not pay for the initial cascade a second time.
// boards[d][band] = 27-bit word, bit 9*row_in_band + column, of the cells where digit d is
// still a candidate.
// ---------------------------------------------------------------------------------------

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

/// Band position (0..27) -> (box column, lane in the 4x4 box matrix).
const fn pos_lane() -> [(u8, u8); 27] {
    let mut t = [(0u8, 0u8); 27];
    let mut pos = 0;
    while pos < 27 {
        let (r, col) = (pos / 9, pos % 9);
        t[pos] = ((col / 3) as u8, (r * 4 + col % 3) as u8);
        pos += 1;
    }
    t
}
static POS_LANE: [(u8, u8); 27] = pos_lane();

#[inline(always)]
fn shrink27(w: u32) -> usize {
    unsafe { core::arch::x86_64::_pext_u32(w | (w >> 1) | (w >> 2), 0o111_111_111) as usize }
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

/// (source index in the 32-lane band row, i.e. 9*row + column) for the 9 cells of box column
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

#[inline(never)]
fn inject(b: &[[u32; 4]; 12], state: &mut State, direct: bool) -> bool {
    use core::arch::x86_64::*;
    // 1. band configurations from mini-row / mini-column occupancy
    let mut vacc = [0u64; 3];
    for band in 0..3 {
        let mut acc = 0u64;
        for d in 0..9 {
            let w = b[d][band];
            // shrink bit = 3*row + box = 3*elem + peer
            acc |= SPREAD6[CFG_BY_ELEM[shrink27(w)] as usize] << d;
        }
        state.bands[0][band].configurations = fields_to_configs(acc);
    }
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
    // 2. cell candidates: transpose 9 x 27 bits into 27 x 9-bit lanes per band, then gather
    //    each box's 9 cells into its 4x4 matrix (triad lanes start unrestricted)
    unsafe {
        let lane_bit = _mm256_setr_epi16(1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, i16::MIN);
        let triads_k = V16::load(&A16([0, 0, 0, K, 0, 0, 0, K, 0, 0, 0, K, K, K, K, K]));
        for band in 0..3 {
            let (mut lo, mut hi) = (_mm256_setzero_si256(), _mm256_setzero_si256());
            for d in 0..9 {
                let w = b[d][band];
                let dv = _mm256_set1_epi16(1 << d);
                let l = _mm256_cmpeq_epi16(_mm256_and_si256(_mm256_set1_epi16(w as i16), lane_bit), lane_bit);
                let h = _mm256_cmpeq_epi16(_mm256_and_si256(_mm256_set1_epi16((w >> 16) as i16), lane_bit), lane_bit);
                lo = _mm256_or_si256(lo, _mm256_and_si256(l, dv));
                hi = _mm256_or_si256(hi, _mm256_and_si256(h, dv));
            }
            let mut row = [0u16; 32];
            _mm256_storeu_si256(row.as_mut_ptr() as *mut __m256i, lo);
            _mm256_storeu_si256(row.as_mut_ptr().add(16) as *mut __m256i, hi);
            for bj in 0..3 {
                let g = &BOX_GATHER[bj];
                let mut a = A16([0; 16]);
                for i in 0..16 {
                    a.0[i] = row[g[i] as usize];
                }
                let bxi = band * 3 + bj;
                let cand = V16::load(&a)
                    .or(triads_k)
                    .and(positive_triads_to_box_candidates(peer(ht[band], bj), 0))
                    .and(positive_triads_to_box_candidates(peer(vt[bj], band), 1));
                if direct {
                    state.boxen[bxi] = cand;
                } else if !box_restrict::<0>(state, bxi, cand) {
                    return false;
                }
            }
        }
    }
    true
}

impl Tdoku {
    /// As `solve`, but starting from candidate bitboards. `direct = false` passes every box
    /// through `box_restrict` (tdoku's own logic re-derives and propagates everything);
    /// `direct = true` installs the boxes as given and relies on the boards being a fixpoint
    /// of singles + locked candidates.
    pub fn solve_boards(&mut self, b: &[[u32; 4]; 12], direct: bool, limit: u32, solution: &mut [u8; 81]) -> u32 {
        self.limit = limit;
        self.num_solutions = 0;
        let mut state = State::new();
        if inject(b, &mut state, direct) {
            self.count_solutions(&mut state);
            if self.num_solutions > 0 {
                extract_solution(&self.solution, solution);
            }
        }
        self.num_solutions
    }
}
