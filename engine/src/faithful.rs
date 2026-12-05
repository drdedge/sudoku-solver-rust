//! Faithful Rust port of `baseline/engine.js` `solve()` (level 3, lockDepth 3, tie 0).
//!
//! This is the algorithmic baseline: same data layout (one 9-bit mask per cell, a copy
//! of the grid per search depth), same propagation order, same branching rule. It must
//! reproduce engine.js's guess counts exactly; the differential tests check that.
//! Restructured from `baseline/rust_port_faithful.rs` only to sit behind the `Solver`
//! trait.

use crate::{Solver, Stats};

const ALL: u16 = 0x1ff;
const MAXD: usize = 82;

struct Tables {
    unit: [u8; 243],
    peers: [u8; 1620],
    lk: [u8; 810],
}

fn tables() -> Tables {
    let mut units: Vec<Vec<u8>> = vec![];
    for i in 0..9usize {
        let (mut r, mut c, mut b) = (vec![], vec![], vec![]);
        for j in 0..9usize {
            r.push((i * 9 + j) as u8);
            c.push((j * 9 + i) as u8);
            // engine.js's box formula; it is replicated exactly, including its unusual
            // cell indexing, because unit order affects propagation order.
            b.push(((i / 3 * 3 + j / 3) * 9 + (i % 3) * 3 + j % 3) as u8);
        }
        units.push(r);
        units.push(c);
        units.push(b);
    }
    let mut t = Tables { unit: [0; 243], peers: [0; 1620], lk: [0; 810] };
    for (u, v) in units.iter().enumerate() {
        for k in 0..9 {
            t.unit[u * 9 + k] = v[k];
        }
    }
    for c in 0..81u8 {
        let mut s: Vec<u8> = vec![];
        for u in &units {
            if u.contains(&c) {
                for &p in u {
                    if p != c && !s.contains(&p) {
                        s.push(p);
                    }
                }
            }
        }
        assert_eq!(s.len(), 20);
        for k in 0..20 {
            t.peers[c as usize * 20 + k] = s[k];
        }
    }
    let mut n = 0;
    for b in 0..9usize {
        let bx = &units[b * 3 + 2];
        let (br, bc) = (b / 3 * 3, b % 3 * 3);
        for k in 0..3 {
            for is_row in [true, false] {
                let line = if is_row { &units[(br + k) * 3] } else { &units[(bc + k) * 3 + 1] };
                let i: Vec<u8> = line.iter().cloned().filter(|x| bx.contains(x)).collect();
                for &x in &i {
                    t.lk[n] = x;
                    n += 1;
                }
                for &x in bx.iter().filter(|x| !i.contains(x)) {
                    t.lk[n] = x;
                    n += 1;
                }
                for &x in line.iter().filter(|x| !i.contains(x)) {
                    t.lk[n] = x;
                    n += 1;
                }
            }
        }
    }
    assert_eq!(n, 810);
    t
}

pub struct Faithful {
    t: Tables,
    g: Vec<u16>,
    p: Vec<u8>,
    q: [u8; 512],
    stats: Stats,
    count: u32,
    limit: u32,
    sol: [u8; 81],
}

impl Default for Faithful {
    fn default() -> Self {
        Self::new()
    }
}

impl Faithful {
    pub fn new() -> Self {
        Faithful {
            t: tables(),
            g: vec![0; 81 * MAXD],
            p: vec![0; 81 * MAXD],
            q: [0; 512],
            stats: Stats::default(),
            count: 0,
            limit: 2,
            sol: [0; 81],
        }
    }

    #[inline]
    fn assign(&mut self, o: usize, c: usize, bit: u16) -> bool {
        if self.g[o + c] & bit == 0 {
            return false;
        }
        self.g[o + c] = bit;
        self.q[0] = c as u8;
        self.drain(o, 1)
    }

    fn drain(&mut self, o: usize, mut qt: usize) -> bool {
        let mut qh = 0;
        while qh < qt {
            let c = self.q[qh] as usize;
            qh += 1;
            if self.p[o + c] != 0 {
                continue;
            }
            self.p[o + c] = 1;
            let b = self.g[o + c];
            for k in 0..20 {
                let p = o + self.t.peers[c * 20 + k] as usize;
                let m = self.g[p];
                if m & b != 0 {
                    let n = m & !b;
                    if n == 0 {
                        return false;
                    }
                    self.g[p] = n;
                    if n & (n - 1) == 0 {
                        self.q[qt] = (p - o) as u8;
                        qt += 1;
                    }
                }
            }
            if qt > 300 {
                self.q.copy_within(qh..qt, 0);
                qt -= qh;
                qh = 0;
            }
        }
        true
    }

