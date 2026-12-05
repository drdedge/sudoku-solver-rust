//! Band-level template elimination, run once at the root of the triad search.
//!
//! A *template* of a digit is one placement of it in all 81 cells: one row permutation per
//! horizontal band (which mini-row of each box holds the digit) and one column permutation
//! per stack. A band configuration (tdoku's term for the row or column permutation of a digit
//! in a band) that lies on no template whose cells are all still candidates can never be part
//! of a solution, yet tdoku's propagation, which looks at one band and one box at a time,
//! does not always see it. This pass removes every such configuration, for every digit, and
//! repeats until nothing more is removed; then the ordinary propagation runs on the result.
//!
//! The test per digit: fix the three row permutations (one per horizontal band); the three
//! stacks are then independent, and the column permutations of stack j that fit are the AND
//! of three 6-bit sets, one per box of the stack. Enumerating the at most 6^3 = 216 row
//! triples gives the live row permutations and the live column permutations; every other
//! configuration of the digit is eliminated. Digits whose band network is a star (fewer than
//! two undecided horizontal bands or fewer than two undecided vertical bands) are skipped:
//! there tdoku's propagation is already complete.
//!
//! Origin: our own code (research/combinatorics idea 1, band-level form; root-only use and
//! measurements by the round-2 literature scout, `research/equivalents/REPORT.md`). Scalar on
//! purpose, so that the wasm build runs the same code.

use super::{band_eliminate, State, A8, V8};

/// Row (or column) permutations in this file's numbering.
const PERM: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
/// tdoku's configuration numbering: element of configuration c in peer box p.
const ELEM: [[usize; 3]; 6] = [[0, 1, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0], [0, 2, 1], [1, 0, 2]];

/// R3[i][box mask] (box in band i, mask bit 3 * minirow + minicol): byte a = column
/// permutations q (6 bits) with a candidate at (minirow a, minicol q(i)).
const fn r3() -> [[u32; 512]; 3] {
    let mut t = [[0u32; 512]; 3];
    let mut i = 0;
    while i < 3 {
        let mut m = 0;
        while m < 512 {
            let mut a = 0;
            while a < 3 {
                let bits = m >> (3 * a) & 7;
                let mut set = 0u32;
                let mut q = 0;
                while q < 6 {
                    if bits >> PERM[q][i] & 1 != 0 {
                        set |= 1 << q;
                    }
                    q += 1;
                }
                t[i][m] |= set << (8 * a);
                a += 1;
            }
            m += 1;
        }
        i += 1;
    }
    t
}
static R3: [[u32; 512]; 3] = r3();

/// DEAD_CFG[set of live permutations, this file's numbering] = dead configurations, tdoku's numbering.
const fn dead_cfg() -> [u8; 64] {
    let mut t = [0u8; 64];
    let mut alive = 0;
    while alive < 64 {
        let mut c = 0;
        while c < 6 {
            let mut k = 0;
            while k < 6 {
                if PERM[k][0] == ELEM[c][0] && PERM[k][1] == ELEM[c][1] && PERM[k][2] == ELEM[c][2] && alive >> k & 1 == 0 {
                    t[alive] |= 1 << c;
                }
                k += 1;
            }
            c += 1;
        }
        alive += 1;
    }
    t
}
static DEAD_CFG: [u8; 64] = dead_cfg();

#[inline(always)]
fn has_zero_byte(w: u32) -> bool {
    w.wrapping_sub(0x0001_0101) & !w & 0x0080_8080 != 0
}

