//! "Smallest estimated search volume" branching, ported from tdoku pull request #14.
//!
//! Original: https://github.com/t-dillon/tdoku/pull/14, commit e1098a5 by TonyCongqianWang
//! (fork of tdoku, Copyright (c) 2019 Tom Dillon; BSD 2-Clause, `engine/LICENSE-tdoku`),
//! `namespace branch_volume` and `BranchOnConfig` in `src/solver_dpll_triad_simd.cc`.
//! The formula, its fitted constants and the 8-bit log-domain arithmetic are that author's;
//! this file is a translation to Rust over a small 32-byte vector type (`wide_x86.rs`: AVX2,
//! with GFNI and BITALG where the build has them; `wide_wasm.rs`: WebAssembly simd128), so
//! the same decisions are made natively and in the browser.
//!
//! The rule. A decision splits the configurations C (n = |C| >= 2) of a digit in a band into
//! {c} | C \ {c}. It is chosen to minimise the estimated remaining search volume
//!     s = ln(n^-be P+ + ((n-1)/n)^be P-) + g(n) + gR R,     P = prod_j (k_j / n_j)^al,
//! where j runs over the three crossing bands, n_j is the number of configurations of the
//! digit in band j, k_j the number of those still locally compatible with the branch, and R
//! the band's total number of configurations. Constants (fitted by the original author on
//! end-to-end guess counts): al 1.1, be 0.6, g(3) -0.25, g(>=4) -0.1, gR 0.015. All
//! 6 x 9 x 6 candidates are scored at once; ties go to the lowest band, digit, configuration.

use super::wide::W;
use super::State;

/// element (row of the box for horizontal bands, column for vertical) of configuration c in peer p
const ELEM: [[usize; 3]; 6] = [[0, 1, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0], [0, 2, 1], [1, 0, 2]];
/// the other configuration with the same element as c in peer p
const PARTNER: [[usize; 3]; 6] = [[4, 3, 5], [5, 4, 3], [3, 5, 4], [2, 0, 1], [0, 1, 2], [1, 2, 0]];

#[repr(C, align(32))]
#[derive(Clone, Copy)]
pub struct B32(pub [u8; 32]);

const fn bcast(t: [u8; 16]) -> B32 {
    let mut b = [0u8; 32];
    let mut i = 0;
    while i < 32 {
        b[i] = t[i % 16];
        i += 1;
    }
    B32(b)
}

