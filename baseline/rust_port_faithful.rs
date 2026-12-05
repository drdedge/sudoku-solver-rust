// Faithful Rust port of engine.js solve() (level 3, lockDepth 3, tie 0). Own code, no crates.
use std::{env, fs, time::Instant};
const ALL: u16 = 0x1ff;
const MAXD: usize = 82;
struct T { unit: [u8; 243], peers: [u8; 1620], lk: [u8; 810] }
fn tables() -> T {
    let mut units: Vec<Vec<u8>> = vec![];
    for i in 0..9usize { let (mut r, mut c, mut b) = (vec![], vec![], vec![]);
        for j in 0..9usize { r.push((i*9+j) as u8); c.push((j*9+i) as u8);
            b.push(((i/3*3 + j/3)*9 + (i%3)*3 + j%3) as u8); }
        units.push(r); units.push(c); units.push(b); }
    // note: JS box formula indexes cells as (boxrow*3+boxcol)*9 + ..., replicate exactly
    let mut t = T { unit: [0; 243], peers: [0; 1620], lk: [0; 810] };
    for (u, v) in units.iter().enumerate() { for k in 0..9 { t.unit[u*9+k] = v[k]; } }
    for c in 0..81u8 { let mut s: Vec<u8> = vec![];
        for u in &units { if u.contains(&c) { for &p in u { if p != c && !s.contains(&p) { s.push(p); } } } }
        assert_eq!(s.len(), 20); for k in 0..20 { t.peers[c as usize*20+k] = s[k]; } }
    let mut n = 0;
    for b in 0..9usize { let bx = &units[b*3+2]; let (br, bc) = (b/3*3, b%3*3);
        for k in 0..3 { for is_row in [true, false] {
            let line = if is_row { &units[(br+k)*3] } else { &units[(bc+k)*3+1] };
            let i: Vec<u8> = line.iter().cloned().filter(|x| bx.contains(x)).collect();
            for &x in &i { t.lk[n] = x; n += 1; }
            for &x in bx.iter().filter(|x| !i.contains(x)) { t.lk[n] = x; n += 1; }
            for &x in line.iter().filter(|x| !i.contains(x)) { t.lk[n] = x; n += 1; }
        } } }
    assert_eq!(n, 810); t
}
struct S { t: T, g: Vec<u16>, p: Vec<u8>, q: [u8; 512], guesses: u64, branches: u64, count: u32, limit: u32, sol: [u8; 81] }
impl S {
    #[inline] fn assign(&mut self, o: usize, c: usize, bit: u16) -> bool {
        if self.g[o+c] & bit == 0 { return false; }
        self.g[o+c] = bit; self.q[0] = c as u8; self.drain(o, 1)
    }
    fn drain(&mut self, o: usize, mut qt: usize) -> bool {
        let mut qh = 0;
        while qh < qt {
            let c = self.q[qh] as usize; qh += 1;
            if self.p[o+c] != 0 { continue; }
            self.p[o+c] = 1;
            let b = self.g[o+c];
            for k in 0..20 { let p = o + self.t.peers[c*20+k] as usize; let m = self.g[p];
                if m & b != 0 { let n = m & !b; if n == 0 { return false; } self.g[p] = n;
                    if n & (n-1) == 0 { self.q[qt] = (p-o) as u8; qt += 1; } } }
            if qt > 300 { self.q.copy_within(qh..qt, 0); qt -= qh; qh = 0; }
        }
        true
    }
    fn hidden(&mut self, o: usize) -> i32 {
        let mut placed = 0;
        for u in 0..27 { let ub = u*9; let (mut once, mut twice, mut solved) = (0u16, 0u16, 0u16);
            for k in 0..9 { let m = self.g[o + self.t.unit[ub+k] as usize];
                twice |= once & m; once |= m; if m & (m.wrapping_sub(1)) == 0 { solved |= m; } }
            if once != ALL { return -1; }
            let mut h = once & !twice & !solved;
            while h != 0 { let bit = h & h.wrapping_neg(); h ^= bit;
                for k in 0..9 { let c = self.t.unit[ub+k] as usize;
                    if self.g[o+c] & bit != 0 { if !self.assign(o, c, bit) { return -1; } placed += 1; break; } } }
        }
        placed
    }
    fn locked(&mut self, o: usize) -> i32 {
        let (mut elim, mut qt) = (0, 0usize);
        for i in 0..54 { let b = i*15;
            let l = |s: &S, k: usize| s.g[o + s.t.lk[b+k] as usize];
            let mi = l(self,0) | l(self,1) | l(self,2);
            let (mut mb, mut ml) = (0u16, 0u16);
            for k in 3..9 { mb |= l(self,k); } for k in 9..15 { ml |= l(self,k); }
            let (point, claim) = (mi & !mb, mi & !ml);
            if point & ml != 0 { for k in 9..15 { let c = self.t.lk[b+k] as usize; let m = self.g[o+c];
                if m & point != 0 { let n = m & !point; if n == 0 { return -1; } self.g[o+c] = n; elim += 1;
                    if n & (n-1) == 0 { self.q[qt] = c as u8; qt += 1; } } } }
            if claim & mb != 0 { for k in 3..9 { let c = self.t.lk[b+k] as usize; let m = self.g[o+c];
                if m & claim != 0 { let n = m & !claim; if n == 0 { return -1; } self.g[o+c] = n; elim += 1;
                    if n & (n-1) == 0 { self.q[qt] = c as u8; qt += 1; } } } }
            if qt != 0 { if !self.drain(o, qt) { return -1; } qt = 0; }
        }
        elim
    }
    fn propagate(&mut self, o: usize, level: u8) -> bool {
        loop {
            if level >= 2 { let h = self.hidden(o); if h < 0 { return false; } if h > 0 { continue; } }
            if level >= 3 { let e = self.locked(o); if e < 0 { return false; } if e > 0 { continue; } }
            return true;
        }
    }
    fn search(&mut self, d: usize) {
        let o = d*81;
        if !self.propagate(o, if d <= 3 { 3 } else { 2 }) { return; }
        let (mut best, mut bc) = (usize::MAX, 10);
        for c in 0..81 { let n = self.g[o+c].count_ones(); if n > 1 && n < bc { bc = n; best = c; if n == 2 { break; } } }
        if best == usize::MAX { self.count += 1;
            if self.count == 1 { for c in 0..81 { self.sol[c] = b'1' + self.g[o+c].trailing_zeros() as u8; } } return; }
        let mut m = self.g[o+best]; let n = o+81; self.branches += 1;
        while m != 0 && self.count < self.limit { let bit = m & m.wrapping_neg(); m ^= bit; self.guesses += 1;
            self.g.copy_within(o..o+81, n); self.p.copy_within(o..o+81, n);
            if self.assign(n, best, bit) { self.search(d+1); } }
    }
    fn solve(&mut self, pz: &[u8], limit: u32) -> u32 {
        self.limit = limit; self.count = 0;
        self.g[..81].fill(ALL); self.p[..81].fill(0);
        for c in 0..81 { let ch = pz[c].wrapping_sub(49); if ch < 9 { if !self.assign(0, c, 1 << ch) { return 0; } } }
        self.search(0); self.count
    }
}
fn main() {
    let a: Vec<String> = env::args().collect();
    let n: usize = a[2].parse().unwrap(); let limit: u32 = a[3].parse().unwrap();
    let txt = fs::read_to_string(&a[1]).unwrap();
    let ps: Vec<&[u8]> = txt.lines().filter(|l| !l.is_empty() && !l.starts_with('#') && l.len() >= 81).map(|l| &l.as_bytes()[..81]).take(n).collect();
    let mut s = S { t: tables(), g: vec![0; 81*MAXD], p: vec![0; 81*MAXD], q: [0; 512], guesses: 0, branches: 0, count: 0, limit: 2, sol: [0; 81] };
    let mut best = f64::MAX; let mut chk = 0u64; let mut bad = 0;
    for rep in 0..5 { s.guesses = 0; s.branches = 0; bad = 0; chk = 0;
        let t = Instant::now();
        for p in &ps { let c = s.solve(p, limit); if c != 1 { bad += 1; } chk = chk.wrapping_mul(31).wrapping_add(s.sol[80] as u64 + s.sol[40] as u64); }
        let us = t.elapsed().as_secs_f64()*1e6/ps.len() as f64; if rep > 0 && us < best { best = us; } }
    println!("{:<34} n={:<6} limit={} usec/puzzle={:>8.2} guesses={:>7.2} branches={:>7.2} count!=1:{} chk={}",
        a[1].rsplit('/').next().unwrap(), ps.len(), limit, best, s.guesses as f64/ps.len() as f64, s.branches as f64/ps.len() as f64, bad, chk);
}
