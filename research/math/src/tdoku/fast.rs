//! SIMD implementations of the volume rules, and a fast solver with adaptive policies.
//!
//! `choose_vol` is a Rust translation of `branch_volume::Choose` (GFNI path) from tdoku pull
//! request #14 (https://github.com/t-dillon/tdoku/pull/14, commit e1098a5, author
//! TonyCongqianWang; BSD 2-Clause, a fork of tdoku (c) 2019 Tom Dillon). The tables and the
//! packing scheme are that author's. The policies, `choose_w` and the solver loop are ours.
#![allow(dead_code)]
#![allow(clippy::needless_range_loop)]

use super::heur::*;
use super::*;
use core::arch::x86_64::*;

const KQ: [u8; 16] = [255, 68, 42, 26, 15, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const KQN: [u8; 16] = [0, 68, 42, 26, 15, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const KCORR: [u8; 16] = [22, 19, 16, 13, 11, 9, 7, 6, 5, 4, 3, 2, 2, 2, 1, 1];
const KFP: [u8; 16] = [0, 0, 14, 23, 29, 33, 37, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const KFM: [u8; 16] = [0, 0, 14, 8, 6, 5, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const KG: [u8; 16] = [0, 0, 9, 0, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const KVALID: [u8; 16] = [0, 0, 255, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const KPOP: [u8; 16] = [0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4];
// W rule: Q without the al = 1.1 exponent: round(24 log2(6 / k))
const KQW: [u8; 16] = [255, 62, 38, 24, 14, 6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const KQWN: [u8; 16] = [0, 62, 38, 24, 14, 6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

#[repr(C, align(32))]
pub struct VolTables {
    q: __m256i,
    qn: __m256i,
    corr: __m256i,
    fp: __m256i,
    fm: __m256i,
    g: __m256i,
    valid: __m256i,
    popcount: __m256i,
    lo4: __m256i,
    ff: __m256i,
    one: __m256i,
    cbit: [__m256i; 6],
    ubit: [[__m256i; 3]; 3],
    compat: [__m256i; 3],
    perm_c02: __m256i,
    perm_r1c1: __m256i,
    pack_ctrl: __m256i,
    rep9: __m256i,
    band_mul: __m256i,
    ident: __m256i,
    hi2: __m256i,
    lse_idx: __m256i,
    tr_cfg: __m256i,
    tr_row02: __m256i,
    tr_c02: __m256i,
    tr_r1c1: __m256i,
    qw: __m256i,
    qwn: __m256i,
    valid2: __m256i,
}

#[inline(always)]
unsafe fn bcast(t: &[u8; 16]) -> __m256i {
    _mm256_broadcastsi128_si256(_mm_loadu_si128(t.as_ptr() as *const __m128i))
}

unsafe fn transpose_ctrl(sel: [[u8; 6]; 2], count: usize) -> __m256i {
    let mut b = [0x80u8; 32];
    for lane in 0..2 {
        for k in 0..count {
            b[lane * 16 + 7 - k] = 2 * sel[lane][k];
            b[lane * 16 + 15 - k] = 2 * sel[lane][k] + 1;
        }
    }
    _mm256_loadu_si256(b.as_ptr() as *const __m256i)
}

impl VolTables {
    pub fn new() -> Self {
        unsafe {
            let mut cbit = [_mm256_setzero_si256(); 6];
            for c in 0..6 {
                cbit[c] = _mm256_set1_epi8(1 << c);
            }
            let mut ubit = [[_mm256_setzero_si256(); 3]; 3];
            let mut compat = [_mm256_setzero_si256(); 3];
            for p in 0..3 {
                for e in 0..3 {
                    ubit[p][e] = _mm256_set1_epi8(USING[p][e] as i8);
                }
                let mut t = [0u8; 16];
                t[..8].copy_from_slice(&COMPAT[p]);
                compat[p] = bcast(&t);
            }
            let mut pc = [0x80u8; 16];
            pc[9] = 0;
            pc[10] = 8;
            let pack_ctrl = bcast(&pc);
            let mut r9 = [0x80u8; 16];
            for k in 0..9 {
                r9[k] = 0;
            }
            VolTables {
                q: bcast(&KQ),
                qn: bcast(&KQN),
                corr: bcast(&KCORR),
                fp: bcast(&KFP),
                fm: bcast(&KFM),
                g: bcast(&KG),
                valid: bcast(&KVALID),
                popcount: bcast(&KPOP),
                lo4: _mm256_set1_epi8(0x0f),
                ff: _mm256_set1_epi8(-1),
                one: _mm256_set1_epi8(1),
                cbit,
                ubit,
                compat,
                perm_c02: _mm256_setr_epi32(0, 2, 4, 7, 1, 3, 5, 7),
                perm_r1c1: _mm256_setr_epi32(2, 3, 7, 7, 0, 2, 4, 7),
                pack_ctrl,
                rep9: bcast(&r9),
                band_mul: _mm256_set1_epi16(8),
                ident: _mm256_set1_epi64x(0x8040201008040201u64 as i64),
                hi2: _mm256_set1_epi64x(((0x10u64 << 56) | (0x20u64 << 48)) as i64),
                lse_idx: _mm256_set1_epi64x(((0x08u64 << 56) | (0x10u64 << 48) | (0x20u64 << 40) | (0x40u64 << 32) | 0x80) as i64),
                tr_cfg: transpose_ctrl([[0, 1, 2, 3, 4, 5], [0, 1, 2, 3, 4, 5]], 6),
                tr_row02: transpose_ctrl([[0, 1, 2, 0, 0, 0], [0, 1, 2, 0, 0, 0]], 3),
                tr_c02: transpose_ctrl([[0, 2, 4, 0, 0, 0], [0, 2, 4, 0, 0, 0]], 3),
                tr_r1c1: transpose_ctrl([[0, 1, 2, 0, 0, 0], [1, 3, 5, 0, 0, 0]], 3),
                qw: bcast(&KQW),
                qwn: bcast(&KQWN),
                valid2: bcast(&[0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            }
        }
    }
}

impl Default for VolTables {
    fn default() -> Self {
        Self::new()
    }
}

#[inline(always)]
unsafe fn swap(x: __m256i) -> __m256i {
    _mm256_permute2x128_si256::<0x01>(x, x)
}
#[inline(always)]
unsafe fn transpose(t: &VolTables, x: __m256i, ctrl: __m256i) -> __m256i {
    _mm256_gf2p8affine_epi64_epi8::<0>(t.ident, _mm256_shuffle_epi8(x, ctrl))
}
#[inline(always)]
unsafe fn pop6(t: &VolTables, x: __m256i) -> __m256i {
    #[cfg(all(target_feature = "avx512bitalg", target_feature = "avx512vl"))]
    {
        let _ = t;
        _mm256_popcnt_epi8(x)
    }
    #[cfg(not(all(target_feature = "avx512bitalg", target_feature = "avx512vl")))]
    {
        let lo = _mm256_shuffle_epi8(t.popcount, _mm256_and_si256(x, t.lo4));
        let hi = _mm256_shuffle_epi8(t.popcount, _mm256_gf2p8affine_epi64_epi8::<0>(x, t.hi2));
        _mm256_add_epi8(lo, hi)
    }
}
#[inline(always)]
unsafe fn lse(t: &VolTables, a: __m256i, b: __m256i) -> __m256i {
    let mn = _mm256_min_epu8(a, b);
    let mx = _mm256_max_epu8(a, b);
    let d = _mm256_sub_epi8(mx, mn);
    let idx = _mm256_gf2p8affine_epi64_epi8::<0>(d, t.lse_idx);
    _mm256_subs_epu8(mn, _mm256_shuffle_epi8(t.corr, idx))
}
/// As `lse`, but a 255 operand is exactly "volume 0" (no correction).
#[inline(always)]
unsafe fn lse_w(t: &VolTables, a: __m256i, b: __m256i) -> __m256i {
    let mn = _mm256_min_epu8(a, b);
    let mx = _mm256_max_epu8(a, b);
    let d = _mm256_sub_epi8(mx, mn);
    let idx = _mm256_gf2p8affine_epi64_epi8::<0>(d, t.lse_idx);
    let corr = _mm256_andnot_si256(_mm256_cmpeq_epi8(mx, t.ff), _mm256_shuffle_epi8(t.corr, idx));
    _mm256_subs_epu8(mn, corr)
}
#[derive(Clone, Copy)]
struct Packed {
    a: __m256i,
    b: __m256i,
}
#[inline(always)]
unsafe fn pack(t: &VolTables, x0: __m256i, x1: __m256i, x2: __m256i) -> Packed {
    Packed { a: _mm256_unpacklo_epi64(x0, x1), b: _mm256_or_si256(x2, _mm256_shuffle_epi8(_mm256_unpackhi_epi64(x0, x1), t.pack_ctrl)) }
}
#[inline(always)]
fn where_(b: usize, d: usize) -> (usize, usize) {
    let (x, lane) = (b % 3, if b < 3 { 0 } else { 16 });
    if x == 2 {
        (1, lane + d)
    } else if d == 8 {
        (1, lane + 9 + x)
    } else {
        (0, lane + 8 * x + d)
    }
}
#[inline(always)]
unsafe fn byte_of(v: __m256i, k: usize) -> u8 {
    let a: [u8; 32] = core::mem::transmute(v);
    a[k]
}

#[inline(always)]
unsafe fn half(t: &VolTables, e: &[[__m256i; 3]; 3], cfg: __m256i, n: __m256i, lv: &mut [__m256i; 6], upv: &mut [__m256i; 6]) -> __m256i {
    let zero = _mm256_setzero_si256();
    let mut member = [zero; 6];
    let mut nonmember = [zero; 6];
    for c in 0..6 {
        nonmember[c] = _mm256_cmpeq_epi8(_mm256_and_si256(cfg, t.cbit[c]), zero);
        member[c] = _mm256_xor_si256(nonmember[c], t.ff);
    }
    let fp = _mm256_shuffle_epi8(t.fp, n);
    let fm = _mm256_shuffle_epi8(t.fm, n);
    let mut qp = [[zero; 3]; 3];
    let mut qx = [[zero; 3]; 3];
    let mut qt = [zero; 3];
    for p in 0..3 {
        let mut m = [zero; 3];
        for el in 0..3 {
            qp[p][el] = _mm256_shuffle_epi8(t.q, pop6(t, e[p][el]));
            if p == 0 {
                qp[p][el] = _mm256_adds_epu8(qp[p][el], fp);
            }
            m[el] = _mm256_andnot_si256(_mm256_cmpeq_epi8(_mm256_and_si256(cfg, t.ubit[p][el]), zero), e[p][el]);
        }
        let x0 = _mm256_or_si256(m[1], m[2]);
        let x1 = _mm256_or_si256(m[0], m[2]);
        let x2 = _mm256_or_si256(m[0], m[1]);
        let tt = _mm256_or_si256(x0, m[0]);
        qx[p][0] = _mm256_shuffle_epi8(t.q, pop6(t, x0));
        qx[p][1] = _mm256_shuffle_epi8(t.q, pop6(t, x1));
        qx[p][2] = _mm256_shuffle_epi8(t.q, pop6(t, x2));
        qt[p] = _mm256_shuffle_epi8(t.q, pop6(t, tt));
        if p == 0 {
            for el in 0..3 {
                qx[p][el] = _mm256_adds_epu8(qx[p][el], fm);
            }
            qt[p] = _mm256_adds_epu8(qt[p], fm);
        }
    }
    let mut lmax = zero;
    for c in 0..6 {
        let mut up = zero;
        let mut um = zero;
        for p in 0..3 {
            let el = K_ELEM[c][p];
            let qm = _mm256_min_epu8(qx[p][el], _mm256_or_si256(qt[p], nonmember[K_PARTNER[c][p]]));
            up = if p == 0 { qp[p][el] } else { _mm256_adds_epu8(up, qp[p][el]) };
            um = if p == 0 { qm } else { _mm256_adds_epu8(um, qm) };
        }
        let l = _mm256_and_si256(lse(t, up, um), member[c]);
        lv[c] = l;
        upv[c] = up;
        lmax = _mm256_max_epu8(lmax, l);
    }
    lmax
}

/// Shared front end: per-digit configuration sets, sizes and crossing-compatible sets.
struct Front {
    cfg: [__m256i; 3],
    n: [__m256i; 3],
    cfgp: Packed,
    np: Packed,
}

#[inline(always)]
unsafe fn front(t: &VolTables, state: &State) -> Front {
    let mut cfg = [_mm256_setzero_si256(); 3];
    let mut n = cfg;
    for x in 0..3 {
        let r = _mm256_set_m128i(state.bands[1][x].configurations.0, state.bands[0][x].configurations.0);
        cfg[x] = transpose(t, r, t.tr_cfg);
        n[x] = pop6(t, cfg[x]);
    }
    Front { cfg, n, cfgp: pack(t, cfg[0], cfg[1], cfg[2]), np: pack(t, n[0], n[1], n[2]) }
}

#[inline(always)]
unsafe fn crossing(t: &VolTables, state: &State, cfg: &[__m256i; 3]) -> ([[__m256i; 3]; 3], [[__m256i; 3]; 3]) {
    let zero = _mm256_setzero_si256();
    let mut r02 = [zero; 9];
    let mut c02 = [zero; 9];
    let mut rc1 = [zero; 9];
    for bx in 0..9 {
        let cells = state.boxen[bx].0;
        let pc02 = _mm256_permutevar8x32_epi32(cells, t.perm_c02);
        let prc1 = _mm256_permutevar8x32_epi32(cells, t.perm_r1c1);
        r02[bx] = transpose(t, cells, t.tr_row02);
        c02[bx] = transpose(t, pc02, t.tr_c02);
        rc1[bx] = transpose(t, prc1, t.tr_r1c1);
    }
    let mut e = [[[zero; 3]; 3]; 3];
    for p in 0..3 {
        let mask = swap(cfg[p]);
        for x in 0..3 {
            let (hb, vb) = (x * 3 + p, p * 3 + x);
            let i0 = _mm256_permute2x128_si256::<0x20>(r02[hb], c02[vb]);
            let i2 = _mm256_permute2x128_si256::<0x31>(r02[hb], c02[vb]);
            let i1 = _mm256_blend_epi32::<0xf0>(rc1[hb], rc1[vb]);
            e[x][p][0] = _mm256_and_si256(mask, _mm256_shuffle_epi8(t.compat[x], i0));
            e[x][p][1] = _mm256_and_si256(mask, _mm256_shuffle_epi8(t.compat[x], i1));
            e[x][p][2] = _mm256_and_si256(mask, _mm256_shuffle_epi8(t.compat[x], i2));
        }
    }
    let mut ea = [[zero; 3]; 3];
    let mut eb = [[zero; 3]; 3];
    for p in 0..3 {
        for el in 0..3 {
            let pe = pack(t, e[0][p][el], e[1][p][el], e[2][p][el]);
            ea[p][el] = pe.a;
            eb[p][el] = pe.b;
        }
    }
    (ea, eb)
}

#[inline(always)]
unsafe fn hmax(m: __m256i) -> __m256i {
    let mut m = _mm256_max_epu8(m, swap(m));
    m = _mm256_max_epu8(m, _mm256_bsrli_epi128::<8>(m));
    m = _mm256_max_epu8(m, _mm256_bsrli_epi128::<4>(m));
    m = _mm256_max_epu8(m, _mm256_bsrli_epi128::<2>(m));
    m = _mm256_max_epu8(m, _mm256_bsrli_epi128::<1>(m));
    _mm256_broadcastb_epi8(_mm256_castsi256_si128(m))
}

#[inline(always)]
fn digit_masks(ma: u32, mb: u32) -> [u32; 6] {
    [
        (ma & 0xff) | ((mb >> 9 & 1) << 8),
        (ma >> 8 & 0xff) | ((mb >> 10 & 1) << 8),
        mb & 0x1ff,
        (ma >> 16 & 0xff) | ((mb >> 25 & 1) << 8),
        (ma >> 24 & 0xff) | ((mb >> 26 & 1) << 8),
        mb >> 16 & 0x1ff,
    ]
}

/// PR #14's rule. Returns (band 0..6, digit, configuration); None if every band is fixed.
#[inline(always)]
pub fn choose_vol(t: &VolTables, state: &State, smaller_first: bool) -> Option<(usize, usize, usize)> {
    unsafe {
        let f = front(t, state);
        let valid_a = _mm256_shuffle_epi8(t.valid, f.np.a);
        let valid_b = _mm256_shuffle_epi8(t.valid, f.np.b);
        if _mm256_testz_si256(_mm256_or_si256(valid_a, valid_b), t.ff) != 0 {
            return None;
        }
        let (ea, eb) = crossing(t, state, &f.cfg);
        let zero = _mm256_setzero_si256();
        let mut rtx = [zero; 3];
        for x in 0..3 {
            let sad = _mm256_sad_epu8(f.n[x], zero);
            let r = _mm256_add_epi64(sad, _mm256_bsrli_epi128::<8>(sad));
            rtx[x] = _mm256_shuffle_epi8(_mm256_srli_epi16::<4>(_mm256_mullo_epi16(r, t.band_mul)), t.rep9);
        }
        let rt = pack(t, rtx[0], rtx[1], rtx[2]);
        let qn = _mm256_add_epi8(_mm256_add_epi8(_mm256_shuffle_epi8(t.qn, f.n[0]), _mm256_shuffle_epi8(t.qn, f.n[1])), _mm256_shuffle_epi8(t.qn, f.n[2]));
        let nsw = swap(qn);
        let nn = pack(t, nsw, nsw, nsw);
        let mut lva = [zero; 6];
        let mut lvb = [zero; 6];
        let mut upa = [zero; 6];
        let mut upb = [zero; 6];
        let la = half(t, &ea, f.cfgp.a, f.np.a, &mut lva, &mut upa);
        let lb = half(t, &eb, f.cfgp.b, f.np.b, &mut lvb, &mut upb);
        let ba = _mm256_adds_epu8(_mm256_adds_epu8(nn.a, _mm256_shuffle_epi8(t.g, f.np.a)), rt.a);
        let bb = _mm256_adds_epu8(_mm256_adds_epu8(nn.b, _mm256_shuffle_epi8(t.g, f.np.b)), rt.b);
        let ya = _mm256_and_si256(_mm256_max_epu8(_mm256_avg_epu8(la, _mm256_xor_si256(ba, t.ff)), t.one), valid_a);
        let yb = _mm256_and_si256(_mm256_max_epu8(_mm256_avg_epu8(lb, _mm256_xor_si256(bb, t.ff)), t.one), valid_b);
        let target = hmax(_mm256_max_epu8(ya, yb));
        let ma = _mm256_movemask_epi8(_mm256_cmpeq_epi8(ya, target)) as u32;
        let mb = _mm256_movemask_epi8(_mm256_cmpeq_epi8(yb, target)) as u32;
        let dm = digit_masks(ma, mb);
        for b in 0..6 {
            if dm[b] == 0 {
                continue;
            }
            let d = dm[b].trailing_zeros() as usize;
            let (hf, k) = where_(b, d);
            let cs = byte_of(if hf == 1 { f.cfgp.b } else { f.cfgp.a }, k) as u32;
            let bv = byte_of(if hf == 1 { bb } else { ba }, k) as u32;
            let y = byte_of(target, 0) as u32;
            let lv = if hf == 1 { &lvb } else { &lva };
            let mut out_c = cs.trailing_zeros() as usize;
            for c in 0..6 {
                if (cs >> c) & 1 == 0 {
                    continue;
                }
                let key = ((byte_of(lv[c], k) as u32 + (255 - bv) + 1) >> 1).max(1);
                if key == y {
                    out_c = c;
                    break;
                }
            }
            if smaller_first && cs.count_ones() == 2 {
                // the two splits of a 2-configuration digit are the same split: assert the
                // configuration with the smaller estimated volume (larger minus-log value) first
                let up = if hf == 1 { &upb } else { &upa };
                let (c1, c2) = (cs.trailing_zeros() as usize, 31 - cs.leading_zeros() as usize);
                out_c = if byte_of(up[c2], k) > byte_of(up[c1], k) { c2 } else { c1 };
            }
            return Some((b, d, out_c));
        }
        None
    }
}

/// W rule ("fewest estimated surviving configurations"): over every (band, digit) with n >= 2
/// (`n2_only`: with n == 2 when one exists) minimise S = sum_{c in C} prod_p k_p(c) / n_p in
/// 8-bit log arithmetic; split off the configuration with the smallest product. No fitted
/// constants. Ties to the lowest band, digit.
#[inline(always)]
pub fn choose_w(t: &VolTables, state: &State, n2_only: bool) -> Option<(usize, usize, usize)> {
    unsafe {
        let f = front(t, state);
        let mut valid_a = _mm256_shuffle_epi8(t.valid, f.np.a);
        let mut valid_b = _mm256_shuffle_epi8(t.valid, f.np.b);
        if _mm256_testz_si256(_mm256_or_si256(valid_a, valid_b), t.ff) != 0 {
            return None;
        }
        if n2_only {
            let v2a = _mm256_shuffle_epi8(t.valid2, f.np.a);
            let v2b = _mm256_shuffle_epi8(t.valid2, f.np.b);
            if _mm256_testz_si256(_mm256_or_si256(v2a, v2b), t.ff) == 0 {
                valid_a = v2a;
                valid_b = v2b;
            }
        }
        let (ea, eb) = crossing(t, state, &f.cfg);
        let zero = _mm256_setzero_si256();
        let qn = _mm256_add_epi8(_mm256_add_epi8(_mm256_shuffle_epi8(t.qwn, f.n[0]), _mm256_shuffle_epi8(t.qwn, f.n[1])), _mm256_shuffle_epi8(t.qwn, f.n[2]));
        let nsw = swap(qn);
        let nn = pack(t, nsw, nsw, nsw);
        let mut upa = [zero; 6];
        let mut upb = [zero; 6];
        let mut tot = [zero; 2];
        for (h, (e, cfg)) in [(&ea, f.cfgp.a), (&eb, f.cfgp.b)].into_iter().enumerate() {
            let mut qp = [[zero; 3]; 3];
            for p in 0..3 {
                for el in 0..3 {
                    qp[p][el] = _mm256_shuffle_epi8(t.qw, pop6(t, e[p][el]));
                }
            }
            let mut acc = t.ff;
            for c in 0..6 {
                let nonmember = _mm256_cmpeq_epi8(_mm256_and_si256(cfg, t.cbit[c]), zero);
                let up = _mm256_adds_epu8(_mm256_adds_epu8(qp[0][K_ELEM[c][0]], qp[1][K_ELEM[c][1]]), qp[2][K_ELEM[c][2]]);
                // non-members count as volume 0 (255 in minus-log units)
                let up = _mm256_or_si256(up, nonmember);
                if h == 0 {
                    upa[c] = up;
                } else {
                    upb[c] = up;
                }
                acc = if c == 0 { up } else { lse_w(t, acc, up) };
            }
            tot[h] = acc;
        }
        // key (maximised) = avg(L, 255 - N), as in PR #14
        let ya = _mm256_and_si256(_mm256_max_epu8(_mm256_avg_epu8(tot[0], _mm256_xor_si256(nn.a, t.ff)), t.one), valid_a);
        let yb = _mm256_and_si256(_mm256_max_epu8(_mm256_avg_epu8(tot[1], _mm256_xor_si256(nn.b, t.ff)), t.one), valid_b);
        let target = hmax(_mm256_max_epu8(ya, yb));
        let ma = _mm256_movemask_epi8(_mm256_cmpeq_epi8(ya, target)) as u32;
        let mb = _mm256_movemask_epi8(_mm256_cmpeq_epi8(yb, target)) as u32;
        let dm = digit_masks(ma, mb);
        for b in 0..6 {
            if dm[b] == 0 {
                continue;
            }
            let d = dm[b].trailing_zeros() as usize;
            let (hf, k) = where_(b, d);
            let cs = byte_of(if hf == 1 { f.cfgp.b } else { f.cfgp.a }, k) as u32;
            let up = if hf == 1 { &upb } else { &upa };
            // smallest product = largest minus-log value
            let (mut out_c, mut best) = (cs.trailing_zeros() as usize, -1i32);
            for c in 0..6 {
                if (cs >> c) & 1 == 1 {
                    let v = byte_of(up[c], k) as i32;
                    if v > best {
                        best = v;
                        out_c = c;
                    }
                }
            }
            return Some((b, d, out_c));
        }
        None
    }
}

pub fn choose_fast(state: &State, kind: u8) -> Option<Choice> {
    thread_local! { static T: VolTables = VolTables::new(); }
    T.with(|t| {
        let r = match kind {
            0 => choose_vol(t, state, false),
            1 => choose_w(t, state, false),
            2 => choose_w(t, state, true),
            3 => choose_vol(t, state, true),
            4 => z::choose_vol512(t, state, false),
            _ => z::choose_vol512(t, state, true),
        };
        r.map(|(b, d, c)| Choice { kind: 0, b: b as u8, d: d as u16, c: c as u8, vplus: 0.0, vminus: 0.0 })
    })
}

/// Fast solver: tdoku's propagation with a choice of branching rule and adaptive policy.
/// rule: 0 PR #14 volume rule, 1 W rule, 2 W rule restricted to 2-configuration digits,
///       3 PR #14 volume rule with the smaller-volume arm first on 2-configuration digits,
///       4 / 5: as 0 / 3 with the AVX-512 back end
/// policy: 0 always the expensive rule; 1 tdoku's rule until `k` arms have failed in this puzzle;
///         2 tdoku's rule for the first `k` nodes; 3 expensive when total configurations >= k
pub struct Fast {
    name: &'static str,
    rule: u8,
    policy: u8,
    k: u32,
    t: Box<VolTables>,
    solution: State,
    limit: u32,
    num_solutions: u32,
    fails: u32,
    nodes: u32,
    root_weight: u32,
    stats: Stats,
}

static LANES: [A8; 6] = [
    A8([0xffff, 0, 0, 0, 0, 0, 0, 0]),
    A8([0, 0xffff, 0, 0, 0, 0, 0, 0]),
    A8([0, 0, 0xffff, 0, 0, 0, 0, 0]),
    A8([0, 0, 0, 0xffff, 0, 0, 0, 0]),
    A8([0, 0, 0, 0, 0xffff, 0, 0, 0]),
    A8([0, 0, 0, 0, 0, 0xffff, 0, 0]),
];

impl Fast {
    pub fn new(name: &'static str, rule: u8, policy: u8, k: u32) -> Self {
        Fast { name, rule, policy, k, t: Box::new(VolTables::new()), solution: State::new(), limit: 1, num_solutions: 0, fails: 0, nodes: 0, root_weight: 0, stats: Stats::default() }
    }

    fn branch<const VERTICAL: usize>(&mut self, band_idx: usize, value_configurations: V8, this: V8, state: &mut State) {
        self.stats.branch_nodes += 1;
        self.stats.candidates_tried += 1;
        self.nodes += 1;
        let mut state_copy = *state;
        let b = &mut state_copy.bands[VERTICAL][band_idx];
        b.eliminations = b.eliminations.or(value_configurations.xor(this));
        if band_eliminate::<VERTICAL>(&mut state_copy, band_idx, 0) {
            self.count_solutions(&mut state_copy);
            if self.num_solutions == self.limit {
                return;
            }
        } else {
            self.fails += 1;
        }
        self.stats.candidates_tried += 1;
        let b = &mut state.bands[VERTICAL][band_idx];
        b.eliminations = b.eliminations.or(this);
        if band_eliminate::<VERTICAL>(state, band_idx, 0) {
            self.count_solutions(state);
        } else {
            self.fails += 1;
        }
    }

    fn count_solutions(&mut self, state: &mut State) {
        let expensive = match self.policy {
            0 => true,
            1 => self.fails >= self.k,
            2 => self.nodes >= self.k,
            3 => weight_of(state) >= self.k,
            // 4: expensive for the first k nodes of a puzzle and after the first failed arm
            4 => self.fails >= 1 || self.nodes < self.k,
            // 5: expensive when the root had >= k configurations left, or after the first failed arm
            _ => self.fails >= 1 || self.root_weight >= self.k,
        };
        if expensive {
            // not inlined: the chooser's large stack frame must not sit in every recursion level
            let ch = match self.rule {
                0 => choose_vol_noinline(&self.t, state),
                1 => choose_w_noinline(&self.t, state, false),
                2 => choose_w_noinline(&self.t, state, true),
                3 => choose_vol_sf_noinline(&self.t, state),
                4 => z::choose_vol512_noinline(&self.t, state),
                _ => z::choose_vol512_sf_noinline(&self.t, state),
            };
            let Some((band, d, c)) = ch else {
                self.num_solutions += 1;
                if self.num_solutions == 1 {
                    self.solution = *state;
                }
                return;
            };
            let vc = state.bands[band / 3][band % 3].configurations.and(V8::splat(1 << d));
            let this = vc.and(V8::load(&LANES[c]));
            if band < 3 {
                self.branch::<0>(band, vc, this, state);
            } else {
                self.branch::<1>(band - 3, vc, this, state);
            }
        } else {
            let (band, value_mask) = choose_band_and_value_to_branch(state);
            if band == NONE {
                self.num_solutions += 1;
                if self.num_solutions == 1 {
                    self.solution = *state;
                }
                return;
            }
            let bi = MOD3[band as usize];
            let vc = state.bands[band as usize / 3][bi].configurations.and(value_mask);
            let this = vc.xor(clear_low_bit(vc));
            if band < 3 {
                self.branch::<0>(bi, vc, this, state);
            } else {
                self.branch::<1>(bi, vc, this, state);
            }
        }
    }
}

impl Solver for Fast {
    fn name(&self) -> &'static str {
        self.name
    }
    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        self.limit = limit;
        self.num_solutions = 0;
        self.fails = 0;
        self.nodes = 0;
        let mut state = State::new();
        if init_vanilla_by_band(puzzle, &mut state) {
            if self.policy == 5 {
                self.root_weight = weight_of(&state);
            }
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

#[inline(never)]
pub fn choose_vol_noinline(t: &VolTables, state: &State) -> Option<(usize, usize, usize)> {
    choose_vol(t, state, false)
}
#[inline(never)]
pub fn choose_vol_sf_noinline(t: &VolTables, state: &State) -> Option<(usize, usize, usize)> {
    choose_vol(t, state, true)
}
#[inline(never)]
pub fn choose_w_noinline(t: &VolTables, state: &State, n2: bool) -> Option<(usize, usize, usize)> {
    choose_w(t, state, n2)
}
#[inline(never)]
pub fn choose_td_noinline(state: &State) -> u32 {
    let (b, m) = choose_band_and_value_to_branch(state);
    b ^ m.to_array()[0] as u32
}

/// Front end only (configuration sets, sizes, the 54 crossing-compatible sets, packed).
#[inline(never)]
pub fn front_only_noinline(t: &VolTables, state: &State) -> u64 {
    unsafe {
        let f = front(t, state);
        let (ea, eb) = crossing(t, state, &f.cfg);
        let mut acc = _mm256_xor_si256(f.np.a, f.np.b);
        for p in 0..3 {
            for el in 0..3 {
                acc = _mm256_xor_si256(acc, _mm256_xor_si256(ea[p][el], eb[p][el]));
            }
        }
        _mm256_extract_epi64::<0>(acc) as u64
    }
}

/// Microbenchmark: cycles per call of each rule over the branch states of a tdoku-rule search.
pub fn bench_choose(puzzles: &[[u8; 81]], cap: usize) {
    let mut states: Vec<State> = Vec::new();
    fn rec(s: &mut State, out: &mut Vec<State>, cap: usize) {
        if out.len() >= cap {
            return;
        }
        let Some(ch) = eval_rule(&Rule::Td, s) else { return };
        out.push(*s);
        let mut c = *s;
        if apply_choice(&mut c, &ch, true) {
            rec(&mut c, out, cap);
        }
        if apply_choice(s, &ch, false) {
            rec(s, out, cap);
        }
    }
    for p in puzzles {
        if let Some(mut s) = init_state(p) {
            rec(&mut s, &mut states, cap);
        }
    }
    let t = VolTables::new();
    let tsc = || unsafe { core::arch::x86_64::_rdtsc() };
    let mut run = |name: &str, f: &mut dyn FnMut(&State) -> u64| {
        let mut best = u64::MAX;
        let mut best_ns = u128::MAX;
        let mut sink = 0u64;
        for _ in 0..15 {
            let t0 = std::time::Instant::now();
            let c0 = tsc();
            for s in &states {
                sink = sink.wrapping_add(f(s));
            }
            let c1 = tsc();
            best_ns = best_ns.min(t0.elapsed().as_nanos());
            best = best.min(c1 - c0);
        }
        println!("{name:<28} {:>7.1} tsc cycles/call {:>7.1} ns/call (sink {sink})", best as f64 / states.len() as f64, best_ns as f64 / states.len() as f64);
    };
    println!("{} states", states.len());
    run("tdoku rule", &mut |s| choose_td_noinline(s) as u64);
    run("PR14 volume rule (SIMD)", &mut |s| choose_vol_noinline(&t, s).map_or(0, |x| (x.0 * 100 + x.1 * 10 + x.2) as u64));
    run("front end only (shared)", &mut |s| front_only_noinline(&t, s));
    run("PR14 rule, smaller-first", &mut |s| choose_vol_sf_noinline(&t, s).map_or(0, |x| (x.0 * 100 + x.1 * 10 + x.2) as u64));
    run("PR14 rule, AVX-512 back end", &mut |s| z::choose_vol512_noinline(&t, s).map_or(0, |x| (x.0 * 100 + x.1 * 10 + x.2) as u64));
    run("W rule (SIMD)", &mut |s| choose_w_noinline(&t, s, false).map_or(0, |x| (x.0 * 100 + x.1 * 10 + x.2) as u64));
    run("W rule n2 (SIMD)", &mut |s| choose_w_noinline(&t, s, true).map_or(0, |x| (x.0 * 100 + x.1 * 10 + x.2) as u64));
    run("PR14 scalar replica", &mut |s| choose_pr8(&Feat::new(s)).map_or(0, |x| x.b as u64));
}

// ---------------------------------------------------------------------------------------------
// AVX-512 back end (ours): the 54 (band, digit) bytes of PR #14's two packed AVX2 vectors fit one
// zmm register, so the scoring half runs once instead of twice, with mask registers instead of
// compare vectors. Same arithmetic, same tables, same tie-breaks as `choose_vol`.
// ---------------------------------------------------------------------------------------------
#[cfg(all(target_feature = "avx512bw", target_feature = "avx512bitalg", target_feature = "gfni"))]
pub mod z {
    use super::*;

    #[inline(always)]
    unsafe fn join(a: __m256i, b: __m256i) -> __m512i {
        _mm512_inserti64x4::<1>(_mm512_castsi256_si512(a), b)
    }
    #[inline(always)]
    unsafe fn wide(x: __m256i) -> __m512i {
        _mm512_broadcast_i64x4(x)
    }
    #[inline(always)]
    unsafe fn lse512(t: &VolTables, a: __m512i, b: __m512i) -> __m512i {
        let mn = _mm512_min_epu8(a, b);
        let mx = _mm512_max_epu8(a, b);
        let d = _mm512_sub_epi8(mx, mn);
        let idx = _mm512_gf2p8affine_epi64_epi8::<0>(d, wide(t.lse_idx));
        _mm512_subs_epu8(mn, _mm512_shuffle_epi8(wide(t.corr), idx))
    }

    #[inline(always)]
    pub fn choose_vol512(t: &VolTables, state: &State, smaller_first: bool) -> Option<(usize, usize, usize)> {
        unsafe {
            let f = front(t, state);
            let valid_a = _mm256_shuffle_epi8(t.valid, f.np.a);
            let valid_b = _mm256_shuffle_epi8(t.valid, f.np.b);
            if _mm256_testz_si256(_mm256_or_si256(valid_a, valid_b), t.ff) != 0 {
                return None;
            }
            let (ea, eb) = crossing(t, state, &f.cfg);
            let zero = _mm256_setzero_si256();
            let mut rtx = [zero; 3];
            for x in 0..3 {
                let sad = _mm256_sad_epu8(f.n[x], zero);
                let r = _mm256_add_epi64(sad, _mm256_bsrli_epi128::<8>(sad));
                rtx[x] = _mm256_shuffle_epi8(_mm256_srli_epi16::<4>(_mm256_mullo_epi16(r, t.band_mul)), t.rep9);
            }
            let rt = pack(t, rtx[0], rtx[1], rtx[2]);
            let qn = _mm256_add_epi8(_mm256_add_epi8(_mm256_shuffle_epi8(t.qn, f.n[0]), _mm256_shuffle_epi8(t.qn, f.n[1])), _mm256_shuffle_epi8(t.qn, f.n[2]));
            let nsw = swap(qn);
            let nn = pack(t, nsw, nsw, nsw);

            let z0 = _mm512_setzero_si512();
            let ffz = _mm512_set1_epi8(-1);
            let cfg = join(f.cfgp.a, f.cfgp.b);
            let n = join(f.np.a, f.np.b);
            let q = wide(t.q);
            let fp = _mm512_shuffle_epi8(wide(t.fp), n);
            let fm = _mm512_shuffle_epi8(wide(t.fm), n);
            let mut member = [0u64; 6];
            for c in 0..6 {
                member[c] = _mm512_test_epi8_mask(cfg, _mm512_set1_epi8(1 << c));
            }
            let mut qp = [[z0; 3]; 3];
            let mut qx = [[z0; 3]; 3];
            let mut qt = [z0; 3];
            for p in 0..3 {
                let mut m = [z0; 3];
                for el in 0..3 {
                    let e = join(ea[p][el], eb[p][el]);
                    qp[p][el] = _mm512_shuffle_epi8(q, _mm512_popcnt_epi8(e));
                    if p == 0 {
                        qp[p][el] = _mm512_adds_epu8(qp[p][el], fp);
                    }
                    m[el] = _mm512_maskz_mov_epi8(_mm512_test_epi8_mask(cfg, _mm512_set1_epi8(USING[p][el] as i8)), e);
                }
                let x0 = _mm512_or_si512(m[1], m[2]);
                let x1 = _mm512_or_si512(m[0], m[2]);
                let x2 = _mm512_or_si512(m[0], m[1]);
                let tt = _mm512_or_si512(x0, m[0]);
                qx[p][0] = _mm512_shuffle_epi8(q, _mm512_popcnt_epi8(x0));
                qx[p][1] = _mm512_shuffle_epi8(q, _mm512_popcnt_epi8(x1));
                qx[p][2] = _mm512_shuffle_epi8(q, _mm512_popcnt_epi8(x2));
                qt[p] = _mm512_shuffle_epi8(q, _mm512_popcnt_epi8(tt));
                if p == 0 {
                    for el in 0..3 {
                        qx[p][el] = _mm512_adds_epu8(qx[p][el], fm);
                    }
                    qt[p] = _mm512_adds_epu8(qt[p], fm);
                }
            }
            let mut lv = [z0; 6];
            let mut upv = [z0; 6];
            let mut lmax = z0;
            for c in 0..6 {
                let mut up = z0;
                let mut um = z0;
                for p in 0..3 {
                    let el = K_ELEM[c][p];
                    // Q(T) only when c's partner in peer p is a member, else 255
                    let qtm = _mm512_mask_mov_epi8(ffz, member[K_PARTNER[c][p]], qt[p]);
                    let qm = _mm512_min_epu8(qx[p][el], qtm);
                    up = if p == 0 { qp[p][el] } else { _mm512_adds_epu8(up, qp[p][el]) };
                    um = if p == 0 { qm } else { _mm512_adds_epu8(um, qm) };
                }
                let l = _mm512_maskz_mov_epi8(member[c], lse512(t, up, um));
                lv[c] = l;
                upv[c] = up;
                lmax = _mm512_max_epu8(lmax, l);
            }
            let b = _mm512_adds_epu8(_mm512_adds_epu8(join(nn.a, nn.b), _mm512_shuffle_epi8(wide(t.g), n)), join(rt.a, rt.b));
            let y = _mm512_and_si512(_mm512_max_epu8(_mm512_avg_epu8(lmax, _mm512_xor_si512(b, ffz)), _mm512_set1_epi8(1)), join(valid_a, valid_b));
            let target256 = hmax(_mm256_max_epu8(_mm512_castsi512_si256(y), _mm512_extracti64x4_epi64::<1>(y)));
            let mk = _mm512_cmpeq_epi8_mask(y, wide(target256));
            let dm = digit_masks(mk as u32, (mk >> 32) as u32);
            let bytes = |v: __m512i, k: usize| -> u8 {
                let a: [u8; 64] = core::mem::transmute(v);
                a[k]
            };
            for band in 0..6 {
                if dm[band] == 0 {
                    continue;
                }
                let d = dm[band].trailing_zeros() as usize;
                let (hf, k) = where_(band, d);
                let k = hf * 32 + k;
                let cs = bytes(cfg, k) as u32;
                let bv = bytes(b, k) as u32;
                let yv = byte_of(target256, 0) as u32;
                let mut out_c = cs.trailing_zeros() as usize;
                for c in 0..6 {
                    if (cs >> c) & 1 == 0 {
                        continue;
                    }
                    let key = ((bytes(lv[c], k) as u32 + (255 - bv) + 1) >> 1).max(1);
                    if key == yv {
                        out_c = c;
                        break;
                    }
                }
                if smaller_first && cs.count_ones() == 2 {
                    let (c1, c2) = (cs.trailing_zeros() as usize, 31 - cs.leading_zeros() as usize);
                    out_c = if bytes(upv[c2], k) > bytes(upv[c1], k) { c2 } else { c1 };
                }
                return Some((band, d, out_c));
            }
            None
        }
    }

    #[inline(never)]
    pub fn choose_vol512_noinline(t: &VolTables, state: &State) -> Option<(usize, usize, usize)> {
        choose_vol512(t, state, false)
    }
    #[inline(never)]
    pub fn choose_vol512_sf_noinline(t: &VolTables, state: &State) -> Option<(usize, usize, usize)> {
        choose_vol512(t, state, true)
    }
}

// research/math: the only change to this vendored file. Builds without AVX-512 (the x86-64-v3
// build used for callgrind) get the AVX2 chooser under the AVX-512 names, so the file compiles.
#[cfg(not(all(target_feature = "avx512bw", target_feature = "avx512bitalg", target_feature = "gfni")))]
pub mod z {
    use super::*;
    pub fn choose_vol512(t: &VolTables, state: &State, smaller_first: bool) -> Option<(usize, usize, usize)> {
        choose_vol(t, state, smaller_first)
    }
    pub fn choose_vol512_noinline(t: &VolTables, state: &State) -> Option<(usize, usize, usize)> {
        choose_vol_noinline(t, state)
    }
    pub fn choose_vol512_sf_noinline(t: &VolTables, state: &State) -> Option<(usize, usize, usize)> {
        choose_vol_sf_noinline(t, state)
    }
}
