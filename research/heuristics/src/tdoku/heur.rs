//! Branching-rule laboratory on top of the tdoku port's propagation state.
//!
//! The "PR #14" rules here (`Rule::Pr8`, the float formula `Rule::Fl`, the tables Q/QN/CORR/
//! FP/FM/G and K_ELEM/K_PARTNER) are a scalar re-implementation of `namespace branch_volume`
//! of tdoku pull request #14 (https://github.com/t-dillon/tdoku/pull/14, commit e1098a5,
//! author TonyCongqianWang, BSD 2-Clause, a fork of tdoku (c) 2019 Tom Dillon).
//! Everything else in this file is ours.
#![allow(dead_code)]

use super::*;

/// element (row of the box for horizontal bands, column for vertical) of configuration c in peer p
pub const K_ELEM: [[usize; 3]; 6] = [[0, 1, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0], [0, 2, 1], [1, 0, 2]];
/// the other configuration with the same element as c in peer p
pub const K_PARTNER: [[usize; 3]; 6] = [[4, 3, 5], [5, 4, 3], [3, 5, 4], [2, 0, 1], [0, 1, 2], [1, 2, 0]];

const fn using_tab() -> [[u8; 3]; 3] {
    let mut t = [[0u8; 3]; 3];
    let mut p = 0;
    while p < 3 {
        let mut c = 0;
        while c < 6 {
            t[p][K_ELEM[c][p]] |= 1 << c;
            c += 1;
        }
        p += 1;
    }
    t
}
/// USING[p][e]: configurations that use element e in peer p
pub const USING: [[u8; 3]; 3] = using_tab();
const fn compat_tab() -> [[u8; 8]; 3] {
    let mut t = [[0u8; 8]; 3];
    let mut p = 0;
    while p < 3 {
        let mut a = 0;
        while a < 8 {
            let mut e = 0;
            while e < 3 {
                if (a >> e) & 1 == 1 {
                    t[p][a] |= USING[p][e];
                }
                e += 1;
            }
            a += 1;
        }
        p += 1;
    }
    t
}
/// COMPAT[p][A]: configurations whose element in peer p lies in the set A
pub const COMPAT: [[u8; 8]; 3] = compat_tab();

// PR #14 8-bit tables (unit 1/24 bit)
const Q: [u8; 7] = [255, 68, 42, 26, 15, 7, 0];
const QN: [u8; 7] = [0, 68, 42, 26, 15, 7, 0];
const CORR: [u8; 16] = [22, 19, 16, 13, 11, 9, 7, 6, 5, 4, 3, 2, 2, 2, 1, 1];
const FP: [u8; 7] = [0, 0, 14, 23, 29, 33, 37];
const FM: [u8; 7] = [0, 0, 14, 8, 6, 5, 4];
const G: [u8; 7] = [0, 0, 9, 0, 5, 5, 5];

/// Scalar view of a state: per (band, digit) configuration sets and the crossing-compatible sets.
#[derive(Clone)]
pub struct Feat {
    pub cfg: [[u8; 9]; 6],
    pub n: [[u8; 9]; 6],
    /// e[b][p][e][d]: configurations of digit d in the band crossing band b at peer p that put the
    /// digit, inside the shared box, on a cell of element e of band b where it is still a candidate
    pub e: [[[[u8; 9]; 3]; 3]; 6],
    pub r: [u32; 6],
    pub boxes: [[u16; 16]; 9],
}