// 8-bit tables (unit 1/24 bit), as in the original:
//   Q[k] = round(24 al log2(6 / k)), Q[0] = 255 ("volume 0")
//   corr[i] = round(24 log2(1 + 2^-((8 i + 3.5) / 24)))   (log-sum-exp correction)
//   fp[n] = round(24 be log2 n), fm[n] = round(24 be log2(n / (n - 1)))
//   g[n] = round(24 / ln 2 * (g(n) - min g))
static Q: B32 = bcast([255, 68, 42, 26, 15, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
static QN: B32 = bcast([0, 68, 42, 26, 15, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
static CORR: B32 = bcast([22, 19, 16, 13, 11, 9, 7, 6, 5, 4, 3, 2, 2, 2, 1, 1]);
static FP: B32 = bcast([0, 0, 14, 23, 29, 33, 37, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
static FM: B32 = bcast([0, 0, 14, 8, 6, 5, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
static G: B32 = bcast([0, 0, 9, 0, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
static VALID: B32 = bcast([0, 0, 255, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0]);

/// configurations that use element e of peer p, as a 6-bit set
const fn using_elem(p: usize, e: usize) -> u8 {
    let mut m = 0u8;
    let mut c = 0;
    while c < 6 {
        if ELEM[c][p] == e {
            m |= 1 << c;
        }
        c += 1;
    }
    m
}

/// lookup table: element set A (3 bits) -> configurations whose element in peer x is in A
const fn compat(x: usize) -> B32 {
    let mut t = [0u8; 16];
    let mut a = 0;
    while a < 8 {
        let mut e = 0;
        while e < 3 {
            if (a >> e) & 1 == 1 {
                t[a] |= using_elem(x, e);
            }
            e += 1;
        }
        a += 1;
    }
    bcast(t)
}
static COMPAT: [B32; 3] = [compat(0), compat(1), compat(2)];
/// USING[p][e] = using_elem(p, e), as constants
const USING: [[u8; 3]; 3] = [
    [using_elem(0, 0), using_elem(0, 1), using_elem(0, 2)],
    [using_elem(1, 0), using_elem(1, 1), using_elem(1, 2)],
    [using_elem(2, 0), using_elem(2, 1), using_elem(2, 2)],
];

const fn pack_ctrl() -> B32 {
    let mut t = [0x80u8; 16];
    t[9] = 0;
    t[10] = 8;
    bcast(t)
}
const fn rep9_mask() -> B32 {
    let mut t = [0u8; 16];
    let mut k = 0;
    while k <= 8 {
        t[k] = 0xff;
        k += 1;
    }
    bcast(t)
}
static PACK_CTRL: B32 = pack_ctrl();
static REP9_MASK: B32 = rep9_mask();

const SEL_CFG: [[usize; 6]; 2] = [[0, 1, 2, 3, 4, 5], [0, 1, 2, 3, 4, 5]];
const SEL_ROW02: [[usize; 6]; 2] = [[0, 1, 2, 0, 0, 0], [0, 1, 2, 0, 0, 0]];
const SEL_C02: [[usize; 6]; 2] = [[0, 2, 4, 0, 0, 0], [0, 2, 4, 0, 0, 0]];
const SEL_R1C1: [[usize; 6]; 2] = [[0, 1, 2, 0, 0, 0], [1, 3, 5, 0, 0, 0]];

/// GFNI path: per lane, low bytes of elements sel[l][k] to qword byte 7 - k, high bytes to 15 - k
const fn transpose_ctrl(sel: [[usize; 6]; 2], count: usize) -> B32 {
    let mut b = [0x80u8; 32];
    let mut lane = 0;
    while lane < 2 {
        let mut k = 0;
        while k < count {
            b[lane * 16 + 7 - k] = (2 * sel[lane][k]) as u8;
            b[lane * 16 + 15 - k] = (2 * sel[lane][k] + 1) as u8;
            k += 1;
        }
        lane += 1;
    }
    B32(b)
}
/// shuffle path: per lane, element sel[l][k]'s low byte to bytes 0..7, high byte to 8..15
const fn expand_ctrl(sel: [[usize; 6]; 2], k: usize) -> B32 {
    let mut b = [0u8; 32];
    let mut lane = 0;
    while lane < 2 {
        let mut i = 0;
        while i < 16 {
            b[lane * 16 + i] = (2 * sel[lane][k] + (i >= 8) as usize) as u8;
            i += 1;
        }
        lane += 1;
    }
    B32(b)
}

/// Shuffle controls for one kind of transpose: `gf` for the GFNI path, `ex[k]` otherwise.
#[allow(dead_code)]
struct Tr<const N: usize> {
    gf: B32,
    ex: [B32; N],
}
const fn tr<const N: usize>(sel: [[usize; 6]; 2]) -> Tr<N> {
    let mut ex = [B32([0; 32]); N];
    let mut k = 0;
    while k < N {
        ex[k] = expand_ctrl(sel, k);
        k += 1;
    }
    Tr { gf: transpose_ctrl(sel, N), ex }
}
static TR_CFG: Tr<6> = tr(SEL_CFG);
static TR_ROW02: Tr<3> = tr(SEL_ROW02);
static TR_C02: Tr<3> = tr(SEL_C02);
static TR_R1C1: Tr<3> = tr(SEL_R1C1);
#[allow(dead_code)]
static BITSEL: B32 = bcast([1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128]);

/// x holds 16 x u16 digit sets; byte d (digit) of each lane of the result has bit k set iff
/// digit d is in the k-th selected element of that lane
#[inline(always)]
fn transpose<const N: usize>(x: W, t: &Tr<N>) -> W {
    #[cfg(all(target_arch = "x86_64", target_feature = "gfni"))]
    {
        x.shuffle(W::load(&t.gf)).gf_transpose()
    }
    #[cfg(not(all(target_arch = "x86_64", target_feature = "gfni")))]
    {
        let bitsel = W::load(&BITSEL);
        let mut acc = W::zero();
        for k in 0..N {
            let sel = x.shuffle(W::load(&t.ex[k])).and(bitsel);
            acc = acc.or(sel.cmpeq8(bitsel).and(W::splat8(1 << k)));
        }
        acc
    }
}

/// log-sum-exp in "minus log" units: min(a, b) - corr(|a - b| >> 3), no correction for D >= 128
#[inline(always)]
fn lse(a: W, b: W) -> W {
    let (mn, mx) = (a.min8(b), a.max8(b));
    mn.subs8(W::load(&CORR).lookup32(mx.sub8(mn).shr8_3()))
}

/// band-pair vectors [h_x | v_x] use bytes 0..8 of each lane; three of them are packed into two:
/// a = [x0 digits 0..7 | x1 digits 0..7], b = [x2 digits 0..8 | x0 digit 8 | x1 digit 8 | 0..]
#[inline(always)]
fn pack(x0: W, x1: W, x2: W) -> (W, W) {
    (W::unpacklo64(x0, x1), x2.or(W::unpackhi64(x0, x1).shuffle(W::load(&PACK_CTRL))))
}

/// byte of (band b, digit d) in the packed layout: (half, index)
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

/// one packed half: per byte the best branch LSE over the digit's configurations, and per
/// configuration its value (for the final choice of the configuration)
#[inline(always)]
fn half<const SF: bool>(e: &[[W; 3]; 3], cfg: W, n: W, lv: &mut [W; 6], upv: &mut [W; 6]) -> W {
    let zero = W::zero();
    let ff = W::splat8(0xff);
    let q = W::load(&Q);
    let mut member = [zero; 6];
    let mut nonmember = [zero; 6];
    for c in 0..6 {
        nonmember[c] = cfg.and(W::splat8(1 << c)).cmpeq8(zero);
        member[c] = nonmember[c].xor(ff);
    }
    let fp = W::load(&FP).shuffle(n);
    let fm = W::load(&FM).shuffle(n);
    // per peer: Q of the + sets (one element) and of the - sets (unions over the used elements:
    // X_e = all used elements but e, T = all used elements)
    let mut qp = [[zero; 3]; 3];
    let mut qx = [[zero; 3]; 3];
    let mut qt = [zero; 3];
    for p in 0..3 {
        let mut m = [zero; 3];
        for el in 0..3 {
            qp[p][el] = q.shuffle(e[p][el].pop8());
            if p == 0 {
                qp[p][el] = qp[p][el].adds8(fp); // own-band fraction, folded in
            }
            let unused = cfg.and(W::splat8(USING[p][el])).cmpeq8(zero);
            m[el] = e[p][el].and_not(unused);
        }
        let x0 = m[1].or(m[2]);
        let x1 = m[0].or(m[2]);
        let x2 = m[0].or(m[1]);
        let tt = x0.or(m[0]);
        qx[p][0] = q.shuffle(x0.pop8());
        qx[p][1] = q.shuffle(x1.pop8());
        qx[p][2] = q.shuffle(x2.pop8());
        qt[p] = q.shuffle(tt.pop8());
        if p == 0 {
            for el in 0..3 {
                qx[p][el] = qx[p][el].adds8(fm);
            }
            qt[p] = qt[p].adds8(fm);
        }
    }
    let mut lmax = zero;
    for c in 0..6 {
        let (mut up, mut um) = (zero, zero);
        for p in 0..3 {
            let el = ELEM[c][p];
            // - branch: |T| if c's partner in peer p is in C (it keeps element e used), else |X_e|;
            // Q(T) <= Q(X_e), so the choice is a min with Q(T) masked off when the partner is absent
            let qm = qx[p][el].min8(qt[p].or(nonmember[PARTNER[c][p]]));
            up = if p == 0 { qp[p][el] } else { up.adds8(qp[p][el]) };
            um = if p == 0 { qm } else { um.adds8(qm) };
        }
        let l = lse(up, um).and(member[c]);
        if SF {
            upv[c] = up;
        }
        lv[c] = l;
        lmax = lmax.max8(l);
    }
    lmax
}

/// The round-2 chooser: `apex`'s default (`Config::BASE.chooser` 0; not in AVX2-only builds, D53) and the reference of
/// the equivalence check (`_cvk`). Same decisions as [`choose`] (`_cv1`).
///
/// `SF` ("smaller first", from research/heuristics, idea 4): the two splits of a digit with
/// exactly two configurations are the same split, so return the configuration whose
/// assert arm has the smaller estimated volume; the caller asserts it first. PR #14 itself
/// returns the lower configuration (`SF = false`).
#[inline(always)]
pub(super) fn choose_v0<const SF: bool>(state: &State) -> Option<(usize, usize, usize)> {
    let zero = W::zero();
    let ff = W::splat8(0xff);
    // configuration sets and sizes per digit, [h_x | v_x]
    let mut cfg = [zero; 3];
    let mut n = [zero; 3];
    for x in 0..3 {
        let r = W::from_halves(state.bands[0][x].configurations, state.bands[1][x].configurations);
        cfg[x] = transpose(r, &TR_CFG);
        n[x] = cfg[x].pop8();
    }
    let (cfg_a, cfg_b) = pack(cfg[0], cfg[1], cfg[2]);
    let (n_a, n_b) = pack(n[0], n[1], n[2]);
    let valid = W::load(&VALID);
    let (valid_a, valid_b) = (valid.shuffle(n_a), valid.shuffle(n_b));
    if valid_a.or(valid_b).is_zero() {
        return None;
    }

    // per box: row sets of the columns [R0 | R2], [R1 | C1] and column sets [C0 | C2] (byte d =
    // set of positions holding digit d); then the crossing-compatible sets E[x][p][e] of band
    // pair x at peer p, element e: [configs of v_p compatible with row e of box (x, p) | of h_p
    // with column e of (p, x)]
    let mut r02 = [zero; 9];
    let mut c02 = [zero; 9];
    let mut rc1 = [zero; 9];
    for b in 0..9 {
        let cells = W::from_v16(state.boxen[b]);
        r02[b] = transpose(cells, &TR_ROW02);
        c02[b] = transpose(cells.perm_c02(), &TR_C02);
        rc1[b] = transpose(cells.perm_r1c1(), &TR_R1C1);
    }
    let mut e = [[[zero; 3]; 3]; 3];
    for p in 0..3 {
        let mask = cfg[p].swap(); // [v_p | h_p]
        for x in 0..3 {
            let (hb, vb) = (x * 3 + p, p * 3 + x);
            let i0 = W::lo_lo(r02[hb], c02[vb]);
            let i2 = W::hi_hi(r02[hb], c02[vb]);
            let i1 = W::lo_hi(rc1[hb], rc1[vb]);
            let t = W::load(&COMPAT[x]);
            e[x][p][0] = mask.and(t.shuffle(i0));
            e[x][p][1] = mask.and(t.shuffle(i1));
            e[x][p][2] = mask.and(t.shuffle(i2));
        }
    }
    // band term R >> 1 per byte (the original's (R * 8) >> 4), R = sum of the band's n
    let rep9 = W::load(&REP9_MASK);
    let mut rtx = [zero; 3];
    for x in 0..3 {
        let (rl, rh) = n[x].lane_sums();
        rtx[x] = W::set_lanes8((rl >> 1) as u8, (rh >> 1) as u8).and(rep9);
    }
    let (rt_a, rt_b) = pack(rtx[0], rtx[1], rtx[2]);
    // crossing normalisation sum_j Q[n_j]: the same for all bands of an orientation
    let qn_t = W::load(&QN);
    let qn = qn_t.shuffle(n[0]).add8(qn_t.shuffle(n[1])).add8(qn_t.shuffle(n[2]));
    let nsw = qn.swap();
    let (nn_a, nn_b) = pack(nsw, nsw, nsw);
    let mut ea = [[zero; 3]; 3];
    let mut eb = [[zero; 3]; 3];
    for p in 0..3 {
        for el in 0..3 {
            let (a, b) = pack(e[0][p][el], e[1][p][el], e[2][p][el]);
            ea[p][el] = a;
            eb[p][el] = b;
        }
    }
    let mut lva = [zero; 6];
    let mut lvb = [zero; 6];
    let mut upa = [zero; 6];
    let mut upb = [zero; 6];
    let la = half::<SF>(&ea, cfg_a, n_a, &mut lva, &mut upa);
    let lb = half::<SF>(&eb, cfg_b, n_b, &mut lvb, &mut upb);

    // key (maximised): max(1, avg(L, 255 - B)), B = normalisation + g(n) + band term
    let g = W::load(&G);
    let one = W::splat8(1);
    let ba = nn_a.adds8(g.shuffle(n_a)).adds8(rt_a);
    let bb = nn_b.adds8(g.shuffle(n_b)).adds8(rt_b);
    let ya = la.avg8(ba.xor(ff)).max8(one).and(valid_a);
    let yb = lb.avg8(bb.xor(ff)).max8(one).and(valid_b);
    let y = ya.max8(yb).hmax8();
    let target = W::splat8(y);
    let ma = ya.cmpeq8(target).movemask8();
    let mb = yb.cmpeq8(target).movemask8();
    let dm: [u32; 6] = [
        (ma & 0xff) | ((mb >> 9 & 1) << 8),
        (ma >> 8 & 0xff) | ((mb >> 10 & 1) << 8),
        mb & 0x1ff,
        (ma >> 16 & 0xff) | ((mb >> 25 & 1) << 8),
        (ma >> 24 & 0xff) | ((mb >> 26 & 1) << 8),
        mb >> 16 & 0x1ff,
    ];
    for b in 0..6 {
        if dm[b] == 0 {
            continue;
        }
        let d = dm[b].trailing_zeros() as usize;
        let (hf, k) = where_(b, d);
        let cs = (if hf == 1 { cfg_b } else { cfg_a }).to_bytes()[k] as u32;
        let bv = (if hf == 1 { bb } else { ba }).to_bytes()[k] as u32;
        let lv = if hf == 1 { &lvb } else { &lva };
        let mut out_c = cs.trailing_zeros() as usize;
        for c in 0..6 {
            // the lowest configuration reaching the key
            if cs >> c & 1 == 0 {
                continue;
            }
            let key = (lv[c].to_bytes()[k] as u32 + (255 - bv) + 1) >> 1;
            if key.max(1) == y as u32 {
                out_c = c;
                break;
            }
        }
        if SF && cs.count_ones() == 2 {
            let up = if hf == 1 { &upb } else { &upa };
            let (c1, c2) = (cs.trailing_zeros() as usize, 31 - cs.leading_zeros() as usize);
            // cs is a set of the 6 configurations with two members
            index_hint!(c1 < c2 && c2 < 6);
            out_c = if up[c2].to_bytes()[k] > up[c1].to_bytes()[k] { c2 } else { c1 };
        }
        return Some((b, d, out_c));
    }
    None // unreachable
}

// ---------------------------------------------------------------------------------------
// Round-3 chooser: the same arithmetic as `choose_v0` (identical choices), with fewer
// instructions and fewer values live at once:
//  - each packed half accumulates its six configurations' + / - sums peer by peer, so the
//    21 Q vectors of a half are never all live (fewer stack spills);
//  - popcounts of bytes below 64 skip one mask (AVX2 without BITALG);
//  - without GFNI the six-element configuration transposes use a SWAR 8x8 bit transpose
//    (19 operations instead of 30);
//  - the band term R >> 1 stays in vector registers.

/// per lane: element sel[l][k]'s low byte to qword byte k, its high byte to byte 8 + k
#[allow(dead_code)]
const fn swar_ctrl(sel: [[usize; 6]; 2], count: usize) -> B32 {
    let mut b = [0x80u8; 32];
    let mut lane = 0;
    while lane < 2 {
        let mut k = 0;
        while k < count {
            b[lane * 16 + k] = (2 * sel[lane][k]) as u8;
            b[lane * 16 + 8 + k] = (2 * sel[lane][k] + 1) as u8;
            k += 1;
        }
        lane += 1;
    }
    B32(b)
}
#[allow(dead_code)]
static SWAR_CFG: B32 = swar_ctrl(SEL_CFG, 6);
/// byte 0 of each lane to bytes 0..8, 0 elsewhere
static BCAST9: B32 = bcast([0, 0, 0, 0, 0, 0, 0, 0, 0, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80]);

/// Transpose controls with rows given per lane (`rows[lane][r]` = element of that lane for
/// row r of the 8x8 bit matrix, NO = empty row): the GFNI matrix wants row r at qword byte
/// 7 - r, the SWAR transpose at byte r. Byte d of the result has bit r set iff digit d is in
/// the element of row r.
const NO: u8 = 0xff;
#[allow(dead_code)]
const fn rows_ctrl(rows: [[u8; 8]; 2]) -> B32 {
    let gf = cfg!(all(target_arch = "x86_64", target_feature = "gfni"));
    let mut b = [0x80u8; 32];
    let mut lane = 0;
    while lane < 2 {
        let mut r = 0;
        while r < 8 {
            let el = rows[lane][r];
            if el != NO {
                let pos = if gf { 7 - r } else { r };
                b[lane * 16 + pos] = 2 * el;
                b[lane * 16 + 8 + pos] = 2 * el + 1;
            }
            r += 1;
        }
        lane += 1;
    }
    B32(b)
}
/// box cells (element 4 i + j = cell (i, j)): lane 0 rows 0..2 = row 0, rows 4..6 = row 1;
/// lane 1 (elements 8..15) rows 0..2 = row 2
#[cfg(target_arch = "x86_64")]
static RS_CTRL: B32 = rows_ctrl([[0, 1, 2, NO, 4, 5, 6, NO], [0, 1, 2, NO, NO, NO, NO, NO]]);
/// after `perm_c02` (lane 0 = cells 0, 1, 4, 5, 8, 9, lane 1 = cells 2, 3, 6, 7, 10, 11):
/// lane 0 rows 0..2 = column 0, rows 4..6 = column 1; lane 1 rows 0..2 = column 2
#[cfg(target_arch = "x86_64")]
static CS_CTRL: B32 = rows_ctrl([[0, 2, 4, NO, 1, 3, 5, NO], [0, 2, 4, NO, NO, NO, NO, NO]]);

/// 8x8 bit transposes of the rows chosen by `ctrl` (see `rows_ctrl`)
#[cfg(target_arch = "x86_64")]
#[inline(always)]
fn transpose_rows(x: W, ctrl: &B32) -> W {
    let y = x.shuffle(W::load(ctrl));
    #[cfg(all(target_arch = "x86_64", target_feature = "gfni"))]
    {
        y.gf_transpose()
    }
    #[cfg(not(all(target_arch = "x86_64", target_feature = "gfni")))]
    {
        y.transpose8x8()
    }
}

/// the configuration transpose (six elements)
#[inline(always)]
fn transpose_cfg(x: W) -> W {
    #[cfg(all(target_arch = "x86_64", not(target_feature = "gfni")))]
    {
        x.shuffle(W::load(&SWAR_CFG)).transpose8x8()
    }
    #[cfg(not(all(target_arch = "x86_64", not(target_feature = "gfni"))))]
    {
        transpose(x, &TR_CFG)
    }
}

/// one peer's contribution to a half: the + and - sums of the six configurations (`half`'s
/// inner loop body for peer `P`; a const parameter so that every array index is static)
#[inline(always)]
fn peer<const P: usize>(e: &[W; 3], cfg: W, nonmember: &[W; 6], fp: W, fm: W, up: &mut [W; 6], um: &mut [W; 6]) {
    let zero = W::zero();
    let q = W::load(&Q);
    let mut qp = [zero; 3];
    let mut m = [zero; 3];
    for el in 0..3 {
        qp[el] = q.shuffle(e[el].pop8_small());
        if P == 0 {
            qp[el] = qp[el].adds8(fp);
        }
        let unused = cfg.and(W::splat8(USING[P][el])).cmpeq8(zero);
        m[el] = e[el].and_not(unused);
    }
    let x0 = m[1].or(m[2]);
    let x1 = m[0].or(m[2]);
    let x2 = m[0].or(m[1]);
    let tt = x0.or(m[0]);
    let mut qx = [q.shuffle(x0.pop8_small()), q.shuffle(x1.pop8_small()), q.shuffle(x2.pop8_small())];
    let mut qt = q.shuffle(tt.pop8_small());
    if P == 0 {
        for el in 0..3 {
            qx[el] = qx[el].adds8(fm);
        }
        qt = qt.adds8(fm);
    }
    for c in 0..6 {
        let el = ELEM[c][P];
        let qm = qx[el].min8(qt.or(nonmember[PARTNER[c][P]]));
        if P == 0 {
            up[c] = qp[el];
            um[c] = qm;
        } else {
            up[c] = up[c].adds8(qp[el]);
            um[c] = um[c].adds8(qm);
        }
    }
}

/// The crossing-compatible sets E[x][p][e] of `choose_v0`, packed per (p, e) into the two
/// halves. x86: per box two transposes with two sets each, the second set in the high nibble
/// (bits 3 and 7 stay clear, so the nibbles index COMPAT directly): rs = [R0 + R1 << 4 | R2],
/// cs = [C0 + C1 << 4 | C2].
#[cfg(target_arch = "x86_64")]
#[inline(always)]
fn crossing_sets(state: &State, cfg: &[W; 3]) -> ([[W; 3]; 3], [[W; 3]; 3]) {
    let zero = W::zero();
    let mut rs = [zero; 9];
    let mut cs = [zero; 9];
    for b in 0..9 {
        let cells = W::from_v16(state.boxen[b]);
        rs[b] = transpose_rows(cells, &RS_CTRL);
        cs[b] = transpose_rows(cells.perm_c02(), &CS_CTRL);
    }
    let mut ea = [[zero; 3]; 3];
    let mut eb = [[zero; 3]; 3];
    for p in 0..3 {
        let mask = cfg[p].swap(); // [v_p | h_p]
        let mut e = [[zero; 3]; 3];
        for x in 0..3 {
            let (hb, vb) = (x * 3 + p, p * 3 + x);
            let i01 = W::lo_lo(rs[hb], cs[vb]);
            let i2 = W::hi_hi(rs[hb], cs[vb]);
            let i1 = i01.shr16_4();
            let t = W::load(&COMPAT[x]);
            e[0][x] = mask.and(t.shuffle(i01.idx_lo()));
            e[1][x] = mask.and(t.shuffle(i1));
            e[2][x] = mask.and(t.shuffle(i2));
        }
        for el in 0..3 {
            let (a, b) = pack(e[el][0], e[el][1], e[el][2]);
            ea[p][el] = a;
            eb[p][el] = b;
        }
    }
    (ea, eb)
}

/// The same with `choose_v0`'s transposes (simd128 has no cheap 8x8 bit transpose).
#[cfg(not(target_arch = "x86_64"))]
#[inline(always)]
fn crossing_sets(state: &State, cfg: &[W; 3]) -> ([[W; 3]; 3], [[W; 3]; 3]) {
    let zero = W::zero();
    let mut r02 = [zero; 9];
    let mut c02 = [zero; 9];
    let mut rc1 = [zero; 9];
    for b in 0..9 {
        let cells = W::from_v16(state.boxen[b]);
        r02[b] = transpose(cells, &TR_ROW02);
        c02[b] = transpose(cells.perm_c02(), &TR_C02);
        rc1[b] = transpose(cells.perm_r1c1(), &TR_R1C1);
    }
    let mut ea = [[zero; 3]; 3];
    let mut eb = [[zero; 3]; 3];
    for p in 0..3 {
        let mask = cfg[p].swap();
        let mut e = [[zero; 3]; 3];
        for x in 0..3 {
            let (hb, vb) = (x * 3 + p, p * 3 + x);
            let t = W::load(&COMPAT[x]);
            e[0][x] = mask.and(t.shuffle(W::lo_lo(r02[hb], c02[vb])));
            e[1][x] = mask.and(t.shuffle(W::lo_hi(rc1[hb], rc1[vb])));
            e[2][x] = mask.and(t.shuffle(W::hi_hi(r02[hb], c02[vb])));
        }
        for el in 0..3 {
            let (a, b) = pack(e[el][0], e[el][1], e[el][2]);
            ea[p][el] = a;
            eb[p][el] = b;
        }
    }
    (ea, eb)
}

/// `half` with the sums over the three peers accumulated peer by peer
#[inline(always)]
fn half2<const SF: bool>(e: &[[W; 3]; 3], cfg: W, n: W, lv: &mut [W; 6], upv: &mut [W; 6]) -> W {
    let zero = W::zero();
    let mut nonmember = [zero; 6];
    for c in 0..6 {
        nonmember[c] = cfg.and(W::splat8(1 << c)).cmpeq8(zero);
    }
    let fp = W::load(&FP).shuffle(n);
    let fm = W::load(&FM).shuffle(n);
    let mut up = [zero; 6];
    let mut um = [zero; 6];
    peer::<0>(&e[0], cfg, &nonmember, fp, fm, &mut up, &mut um);
    peer::<1>(&e[1], cfg, &nonmember, fp, fm, &mut up, &mut um);
    peer::<2>(&e[2], cfg, &nonmember, fp, fm, &mut up, &mut um);
    let mut lmax = zero;
    for c in 0..6 {
        let l = lse(up[c], um[c]).and_not(nonmember[c]);
        if SF {
            upv[c] = up[c];
        }
        lv[c] = l;
        lmax = lmax.max8(l);
    }
    lmax
}

/// The split to branch on: (band 0..6, digit 0..9, configuration 0..6), or None if every band is fixed.
///
/// `SF` ("smaller first", from research/heuristics, idea 4): the two splits of a digit with
/// exactly two configurations are the same split, so return the configuration whose
/// assert arm has the smaller estimated volume; the caller asserts it first. PR #14 itself
/// returns the lower configuration (`SF = false`).
#[inline(always)]
pub(super) fn choose<const SF: bool>(state: &State) -> Option<(usize, usize, usize)> {
    let zero = W::zero();
    let ff = W::splat8(0xff);
    let mut cfg = [zero; 3];
    let mut n = [zero; 3];
    for x in 0..3 {
        let r = W::from_halves(state.bands[0][x].configurations, state.bands[1][x].configurations);
        cfg[x] = transpose_cfg(r);
        n[x] = cfg[x].pop8_small();
    }
    let (cfg_a, cfg_b) = pack(cfg[0], cfg[1], cfg[2]);
    let (n_a, n_b) = pack(n[0], n[1], n[2]);
    let valid = W::load(&VALID);
    let (valid_a, valid_b) = (valid.shuffle(n_a), valid.shuffle(n_b));
    if valid_a.or(valid_b).is_zero() {
        return None;
    }

    let (ea, eb) = crossing_sets(state, &cfg);
    let bc9 = W::load(&BCAST9);
    let mut rtx = [zero; 3];
    for x in 0..3 {
        rtx[x] = n[x].lane_sum_half(bc9);
    }
    let (rt_a, rt_b) = pack(rtx[0], rtx[1], rtx[2]);
    let qn_t = W::load(&QN);
    let qn = qn_t.shuffle(n[0]).add8(qn_t.shuffle(n[1])).add8(qn_t.shuffle(n[2]));
    let nsw = qn.swap();
    let (nn_a, nn_b) = pack(nsw, nsw, nsw);
    let mut lva = [zero; 6];
    let mut lvb = [zero; 6];
    let mut upa = [zero; 6];
    let mut upb = [zero; 6];
    let la = half2::<SF>(&ea, cfg_a, n_a, &mut lva, &mut upa);
    let lb = half2::<SF>(&eb, cfg_b, n_b, &mut lvb, &mut upb);

    let g = W::load(&G);
    let one = W::splat8(1);
    let ba = nn_a.adds8(g.shuffle(n_a)).adds8(rt_a);
    let bb = nn_b.adds8(g.shuffle(n_b)).adds8(rt_b);
    let ya = la.avg8(ba.xor(ff)).max8(one).and(valid_a);
    let yb = lb.avg8(bb.xor(ff)).max8(one).and(valid_b);
    let y = ya.max8(yb).hmax8();
    let target = W::splat8(y);
    let ma = ya.cmpeq8(target).movemask8();
    let mb = yb.cmpeq8(target).movemask8();
    let dm: [u32; 6] = [
        (ma & 0xff) | ((mb >> 9 & 1) << 8),
        (ma >> 8 & 0xff) | ((mb >> 10 & 1) << 8),
        mb & 0x1ff,
        (ma >> 16 & 0xff) | ((mb >> 25 & 1) << 8),
        (ma >> 24 & 0xff) | ((mb >> 26 & 1) << 8),
        mb >> 16 & 0x1ff,
    ];
    for b in 0..6 {
        if dm[b] == 0 {
            continue;
        }
        let d = dm[b].trailing_zeros() as usize;
        let (hf, k) = where_(b, d);
        let cs = (if hf == 1 { cfg_b } else { cfg_a }).to_bytes()[k] as u32;
        let bv = (if hf == 1 { bb } else { ba }).to_bytes()[k] as u32;
        let lv = if hf == 1 { &lvb } else { &lva };
        let mut out_c = cs.trailing_zeros() as usize;
        for c in 0..6 {
            if cs >> c & 1 == 0 {
                continue;
            }
            let key = (lv[c].to_bytes()[k] as u32 + (255 - bv) + 1) >> 1;
            if key.max(1) == y as u32 {
                out_c = c;
                break;
            }
        }
        if SF && cs.count_ones() == 2 {
            let up = if hf == 1 { &upb } else { &upa };
            let (c1, c2) = (cs.trailing_zeros() as usize, 31 - cs.leading_zeros() as usize);
            // cs is a set of the 6 configurations with two members
            index_hint!(c1 < c2 && c2 < 6);
            out_c = if up[c2].to_bytes()[k] > up[c1].to_bytes()[k] { c2 } else { c1 };
        }
        return Some((b, d, out_c));
    }
    None // unreachable
}

// ---------------------------------------------------------------------------------------
// Engine: the tdoku port's state and propagation with the volume rule at every node
// (PR #14's default configuration). The reference point for the hard datasets.

use super::{band_eliminate, extract_solution, init_vanilla_by_band, A8, V8};
use crate::{Solver, Stats};

pub(super) static CONFIG_LANE: [A8; 6] = {
    let mut t = [A8([0; 8]); 6];
    let mut c = 0;
    while c < 6 {
        t[c].0[c] = 0xffff;
        c += 1;
    }
    t
};

pub struct Volume {
    solution: State,
    limit: u32,
    num_solutions: u32,
    stats: Stats,
}

impl Default for Volume {
    fn default() -> Self {
        Self::new()
    }
}

impl Volume {
    pub fn new() -> Self {
        Volume { solution: State::new(), limit: 1, num_solutions: 0, stats: Stats::default() }
    }

    /// Branch on asserting vs eliminating configuration `config` of `digit` in the band.
    fn branch_on_config<const VERTICAL: usize>(&mut self, band_idx: usize, digit: usize, config: usize, state: &mut State) {
        // from the volume choosers: one of the 6 configurations of a band of 0..3
        index_hint!(config < 6 && band_idx < 3 && digit < 9);
        let lane = V8::load(&CONFIG_LANE[config]);
        let value_configurations = state.bands[VERTICAL][band_idx].configurations.and(V8::splat(1 << digit));
        self.stats.branch_nodes += 1;
        self.stats.candidates_tried += 1;
        let mut state_copy = *state;
        let b = &mut state_copy.bands[VERTICAL][band_idx];
        b.eliminations = b.eliminations.or(value_configurations.and_not(lane));
        if band_eliminate::<VERTICAL>(&mut state_copy, band_idx, 0) {
            self.count_solutions(&mut state_copy);
            if self.num_solutions == self.limit {
                return;
            }
        }
        self.stats.candidates_tried += 1;
        let b = &mut state.bands[VERTICAL][band_idx];
        b.eliminations = b.eliminations.or(value_configurations.and(lane));
        if band_eliminate::<VERTICAL>(state, band_idx, 0) {
            self.count_solutions(state);
        }
    }

    fn count_solutions(&mut self, state: &mut State) {
        // the round-3 kernel (identical choices to `choose_v0`): the differential test runs it on every puzzle
        match choose::<false>(state) {
            None => {
                self.num_solutions += 1;
                if self.num_solutions == 1 {
                    self.solution = *state;
                }
            }
            Some((band, digit, config)) if band < 3 => self.branch_on_config::<0>(band, digit, config, state),
            Some((band, digit, config)) => self.branch_on_config::<1>(band - 3, digit, config, state),
        }
    }
}

impl Solver for Volume {
    fn name(&self) -> &'static str {
        "tdoku_volume"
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