/// For one band: the packed compatibility word of each of the 6 row permutations (byte j =
/// column permutations of stack j compatible with the permutation in box j) and a mask with
/// bit 4p set if permutation p has no candidate in some box.
#[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
#[inline(always)]
fn band_perms(r: [u32; 3], out: &mut [u32; 8]) -> u32 {
    use core::arch::x86_64::*;
    const fn ctrl() -> [u8; 32] {
        // lane p (4 bytes): byte j <- byte PERM[p][j] of r[j]; byte 3 <- an all-ones byte
        let mut c = [12u8; 32];
        let mut p = 0;
        while p < 6 {
            let mut j = 0;
            while j < 3 {
                c[p * 4 + j] = (j * 4 + PERM[p][j]) as u8;
                j += 1;
            }
            p += 1;
        }
        c
    }
    #[repr(align(32))]
    struct Ctrl([u8; 32]);
    static CTRL: Ctrl = Ctrl(ctrl());
    // SAFETY: the cfg guarantees AVX2; `out` holds 32 bytes
    unsafe {
        let v = _mm256_broadcastsi128_si256(_mm_set_epi32(-1, r[2] as i32, r[1] as i32, r[0] as i32));
        let x = _mm256_shuffle_epi8(v, _mm256_load_si256(CTRL.0.as_ptr() as *const __m256i));
        _mm256_storeu_si256(out.as_mut_ptr() as *mut __m256i, x);
        let z = _mm256_movemask_epi8(_mm256_cmpeq_epi8(x, _mm256_setzero_si256())) as u32;
        // one bit per permutation: OR the three bytes of each 4-byte lane into bit 4p
        (z | z >> 1 | z >> 2) & 0x0011_1111
    }
}
#[cfg(not(all(target_arch = "x86_64", target_feature = "avx2")))]
#[inline(always)]
fn band_perms(r: [u32; 3], out: &mut [u32; 8]) -> u32 {
    let mut dead = 0;
    for p in 0..6 {
        let x = (r[0] >> (8 * PERM[p][0]) & 0xff) | (r[1] >> (8 * PERM[p][1]) & 0xff) << 8 | (r[2] >> (8 * PERM[p][2]) & 0xff) << 16;
        out[p] = x;
        if has_zero_byte(x) {
            dead |= 1 << (4 * p);
        }
    }
    dead
}

/// Digits (9-bit set) with >= 2 configurations in at least two horizontal and at least two
/// vertical bands.
#[inline(always)]
fn cyclic_digits(lanes: &[[u16; 8]; 6]) -> u16 {
    let mut multi = [0u16; 6];
    for b in 0..6 {
        let (mut ones, mut twos) = (0u16, 0u16);
        for c in 0..6 {
            twos |= ones & lanes[b][c];
            ones |= lanes[b][c];
        }
        multi[b] = twos;
    }
    let two_of = |a: u16, b: u16, c: u16| (a & b) | (a & c) | (b & c);
    two_of(multi[0], multi[1], multi[2]) & two_of(multi[3], multi[4], multi[5])
}

/// `masks[d][box]` = 9-bit set (3 * minirow + minicol) of the cells of the box where digit d
/// is still a candidate.
#[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
#[inline(always)]
fn digit_box_masks(state: &State) -> [[u16; 9]; 9] {
    use core::arch::x86_64::*;
    let mut m = [[0u16; 9]; 9];
    for bx in 0..9 {
        let v = state.boxen[bx].0;
        for d in 0..9 {
            // SAFETY: the cfg guarantees AVX2 and BMI2 (and AVX-512BW/VL for the first form)
            unsafe {
                let b = _mm256_set1_epi16(1 << d);
                #[cfg(all(target_feature = "avx512bw", target_feature = "avx512vl"))]
                {
                    m[d][bx] = _pext_u32(_mm256_test_epi16_mask(v, b) as u32, 0x0777) as u16;
                }
                #[cfg(not(all(target_feature = "avx512bw", target_feature = "avx512vl")))]
                {
                    let k = _mm256_movemask_epi8(_mm256_cmpeq_epi16(_mm256_and_si256(v, b), b)) as u32;
                    m[d][bx] = _pext_u32(k, 0x0015_1515) as u16;
                }
            }
        }
    }
    m
}
#[cfg(not(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2")))]
#[inline(always)]
fn digit_box_masks(state: &State) -> [[u16; 9]; 9] {
    let mut m = [[0u16; 9]; 9];
    for bx in 0..9 {
        let a = state.boxen[bx].to_array();
        for pos in 0..9 {
            let mut x = a[pos / 3 * 4 + pos % 3] & 0x1ff;
            while x != 0 {
                m[x.trailing_zeros() as usize][bx] |= 1 << pos;
                x &= x - 1;
            }
        }
    }
    m
}