impl Feat {
    pub fn new(state: &State) -> Feat {
        let mut f = Feat { cfg: [[0; 9]; 6], n: [[0; 9]; 6], e: [[[[0; 9]; 3]; 3]; 6], r: [0; 6], boxes: [[0; 16]; 9] };
        for b in 0..6 {
            let a = state.bands[b / 3][b % 3].configurations.to_array();
            for c in 0..6 {
                for d in 0..9 {
                    if (a[c] >> d) & 1 == 1 {
                        f.cfg[b][d] |= 1 << c;
                    }
                }
            }
            for d in 0..9 {
                f.n[b][d] = f.cfg[b][d].count_ones() as u8;
                f.r[b] += f.n[b][d] as u32;
            }
        }
        for bx in 0..9 {
            f.boxes[bx] = state.boxen[bx].to_array();
        }
        for x in 0..3 {
            for p in 0..3 {
                let cells = &f.boxes[x * 3 + p];
                for e in 0..3 {
                    for d in 0..9 {
                        let mut a = 0usize;
                        for c in 0..3 {
                            if (cells[4 * e + c] >> d) & 1 == 1 {
                                a |= 1 << c;
                            }
                        }
                        f.e[x][p][e][d] = f.cfg[3 + p][d] & COMPAT[x][a];
                    }
                }
                let cells = &f.boxes[p * 3 + x];
                for e in 0..3 {
                    for d in 0..9 {
                        let mut a = 0usize;
                        for r in 0..3 {
                            if (cells[4 * r + e] >> d) & 1 == 1 {
                                a |= 1 << r;
                            }
                        }
                        f.e[3 + x][p][e][d] = f.cfg[p][d] & COMPAT[x][a];
                    }
                }
            }
        }
        f
    }
    /// crossing band of band b at peer p
    #[inline]
    pub fn cross(b: usize, p: usize) -> usize {
        if b < 3 {
            3 + p
        } else {
            p
        }
    }
    /// (k+ per peer, k- per peer, n_j per peer) of the split {c} | C\{c} of (b, d)
    #[inline]
    pub fn counts(&self, b: usize, d: usize, c: usize) -> ([u32; 3], [u32; 3], [u32; 3]) {
        let cfg = self.cfg[b][d];
        let (mut kp, mut km, mut nj) = ([0u32; 3], [0u32; 3], [0u32; 3]);
        for p in 0..3 {
            let e = K_ELEM[c][p];
            kp[p] = self.e[b][p][e][d].count_ones();
            let mut u = 0u8;
            for e2 in 0..3 {
                let used = cfg & USING[p][e2] != 0;
                let keep = e2 != e || (cfg >> K_PARTNER[c][p]) & 1 == 1;
                if used && keep {
                    u |= self.e[b][p][e2][d];
                }
            }
            km[p] = u.count_ones();
            nj[p] = self.n[Self::cross(b, p)][d] as u32;
        }
        (kp, km, nj)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Choice {
    /// 0 band decision (b, d, c); 1 cell decision (b = cell, d = mask to assert)
    pub kind: u8,
    pub b: u8,
    pub d: u16,
    pub c: u8,
    pub vplus: f32,
    pub vminus: f32,
}

fn lse8(a: u8, b: u8) -> u8 {
    let mn = a.min(b);
    let d = a.max(b) - mn;
    let corr = if d < 128 { CORR[(d >> 3) as usize] } else { 0 };
    mn.saturating_sub(corr)
}

/// Exact scalar replica of PR #14's `branch_volume::Choose` (8-bit log arithmetic, ties to the
/// lowest band, digit, configuration).
pub fn choose_pr8(f: &Feat) -> Option<Choice> {
    choose_pr8_key(f).map(|x| x.0)
}
pub fn choose_pr8_key(f: &Feat) -> Option<(Choice, u8)> {
    let mut best_key = 0u8;
    let mut best = None;
    for b in 0..6 {
        let rt = ((f.r[b] * 8) >> 4) as u8;
        for d in 0..9 {
            let n = f.n[b][d] as usize;
            if n < 2 {
                continue;
            }
            let cfg = f.cfg[b][d];
            let nn = (0..3).map(|p| QN[f.n[Feat::cross(b, p)][d] as usize]).fold(0u8, |a, x| a.wrapping_add(x));
            let bb = nn.saturating_add(G[n]).saturating_add(rt);
            let (mut qp, mut qx, mut qt) = ([[0u8; 3]; 3], [[0u8; 3]; 3], [0u8; 3]);
            for p in 0..3 {
                let mut m = [0u8; 3];
                for e in 0..3 {
                    qp[p][e] = Q[f.e[b][p][e][d].count_ones() as usize];
                    if p == 0 {
                        qp[p][e] = qp[p][e].saturating_add(FP[n]);
                    }
                    m[e] = if cfg & USING[p][e] != 0 { f.e[b][p][e][d] } else { 0 };
                }
                let x = [m[1] | m[2], m[0] | m[2], m[0] | m[1]];
                let tt = m[0] | m[1] | m[2];
                for e in 0..3 {
                    qx[p][e] = Q[x[e].count_ones() as usize];
                    if p == 0 {
                        qx[p][e] = qx[p][e].saturating_add(FM[n]);
                    }
                }
                qt[p] = Q[tt.count_ones() as usize];
                if p == 0 {
                    qt[p] = qt[p].saturating_add(FM[n]);
                }
            }
            for c in 0..6 {
                if (cfg >> c) & 1 == 0 {
                    continue;
                }
                let (mut up, mut um) = (0u8, 0u8);
                for p in 0..3 {
                    let e = K_ELEM[c][p];
                    let partner_in = (cfg >> K_PARTNER[c][p]) & 1 == 1;
                    let qm = qx[p][e].min(if partner_in { qt[p] } else { 255 });
                    up = up.saturating_add(qp[p][e]);
                    um = um.saturating_add(qm);
                }
                let l = lse8(up, um);
                let key = (((l as u32) + (255 - bb as u32) + 1) >> 1).max(1) as u8;
                if key > best_key {
                    best_key = key;
                    best = Some(Choice { kind: 0, b: b as u8, d: d as u16, c: c as u8, vplus: -(up as f32), vminus: -(um as f32) });
                }
            }
        }
    }
    best.map(|b| (b, best_key))
}

/// Parametric float form of the same formula, with switches for ablations.
#[derive(Clone, Copy, Debug)]
pub struct FlParams {
    pub al: f32,
    pub be: f32,
    pub g: [f32; 7],
    pub gr: f32,
    /// use the crossing counts on the + branch / the - branch
    pub pp: bool,
    pub pm: bool,
    /// 0: every (band, digit, configuration); 1: tdoku's band only; 2: tdoku's (band, digit) only;
    /// 3: only digits with the globally smallest n; 4: tdoku's band, digits with its smallest n
    /// 5: every band, but configuration = first (tdoku's split)
    pub scope: u8,
    /// 0: volume sum (PR #14); 1: max of the two arms; 2: + arm only; 3: product
    pub comb: u8,
    /// multiply the crossing normalisation n_j exponent (1 = k/n, 0 = raw k)
    pub norm: f32,
    /// alternative per-arm estimate: 0 product of (k/n)^al; 1 min over peers of k/n; 2 sum of k (linear)
    pub est: u8,
    /// for comb >= 4: configuration to split off: 0 first, 1 smallest P+, 2 largest P+
    pub cfgsel: u8,
}

impl Default for FlParams {
    fn default() -> Self {
        FlParams { al: 1.1, be: 0.6, g: [0.0, 0.0, 0.0, -0.25, -0.1, -0.1, -0.1], gr: 0.015, pp: true, pm: true, scope: 0, comb: 0, norm: 1.0, est: 0, cfgsel: 0 }
    }
}

fn tdoku_band(f: &Feat) -> Option<usize> {
    let mut best = None;
    let mut best_r = u32::MAX;
    for b in 0..6 {
        if f.r[b] > 9 && f.r[b] < best_r {
            best_r = f.r[b];
            best = Some(b);
        }
    }
    best
}
fn tdoku_digit(f: &Feat, b: usize) -> usize {
    for want in [2u8, 3] {
        for d in 0..9 {
            if f.n[b][d] == want {
                return d;
            }
        }
    }
    (0..9).find(|&d| f.n[b][d] >= 4).unwrap()
}

/// tdoku's rule expressed on `Feat` (used for scopes; the real search uses the SIMD original).
pub fn choose_td_feat(f: &Feat) -> Option<Choice> {
    let b = tdoku_band(f)?;
    let d = tdoku_digit(f, b);
    Some(Choice { kind: 0, b: b as u8, d: d as u16, c: f.cfg[b][d].trailing_zeros() as u8, vplus: 0.0, vminus: 0.0 })
}

#[inline]
fn arm(pr: &FlParams, k: &[u32; 3], nj: &[u32; 3], on: bool) -> f32 {
    if !on {
        return 1.0;
    }
    match pr.est {
        0 => {
            let mut v = 1.0f32;
            for p in 0..3 {
                if k[p] == 0 {
                    return 0.0;
                }
                v *= (k[p] as f32 / (nj[p] as f32).powf(pr.norm)).powf(pr.al);
            }
            v
        }
        1 => {
            let mut v = f32::MAX;
            for p in 0..3 {
                v = v.min(k[p] as f32 / (nj[p] as f32).powf(pr.norm));
            }
            v.powf(pr.al)
        }
        _ => {
            if k.iter().any(|&x| x == 0) {
                return 0.0;
            }
            let s: f32 = (0..3).map(|p| k[p] as f32 / (nj[p] as f32).powf(pr.norm)).sum();
            (s / 3.0).powf(pr.al)
        }
    }
}

pub fn choose_fl(f: &Feat, pr: &FlParams) -> Option<Choice> {
    let tb = tdoku_band(f)?;
    let mut best: Option<Choice> = None;
    let mut best_s = f32::INFINITY;
    let gmin = (0..6).flat_map(|b| (0..9).map(move |d| (b, d))).map(|(b, d)| f.n[b][d]).filter(|&n| n >= 2).min().unwrap();
    for b in 0..6 {
        if (pr.scope == 1 || pr.scope == 2 || pr.scope == 4) && b != tb {
            continue;
        }
        let td = if pr.scope == 2 { tdoku_digit(f, b) } else { 0 };
        let bmin = (0..9).map(|d| f.n[b][d]).filter(|&n| n >= 2).min().unwrap_or(0);
        for d in 0..9 {
            let n = f.n[b][d] as usize;
            if n < 2 || (pr.scope == 2 && d != td) || (pr.scope == 3 && n as u8 != gmin) || (pr.scope == 4 && n as u8 != bmin) {
                continue;
            }
            let cfg = f.cfg[b][d];
            if pr.comb >= 4 {
                // "W" rule: estimated surviving configurations of the digit, S = sum_c P+(c)
                let mut sum = 0.0f32;
                let (mut cmin, mut cmax, mut vmin, mut vmax) = (9usize, 9usize, f32::INFINITY, -1.0f32);
                for c in 0..6 {
                    if (cfg >> c) & 1 == 1 {
                        let (kp, _, nj) = f.counts(b, d, c);
                        let v = arm(pr, &kp, &nj, true);
                        sum += v;
                        if v < vmin {
                            vmin = v;
                            cmin = c;
                        }
                        if v > vmax {
                            vmax = v;
                            cmax = c;
                        }
                    }
                }
                let v = match pr.comb {
                    4 => sum,
                    // 5: S / n (mean survival); 6: S - max (what is left if the best arm fails)
                    5 => sum / n as f32,
                    _ => sum - vmax + vmax / n as f32,
                };
                let s = v.max(1e-9).ln() + pr.g[n] + pr.gr * f.r[b] as f32 + pr.be * (n as f32).ln();
                if s < best_s {
                    best_s = s;
                    let c = match pr.cfgsel {
                        0 => cfg.trailing_zeros() as usize,
                        1 => cmin,
                        _ => cmax,
                    };
                    best = Some(Choice { kind: 0, b: b as u8, d: d as u16, c: c as u8, vplus: vmin, vminus: sum - vmin });
                }
                continue;
            }
            for c in 0..6 {
                if (cfg >> c) & 1 == 0 {
                    continue;
                }
                if pr.scope == 5 && c as u32 != cfg.trailing_zeros() {
                    continue;
                }
                let (kp, km, nj) = f.counts(b, d, c);
                let vp = (n as f32).powf(-pr.be) * arm(pr, &kp, &nj, pr.pp);
                let vm = ((n as f32 - 1.0) / n as f32).powf(pr.be) * arm(pr, &km, &nj, pr.pm);
                let v = match pr.comb {
                    0 => vp + vm,
                    1 => vp.max(vm),
                    2 => vp,
                    _ => vp * vm,
                };
                let s = v.ln() + pr.g[n] + pr.gr * f.r[b] as f32;
                if s < best_s {
                    best_s = s;
                    best = Some(Choice { kind: 0, b: b as u8, d: d as u16, c: c as u8, vplus: vp, vminus: vm });
                }
            }
        }
    }
    best
}

/// Linear model over per-candidate features (see `cand_features`); minimise w . x.
pub const NFEAT: usize = 22;
pub fn cand_features(f: &Feat, b: usize, d: usize, c: usize) -> [f32; NFEAT] {
    let n = f.n[b][d] as f32;
    let (kp, km, nj) = f.counts(b, d, c);
    let mut lp = [0f32; 3];
    let mut lm = [0f32; 3];
    let (mut zp, mut zm) = (0.0, 0.0);
    for p in 0..3 {
        if kp[p] == 0 {
            zp = 1.0;
        } else {
            lp[p] = (kp[p] as f32 / nj[p] as f32).ln();
        }
        if km[p] == 0 {
            zm = 1.0;
        } else {
            lm[p] = (km[p] as f32 / nj[p] as f32).ln();
        }
    }
    lp.sort_by(|a, b| a.partial_cmp(b).unwrap());
    lm.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let sp: f32 = lp.iter().sum();
    let sm: f32 = lm.iter().sum();
    let n2 = (0..9).filter(|&dd| f.n[b][dd] == 2).count() as f32;
    let cross_n: f32 = nj.iter().map(|&x| (x as f32).ln()).sum();
    // PR #14's own score with its fitted constants, as one feature
    let vp = n.powf(-0.6) * if zp > 0.0 { 0.0 } else { (1.1 * sp).exp() };
    let vm = ((n - 1.0) / n).powf(0.6) * if zm > 0.0 { 0.0 } else { (1.1 * sm).exp() };
    let pr = (vp + vm).max(1e-6).ln();
    // cell-level consequences of asserting a configuration: digit placements forced (mini-rows
    // with a single candidate cell), candidates those placements remove, bivalue cells that lose d
    let cons = |cc: usize| -> (f32, f32, f32) {
        let (mut placed, mut removed, mut biv) = (0.0f32, 0.0f32, 0.0f32);
        for p in 0..3 {
            let bx = if b < 3 { b * 3 + p } else { p * 3 + (b - 3) };
            for e in 0..3 {
                let cells: [u16; 3] = if b < 3 { [f.boxes[bx][4 * e], f.boxes[bx][4 * e + 1], f.boxes[bx][4 * e + 2]] } else { [f.boxes[bx][e], f.boxes[bx][4 + e], f.boxes[bx][8 + e]] };
                if e == K_ELEM[cc][p] {
                    let with: Vec<u16> = cells.iter().copied().filter(|m| (m >> d) & 1 == 1).collect();
                    if with.len() == 1 {
                        placed += 1.0;
                        removed += (with[0] & 0x1ff).count_ones() as f32 - 1.0;
                    }
                } else {
                    biv += cells.iter().filter(|&&m| (m >> d) & 1 == 1 && (m & 0x1ff).count_ones() == 2).count() as f32;
                }
            }
        }
        (placed, removed, biv)
    };
    let cp = cons(c);
    let cm = if n == 2.0 {
        let other = (f.cfg[b][d] & !(1 << c)).trailing_zeros() as usize;
        cons(other)
    } else {
        (0.0, 0.0, 0.0)
    };
    [
        cp.0,
        cm.0,
        cp.1,
        cm.1,
        cp.2,
        cm.2,
        1.0,
        sp,
        sm,
        lp[0],
        lm[0],
        zp,
        zm,
        (n == 2.0) as u8 as f32,
        (n == 3.0) as u8 as f32,
        n.ln(),
        f.r[b] as f32,
        n2,
        cross_n,
        pr,
        sp.max(sm),
        sp.min(sm),
    ]
}

pub fn choose_lin(f: &Feat, w: &[f32; NFEAT]) -> Option<Choice> {
    let mut best = None;
    let mut best_s = f32::INFINITY;
    for b in 0..6 {
        for d in 0..9 {
            if f.n[b][d] < 2 {
                continue;
            }
            for c in 0..6 {
                if (f.cfg[b][d] >> c) & 1 == 0 {
                    continue;
                }
                let x = cand_features(f, b, d, c);
                let s: f32 = (0..NFEAT).map(|i| w[i] * x[i]).sum();
                if s < best_s {
                    best_s = s;
                    best = Some(Choice { kind: 0, b: b as u8, d: d as u16, c: c as u8, vplus: 0.0, vminus: 0.0 });
                }
            }
        }
    }
    best
}

/// Classic CP rules.
/// kind 0: dom (cell with fewest candidates, first in row-major order of boxes), lowest digit
/// kind 1: dom, tie-break by the digit's total band configurations (fewest first), value = digit
///         with fewest configurations
/// kind 2: globally smallest n over all (band, digit), first found (band-total ignored)
/// kind 3: most constrained digit: digit with the fewest total configurations over the 6 bands
///         (among unfixed), then its band with the smallest n >= 2
/// kind 4: bivalue cell if any (dom == 2), else tdoku's rule
/// kind 5: globally smallest n, tie-break by smallest band total R (tdoku with priorities swapped)
pub fn choose_cp(f: &Feat, kind: u8) -> Option<Choice> {
    let any_unfixed = (0..6).any(|b| f.r[b] > 9);
    if !any_unfixed {
        return None;
    }
    let cell_choice = |tie: bool| -> Option<Choice> {
        let mut best = None;
        let mut best_key = (u32::MAX, u32::MAX);
        let tot = |d: usize| (0..6).map(|b| f.n[b][d] as u32).sum::<u32>();
        for bx in 0..9 {
            for r in 0..3 {
                for c in 0..3 {
                    let m = f.boxes[bx][4 * r + c] & 0x1ff;
                    let pc = m.count_ones();
                    if pc < 2 {
                        continue;
                    }
                    let (key, val) = if tie {
                        let dbest = (0..9).filter(|&d| (m >> d) & 1 == 1).min_by_key(|&d| tot(d)).unwrap();
                        ((pc, tot(dbest)), 1u16 << dbest)
                    } else {
                        ((pc, 0), m & m.wrapping_neg())
                    };
                    if key < best_key {
                        best_key = key;
                        let cell = (bx / 3 * 3 + r) * 9 + (bx % 3) * 3 + c;
                        best = Some(Choice { kind: 1, b: cell as u8, d: val, c: pc as u8, vplus: 0.0, vminus: 0.0 });
                    }
                }
            }
        }
        best
    };
    match kind {
        0 => cell_choice(false),
        1 => cell_choice(true),
        2 | 5 => {
            let mut best = None;
            let mut best_key = (u8::MAX, u32::MAX);
            for b in 0..6 {
                for d in 0..9 {
                    let n = f.n[b][d];
                    let key = (n, if kind == 5 { f.r[b] } else { 0 });
                    if n >= 2 && key < best_key {
                        best_key = key;
                        best = Some(Choice { kind: 0, b: b as u8, d: d as u16, c: f.cfg[b][d].trailing_zeros() as u8, vplus: 0.0, vminus: 0.0 });
                    }
                }
            }
            best
        }
        3 => {
            let mut best = None;
            let mut best_key = (u32::MAX, u8::MAX);
            for d in 0..9 {
                let tot: u32 = (0..6).map(|b| f.n[b][d] as u32).sum();
                if tot <= 6 {
                    continue;
                }
                for b in 0..6 {
                    let n = f.n[b][d];
                    if n >= 2 && (tot, n) < best_key {
                        best_key = (tot, n);
                        best = Some(Choice { kind: 0, b: b as u8, d: d as u16, c: f.cfg[b][d].trailing_zeros() as u8, vplus: 0.0, vminus: 0.0 });
                    }
                }
            }
            best
        }
        _ => {
            if let Some(ch) = cell_choice(false) {
                if ch.c == 2 {
                    return Some(ch);
                }
            }
            choose_td_feat(f)
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Rule {
    /// tdoku's own rule (SIMD original)
    Td,
    /// PR #14, exact 8-bit scalar replica
    Pr8,
    /// PR #14 formula in floats with parameters / ablation switches
    Fl(FlParams),
    /// classic CP rules
    Cp(u8),
    /// linear model
    Lin([f32; NFEAT]),
    /// cheap rule candidates (see `choose_cheap`)
    Cheap(u8),
    /// fast SIMD implementation (see fast.rs)
    Fast(u8),
}

#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub a: Rule,
    pub b: Rule,
    /// 0 always a; 1 b for the first k nodes of a puzzle, then a; 2 a while depth < k, then b;
    /// 3 b while depth < k, then a; 4 a when total configurations >= k else b;
    /// 5 a when tdoku's band has no 2-configuration digit else b; 6 b for the first k nodes then a,
    /// counting nodes since the last solution was found
    pub pol: u8,
    pub k: u32,
    /// 0 assert the chosen configuration first; 1 negate first; 2 larger estimated volume first;
    /// 3 smaller estimated volume first
    pub ord: u8,
}

impl Spec {
    pub fn parse(s: &str) -> Spec {
        let mut spec = Spec { a: Rule::Td, b: Rule::Td, pol: 0, k: 0, ord: 0 };
        for kv in s.split(',').filter(|x| !x.is_empty()) {
            let (k, v) = kv.split_once('=').unwrap_or_else(|| panic!("bad spec item {kv}"));
            match k {
                "a" => spec.a = parse_rule(v),
                "b" => spec.b = parse_rule(v),
                "ord" => spec.ord = v.parse().unwrap(),
                "pol" => {
                    let (name, kk) = v.split_once(':').unwrap();
                    spec.pol = match name {
                        "first" => 1,
                        "depthlt" => 2,
                        "depthge" => 3,
                        "weight" => 4,
                        "no2" => 5,
                        "since" => 6,
                        "fails" => 7,
                        "fails8" => 8,
                        "failsw" => 9,
                        "rootfails" => 10,
                        "rootw" => 11,
                        _ => panic!("bad policy {name}"),
                    };
                    spec.k = kk.parse().unwrap();
                }
                _ => panic!("bad spec key {k}"),
            }
        }
        spec
    }
}

pub fn parse_rule(s: &str) -> Rule {
    let mut it = s.split(':');
    let name = it.next().unwrap();
    match name {
        "td" => Rule::Td,
        "pr" => Rule::Pr8,
        "cp" => Rule::Cp(it.next().unwrap().parse().unwrap()),
        "cheap" => Rule::Cheap(it.next().unwrap().parse().unwrap()),
        "fast" => Rule::Fast(it.next().unwrap().parse().unwrap()),
        "lin" => {
            let mut w = [0f32; NFEAT];
            for (i, x) in it.next().unwrap().split('_').enumerate() {
                w[i] = x.parse().unwrap();
            }
            Rule::Lin(w)
        }
        "fl" => {
            let mut p = FlParams::default();
            for kv in it {
                let (k, v) = kv.split_once('~').unwrap_or_else(|| panic!("bad fl item {kv}"));
                let x: f32 = v.parse().unwrap();
                match k {
                    "al" => p.al = x,
                    "be" => p.be = x,
                    "g2" => p.g[2] = x,
                    "g3" => p.g[3] = x,
                    "g4" => {
                        p.g[4] = x;
                        p.g[5] = x;
                        p.g[6] = x;
                    }
                    "gr" => p.gr = x,
                    "pp" => p.pp = x != 0.0,
                    "pm" => p.pm = x != 0.0,
                    "scope" => p.scope = x as u8,
                    "comb" => p.comb = x as u8,
                    "norm" => p.norm = x,
                    "est" => p.est = x as u8,
                    "cfgsel" => p.cfgsel = x as u8,
                    "w" => {
                        // preset for the W rule: no fitted constants
                        p.comb = 4;
                        p.al = 1.0;
                        p.be = 0.0;
                        p.g = [0.0; 7];
                        p.gr = 0.0;
                        p.cfgsel = x as u8;
                    }
                    _ => panic!("bad fl key {k}"),
                }
            }
            Rule::Fl(p)
        }
        _ => panic!("unknown rule {name}"),
    }
}

/// Cheap rules.
/// 0: tdoku's (band, digit); configuration = the one with the smallest sum of k+ (most constraining)
/// 1: tdoku's band; among its digits with the band's smallest n, the (digit, config) minimising
///    prod k+ + prod k- with raw k (integers), for n == 2 only (else tdoku's choice)
/// 2: all bands; among all n == 2 digits (if any; else tdoku's choice) minimise
///    kp0*kp1*kp2*M + km0*km1*km2*M / (n0 n1 n2)  (integer cross-multiplication avoided: float)
/// 3: as 2 with the band-total term gR R added in log space
/// 4: as 2 but also for n == 3 digits when no n == 2 digit exists
pub fn choose_cheap(f: &Feat, kind: u8) -> Option<Choice> {
    let tb = tdoku_band(f)?;
    match kind {
        0 => {
            let d = tdoku_digit(f, tb);
            let mut best = None;
            let mut bs = u32::MAX;
            for c in 0..6 {
                if (f.cfg[tb][d] >> c) & 1 == 1 {
                    let (kp, _, _) = f.counts(tb, d, c);
                    let s = kp[0] * kp[1] * kp[2];
                    if s < bs {
                        bs = s;
                        best = Some(Choice { kind: 0, b: tb as u8, d: d as u16, c: c as u8, vplus: 0.0, vminus: 0.0 });
                    }
                }
            }
            best
        }
        5..=8 => {
            // counts only (no box cells): among the digits with the globally smallest n,
            // 5: smallest product of crossing n_j; 6: largest; 7: smallest band total R, then
            // smallest crossing product; 8: smallest sum over the digit's configurations of the
            // number of candidate cells in its three mini-rows (cell counts, no crossing sets)
            let gmin = (0..6).flat_map(|b| (0..9).map(move |d| (b, d))).map(|(b, d)| f.n[b][d]).filter(|&n| n >= 2).min().unwrap();
            let mut best = None;
            let mut bk = (i64::MAX, i64::MAX);
            for b in 0..6 {
                for d in 0..9 {
                    if f.n[b][d] != gmin {
                        continue;
                    }
                    let prod: i64 = (0..3).map(|p| f.n[Feat::cross(b, p)][d] as i64).product();
                    let key = match kind {
                        5 => (prod, 0),
                        6 => (-prod, 0),
                        7 => (f.r[b] as i64, prod),
                        _ => {
                            let mut tot = 0i64;
                            for c in 0..6 {
                                if (f.cfg[b][d] >> c) & 1 == 1 {
                                    let mut pr = 1i64;
                                    for p in 0..3 {
                                        let bx = if b < 3 { b * 3 + p } else { p * 3 + (b - 3) };
                                        let e = K_ELEM[c][p];
                                        let cells: [u16; 3] = if b < 3 { [f.boxes[bx][4 * e], f.boxes[bx][4 * e + 1], f.boxes[bx][4 * e + 2]] } else { [f.boxes[bx][e], f.boxes[bx][4 + e], f.boxes[bx][8 + e]] };
                                        pr *= cells.iter().filter(|&&m| (m >> d) & 1 == 1).count() as i64;
                                    }
                                    tot += pr;
                                }
                            }
                            (tot, 0)
                        }
                    };
                    if key < bk {
                        bk = key;
                        best = Some(Choice { kind: 0, b: b as u8, d: d as u16, c: f.cfg[b][d].trailing_zeros() as u8, vplus: 0.0, vminus: 0.0 });
                    }
                }
            }
            best
        }
        _ => {
            let want: &[u8] = if kind == 4 { &[2, 3] } else { &[2] };
            for &w in want {
                let mut best = None;
                let mut bs = f32::INFINITY;
                for b in 0..6 {
                    if kind == 1 && b != tb {
                        continue;
                    }
                    for d in 0..9 {
                        if f.n[b][d] != w {
                            continue;
                        }
                        for c in 0..6 {
                            if (f.cfg[b][d] >> c) & 1 == 0 {
                                continue;
                            }
                            let (kp, km, nj) = f.counts(b, d, c);
                            let den = (nj[0] * nj[1] * nj[2]) as f32;
                            let mut s = ((kp[0] * kp[1] * kp[2]) as f32 + (km[0] * km[1] * km[2]) as f32) / den;
                            if kind == 3 {
                                s = s.max(1e-9).ln() + 0.015 * f.r[b] as f32;
                            }
                            if s < bs {
                                bs = s;
                                best = Some(Choice { kind: 0, b: b as u8, d: d as u16, c: c as u8, vplus: 0.0, vminus: 0.0 });
                            }
                            if w == 2 {
                                break; // the two splits of an n == 2 digit are the same split
                            }
                        }
                    }
                }
                if best.is_some() {
                    return best;
                }
            }
            choose_td_feat(f)
        }
    }
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Extra {
    pub puzzles: u64,
    pub solutions: u64,
    /// branch nodes created up to the moment the first solution was found (summed over puzzles
    /// that have a solution)
    pub nodes_to_first: u64,
    pub solved_puzzles: u64,
    /// decisions by number of configurations of the chosen digit
    pub n_hist: [u64; 8],
    pub same_band_as_td: u64,
    pub same_as_td: u64,
    pub first_arm_fail: u64,
    pub second_arm_fail: u64,
    pub rule_a_calls: u64,
    pub rule_b_calls: u64,
    pub max_depth: u32,
    pub depth_sum: u64,
}

pub struct Heur {
    pub spec: Spec,
    pub name: &'static str,
    limit: u32,
    num_solutions: u32,
    solution: State,
    stats: Stats,
    puzzle_nodes: u32,
    since_nodes: u32,
    pub puzzle_fails: u32,
    root_weight: u32,
    pub extra: Extra,
    pub track: bool,
    /// optional probe hook: forced decision at the root (for the learning experiments)
    pub forced_root: Option<Choice>,
}

#[inline(always)]
fn lane_mask(c: usize) -> V8 {
    let mut a = [0u16; 8];
    a[c] = 0xffff;
    V8::load(&A8(a))
}

/// Apply one arm of a decision. `assert` = the chosen configuration / value holds.
pub fn apply_choice(state: &mut State, ch: &Choice, assert: bool) -> bool {
    if ch.kind == 0 {
        let (v, b) = ((ch.b / 3) as usize, (ch.b % 3) as usize);
        let value_configurations = state.bands[v][b].configurations.and(V8::splat(1 << ch.d));
        let this = value_configurations.and(lane_mask(ch.c as usize));
        let elims = if assert { value_configurations.xor(this) } else { this };
        state.bands[v][b].eliminations = state.bands[v][b].eliminations.or(elims);
        if v == 0 {
            band_eliminate::<0>(state, b, 0)
        } else {
            band_eliminate::<1>(state, b, 0)
        }
    } else {
        let ix = &BOX_INDEXING[ch.b as usize];
        let cur = state.boxen[ix.bx as usize].to_array()[ix.elem as usize];
        let mut keep = [0xffffu16; 16];
        keep[ix.elem as usize] = if assert { ch.d } else { cur & !ch.d };
        box_restrict::<0>(state, ix.bx as usize, V16::load(&A16(keep)))
    }
}

pub fn eval_rule(rule: &Rule, state: &State) -> Option<Choice> {
    match rule {
        Rule::Td => {
            let (band, mask) = choose_band_and_value_to_branch(state);
            if band == NONE {
                return None;
            }
            let bit = mask.to_array()[0];
            let cfgs = state.bands[band as usize / 3][band as usize % 3].configurations.to_array();
            let c = (0..6).find(|&c| cfgs[c] & bit != 0).unwrap();
            Some(Choice { kind: 0, b: band as u8, d: bit.trailing_zeros() as u16, c: c as u8, vplus: 0.0, vminus: 0.0 })
        }
        Rule::Pr8 => choose_pr8(&Feat::new(state)),
        Rule::Fl(p) => choose_fl(&Feat::new(state), p),
        Rule::Cp(k) => choose_cp(&Feat::new(state), *k),
        Rule::Lin(w) => choose_lin(&Feat::new(state), w),
        Rule::Cheap(k) => choose_cheap(&Feat::new(state), *k),
        Rule::Fast(k) => super::fast::choose_fast(state, *k),
    }
}

impl Heur {
    pub fn new(name: &'static str, spec: Spec) -> Self {
        Heur { spec, name, limit: 1, num_solutions: 0, solution: State::new(), stats: Stats::default(), puzzle_nodes: 0, since_nodes: 0, puzzle_fails: 0, root_weight: 0, extra: Extra::default(), track: false, forced_root: None }
    }

    #[inline]
    fn choose(&mut self, state: &State, depth: u32) -> Option<Choice> {
        let use_a = match self.spec.pol {
            0 => true,
            1 => self.puzzle_nodes >= self.spec.k,
            2 => depth < self.spec.k,
            3 => depth >= self.spec.k,
            4 => weight_of(state) >= self.spec.k,
            5 => {
                // a when tdoku's choice is not a 2-configuration digit
                let Some(ch) = eval_rule(&Rule::Td, state) else { return None };
                let n = (0..6).filter(|&c| state.bands[ch.b as usize / 3][ch.b as usize % 3].configurations.to_array()[c] >> ch.d & 1 == 1).count();
                if n == 2 {
                    return Some(ch);
                }
                true
            }
            6 => self.since_nodes >= self.spec.k,
            7 => self.puzzle_fails >= self.spec.k,
            // 8: fails >= k or nodes >= 8
            8 => self.puzzle_fails >= self.spec.k || self.puzzle_nodes >= 8,
            // 10: expensive for the first k nodes, then cheap until the first failed arm
            10 => self.puzzle_fails >= 1 || self.puzzle_nodes < self.spec.k,
            // 11: expensive when the root weight is >= k, otherwise only after the first failed arm
            11 => self.puzzle_fails >= 1 || self.root_weight >= self.spec.k,
            // 9: (fails >= 1 or nodes >= 8) and weight >= k
            _ => (self.puzzle_fails >= 1 || self.puzzle_nodes >= 8) && weight_of(state) >= self.spec.k,
        };
        if self.track {
            if use_a {
                self.extra.rule_a_calls += 1;
            } else {
                self.extra.rule_b_calls += 1;
            }
        }
        if use_a {
            eval_rule(&self.spec.a, state)
        } else {
            eval_rule(&self.spec.b, state)
        }
    }

    fn search(&mut self, state: &mut State, depth: u32) {
        let ch = if depth == 0 && self.forced_root.is_some() { self.forced_root } else { self.choose(state, depth) };
        let Some(ch) = ch else {
            self.num_solutions += 1;
            if self.num_solutions == 1 {
                self.solution = *state;
                self.extra.nodes_to_first += self.puzzle_nodes as u64;
                self.extra.solved_puzzles += 1;
            }
            self.since_nodes = 0;
            return;
        };
        self.stats.branch_nodes += 1;
        self.puzzle_nodes += 1;
        self.since_nodes += 1;
        if self.track {
            if ch.kind == 0 {
                let cfgs = state.bands[ch.b as usize / 3][ch.b as usize % 3].configurations.to_array();
                let n = (0..6).filter(|&c| cfgs[c] >> ch.d & 1 == 1).count();
                self.extra.n_hist[n] += 1;
                if let Some(t) = eval_rule(&Rule::Td, state) {
                    if t.b == ch.b {
                        self.extra.same_band_as_td += 1;
                        if t.d == ch.d {
                            self.extra.same_as_td += 1;
                        }
                    }
                }
            }
            self.extra.max_depth = self.extra.max_depth.max(depth + 1);
            self.extra.depth_sum += depth as u64;
        }
        let assert_first = match self.spec.ord {
            0 => true,
            1 => false,
            2 => ch.vplus >= ch.vminus,
            3 => ch.vplus < ch.vminus,
            // 4: smaller-volume arm first for 2-configuration digits only, else assert first
            _ => {
                let cfgs = state.bands[ch.b as usize / 3][ch.b as usize % 3].configurations.to_array();
                let n = (0..6).filter(|&c| cfgs[c] >> ch.d & 1 == 1).count();
                n != 2 || ch.vplus <= ch.vminus
            }
        };
        let mut copy = *state;
        self.stats.candidates_tried += 1;
        if apply_choice(&mut copy, &ch, assert_first) {
            self.search(&mut copy, depth + 1);
            if self.num_solutions == self.limit {
                return;
            }
        } else {
            self.puzzle_fails += 1;
            if self.track {
                self.extra.first_arm_fail += 1;
            }
        }
        self.stats.candidates_tried += 1;
        if apply_choice(state, &ch, !assert_first) {
            self.search(state, depth + 1);
        } else {
            self.puzzle_fails += 1;
            if self.track {
                self.extra.second_arm_fail += 1;
            }
        }
    }

    /// Solve from an already-propagated state (used by the probing experiments).
    pub fn solve_state(&mut self, state: &State, limit: u32) -> (u32, u32) {
        self.limit = limit;
        self.num_solutions = 0;
        self.puzzle_nodes = 0;
        self.since_nodes = 0;
        self.puzzle_fails = 0;
        let mut s = *state;
        self.search(&mut s, 0);
        (self.num_solutions, self.puzzle_nodes)
    }
}

pub fn weight_of(state: &State) -> u32 {
    let mut w = 0;
    for v in 0..2 {
        for b in 0..3 {
            w += state.bands[v][b].configurations.popcount();
        }
    }
    w
}

impl Solver for Heur {
    fn name(&self) -> &'static str {
        self.name
    }
    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        self.limit = limit;
        self.num_solutions = 0;
        self.puzzle_nodes = 0;
        self.since_nodes = 0;
        self.puzzle_fails = 0;
        self.extra.puzzles += 1;
        let mut state = State::new();
        if init_vanilla_by_band(puzzle, &mut state) {
            self.root_weight = weight_of(&state);
            self.search(&mut state, 0);
            if self.num_solutions > 0 {
                extract_solution(&self.solution, solution);
            }
        }
        self.extra.solutions += self.num_solutions as u64;
        self.num_solutions
    }
    fn stats(&self) -> Stats {
        self.stats
    }
    fn reset_stats(&mut self) {
        self.stats = Stats::default();
    }
}

/// Initial state of a puzzle (None if contradictory).
pub fn init_state(puzzle: &[u8; 81]) -> Option<State> {
    let mut state = State::new();
    init_vanilla_by_band(puzzle, &mut state).then_some(state)
}

/// All candidate decisions of a state.
pub fn all_candidates(f: &Feat) -> Vec<(usize, usize, usize)> {
    let mut v = Vec::new();
    for b in 0..6 {
        for d in 0..9 {
            if f.n[b][d] >= 2 {
                for c in 0..6 {
                    if (f.cfg[b][d] >> c) & 1 == 1 {
                        v.push((b, d, c));
                    }
                }
            }
        }
    }
    v
}

pub fn child_state(state: &State, ch: &Choice, assert: bool) -> Option<State> {
    let mut s = *state;
    apply_choice(&mut s, ch, assert).then_some(s)
}

/// Scalar features of the propagated initial state of a puzzle (None if contradictory).
pub fn root_feat(puzzle: &[u8; 81]) -> Option<Feat> {
    init_state(puzzle).map(|s| Feat::new(&s))
}

/// Probe data for the learning experiment: for states at depth 0..max_depth along one random
/// path of the PR-rule search of each puzzle, the exact size (branch nodes, limit 2) of the
/// subtree under every candidate decision when the rest of the search uses PR #14's rule.
/// Row: puzzle index, depth, b, d, c, subtree nodes, is tdoku's choice, is PR's choice, features.
pub fn probe(puzzles: &[[u8; 81]], max_depth: u32, seed: u64, out: &mut dyn std::io::Write) {
    let mut rng = seed | 1;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };
    let mut solver = Heur::new("probe", Spec::parse("a=fast:0"));
    for (pi, p) in puzzles.iter().enumerate() {
        let Some(mut state) = init_state(p) else { continue };
        for depth in 0..=max_depth {
            let f = Feat::new(&state);
            let cands = all_candidates(&f);
            if cands.is_empty() {
                break;
            }
            let td = choose_td_feat(&f).unwrap();
            let pr = choose_pr8(&f).unwrap();
            for &(b, d, c) in &cands {
                let ch = Choice { kind: 0, b: b as u8, d: d as u16, c: c as u8, vplus: 0.0, vminus: 0.0 };
                let mut nodes = 1u32;
                let mut sols = 0;
                for arm in [true, false] {
                    if sols < 2 {
                        if let Some(s) = child_state(&state, &ch, arm) {
                            let (ns, nn) = solver.solve_state(&s, 2 - sols);
                            sols += ns;
                            nodes += nn;
                        }
                    }
                }
                let x = cand_features(&f, b, d, c);
                let is_td = (td.b as usize, td.d as usize, td.c as usize) == (b, d, c);
                let is_pr = (pr.b as usize, pr.d as usize, pr.c as usize) == (b, d, c);
                writeln!(out, "{pi},{depth},{b},{d},{c},{nodes},{},{},{}", is_td as u8, is_pr as u8, x.iter().map(|v| format!("{v:.5}")).collect::<Vec<_>>().join(",")).unwrap();
            }
            // descend along PR's choice, random surviving arm
            let first = next() & 1 == 0;
            let mut moved = false;
            for arm in [first, !first] {
                if let Some(s) = child_state(&state, &pr, arm) {
                    state = s;
                    moved = true;
                    break;
                }
            }
            if !moved {
                break;
            }
        }
    }
}