    fn hidden(&mut self, o: usize) -> i32 {
        let mut placed = 0;
        for u in 0..27 {
            let ub = u * 9;
            let (mut once, mut twice, mut solved) = (0u16, 0u16, 0u16);
            for k in 0..9 {
                let m = self.g[o + self.t.unit[ub + k] as usize];
                twice |= once & m;
                once |= m;
                if m & (m.wrapping_sub(1)) == 0 {
                    solved |= m;
                }
            }
            if once != ALL {
                return -1;
            }
            let mut h = once & !twice & !solved;
            while h != 0 {
                let bit = h & h.wrapping_neg();
                h ^= bit;
                for k in 0..9 {
                    let c = self.t.unit[ub + k] as usize;
                    if self.g[o + c] & bit != 0 {
                        if !self.assign(o, c, bit) {
                            return -1;
                        }
                        placed += 1;
                        break;
                    }
                }
            }
        }
        placed
    }

    fn locked(&mut self, o: usize) -> i32 {
        let (mut elim, mut qt) = (0, 0usize);
        for i in 0..54 {
            let b = i * 15;
            let l = |s: &Faithful, k: usize| s.g[o + s.t.lk[b + k] as usize];
            let mi = l(self, 0) | l(self, 1) | l(self, 2);
            let (mut mb, mut ml) = (0u16, 0u16);
            for k in 3..9 {
                mb |= l(self, k);
            }
            for k in 9..15 {
                ml |= l(self, k);
            }
            let (point, claim) = (mi & !mb, mi & !ml);
            if point & ml != 0 {
                for k in 9..15 {
                    let c = self.t.lk[b + k] as usize;
                    let m = self.g[o + c];
                    if m & point != 0 {
                        let n = m & !point;
                        if n == 0 {
                            return -1;
                        }
                        self.g[o + c] = n;
                        elim += 1;
                        if n & (n - 1) == 0 {
                            self.q[qt] = c as u8;
                            qt += 1;
                        }
                    }
                }
            }
            if claim & mb != 0 {
                for k in 3..9 {
                    let c = self.t.lk[b + k] as usize;
                    let m = self.g[o + c];
                    if m & claim != 0 {
                        let n = m & !claim;
                        if n == 0 {
                            return -1;
                        }
                        self.g[o + c] = n;
                        elim += 1;
                        if n & (n - 1) == 0 {
                            self.q[qt] = c as u8;
                            qt += 1;
                        }
                    }
                }
            }
            if qt != 0 {
                if !self.drain(o, qt) {
                    return -1;
                }
                qt = 0;
            }
        }
        elim
    }

    fn propagate(&mut self, o: usize, level: u8) -> bool {
        loop {
            if level >= 2 {
                let h = self.hidden(o);
                if h < 0 {
                    return false;
                }
                if h > 0 {
                    continue;
                }
            }
            if level >= 3 {
                let e = self.locked(o);
                if e < 0 {
                    return false;
                }
                if e > 0 {
                    continue;
                }
            }
            return true;
        }
    }

    fn search(&mut self, d: usize) {
        let o = d * 81;
        if !self.propagate(o, if d <= 3 { 3 } else { 2 }) {
            return;
        }
        let (mut best, mut bc) = (usize::MAX, 10);
        for c in 0..81 {
            let n = self.g[o + c].count_ones();
            if n > 1 && n < bc {
                bc = n;
                best = c;
                if n == 2 {
                    break;
                }
            }
        }
        if best == usize::MAX {
            self.count += 1;
            if self.count == 1 {
                for c in 0..81 {
                    self.sol[c] = b'1' + self.g[o + c].trailing_zeros() as u8;
                }
            }
            return;
        }
        let mut m = self.g[o + best];
        let n = o + 81;
        self.stats.branch_nodes += 1;
        while m != 0 && self.count < self.limit {
            let bit = m & m.wrapping_neg();
            m ^= bit;
            self.stats.candidates_tried += 1;
            self.g.copy_within(o..o + 81, n);
            self.p.copy_within(o..o + 81, n);
            if self.assign(n, best, bit) {
                self.search(d + 1);
            }
        }
    }
}

impl Solver for Faithful {
    fn name(&self) -> &'static str {
        "faithful"
    }

    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        self.limit = limit;
        self.count = 0;
        self.g[..81].fill(ALL);
        self.p[..81].fill(0);
        for c in 0..81 {
            let ch = puzzle[c].wrapping_sub(49);
            if ch < 9 && !self.assign(0, c, 1 << ch) {
                return 0;
            }
        }
        self.search(0);
        if self.count > 0 {
            *solution = self.sol;
        }
        self.count
    }

    fn stats(&self) -> Stats {
        self.stats
    }
    fn reset_stats(&mut self) {
        self.stats = Stats::default();
    }
}