/// Remove, to a fixpoint, every band configuration that lies on no live template of its
/// digit, propagating each round with tdoku's rules. False if the position has no solution.
#[inline(never)]
pub(super) fn eliminate(state: &mut State) -> bool {
    // candidate cells of each digit when it was last found to have nothing to eliminate
    let mut known = [[0u16; 9]; 9];
    loop {
        let mut lanes = [[0u16; 8]; 6];
        for band in 0..6 {
            lanes[band] = state.bands[band / 3][band % 3].configurations.to_array();
        }
        let mut need = cyclic_digits(&lanes);
        if need == 0 {
            return true;
        }
        let masks = digit_box_masks(state);
        let mut elim = [[0u16; 8]; 6];
        let mut dirty = false;
        while need != 0 {
            let d = need.trailing_zeros() as usize;
            need &= need - 1;
            let m = &masks[d];
            if *m == known[d] {
                continue;
            }
            // per horizontal band: compatibility words of its live row permutations
            let mut c = [[0u32; 6]; 3];
            let mut pid = [[0u8; 6]; 3];
            let mut n = [0usize; 3];
            for i in 0..3 {
                let r = [R3[i][m[i * 3] as usize], R3[i][m[i * 3 + 1] as usize], R3[i][m[i * 3 + 2] as usize]];
                let mut x = [0u32; 8];
                let dead = band_perms(r, &mut x);
                for p in 0..6 {
                    if dead >> (4 * p) & 1 == 0 {
                        c[i][n[i]] = x[p];
                        pid[i][n[i]] = p as u8;
                        n[i] += 1;
                    }
                }
            }
            let (mut a0, mut a1, mut a2, mut vor) = (0u32, 0u32, 0u32, 0u32);
            for a in 0..n[0] {
                let w0 = c[0][a];
                for b in 0..n[1] {
                    let w1 = w0 & c[1][b];
                    if has_zero_byte(w1) {
                        continue;
                    }
                    for e in 0..n[2] {
                        let w2 = w1 & c[2][e];
                        if has_zero_byte(w2) {
                            continue;
                        }
                        a0 |= 1 << a;
                        a1 |= 1 << b;
                        a2 |= 1 << e;
                        vor |= w2;
                    }
                }
            }
            if vor == 0 {
                return false; // the digit has no template at all
            }
            let mut alive = [0usize; 6];
            for (i, acc) in [a0, a1, a2].into_iter().enumerate() {
                for k in 0..n[i] {
                    if acc >> k & 1 != 0 {
                        alive[i] |= 1 << pid[i][k];
                    }
                }
            }
            for j in 0..3 {
                alive[3 + j] = (vor >> (8 * j) & 63) as usize;
            }
            let bit = 1u16 << d;
            let mut clean = true;
            for band in 0..6 {
                let mut dead = DEAD_CFG[alive[band]];
                while dead != 0 {
                    let cfg = dead.trailing_zeros() as usize;
                    dead &= dead - 1;
                    if lanes[band][cfg] & bit != 0 {
                        elim[band][cfg] |= bit;
                        clean = false;
                    }
                }
            }
            if clean {
                known[d] = *m;
            } else {
                dirty = true;
            }
        }
        if !dirty {
            return true;
        }
        for band in 0..6 {
            let (v, b) = (band / 3, band % 3);
            let e = V8::load(&A8(elim[band])).and(state.bands[v][b].configurations);
            if e.is_zero() {
                continue;
            }
            state.bands[v][b].eliminations = state.bands[v][b].eliminations.or(e);
            let ok = if v == 0 { band_eliminate::<0>(state, b, 0) } else { band_eliminate::<1>(state, b, 0) };
            if !ok {
                return false;
            }
        }
    }
}
