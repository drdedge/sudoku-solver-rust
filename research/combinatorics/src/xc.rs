//! Idea 2: plain exact cover (Knuth's Algorithm X with the minimum-remaining-options rule
//! over all 324 items: 81 cells, 81 row-digit, 81 column-digit, 81 box-digit), in bitset
//! form. This is the search tree of DLX / dancing cells with the "S" (MRV) heuristic, up
//! to tie-breaking (ties here: lowest item index, lowest option index). It exists for the
//! node counts; no attempt was made to make the node rate competitive.
//! Stats: branch_nodes = items branched on with >= 2 options; candidates_tried = options
//! tried at those nodes. Items with exactly one option are taken without a node.
use sudoku_engine::{Solver, Stats};

type Opts = [u64; 12];

pub struct Xc {
    item_opts: Vec<Opts>,
    conflict: Vec<Opts>,
    items_of: Vec<[u16; 4]>,
    stats: Stats,
    limit: u32,
    count: u32,
    chosen: Vec<u16>,
    first: [u8; 81],
}

impl Xc {
    pub fn new() -> Self {
        let mut item_opts = vec![[0u64; 12]; 324];
        let mut items_of = vec![[0u16; 4]; 729];
        for r in 0..9 {
            for c in 0..9 {
                for d in 0..9 {
                    let o = r * 81 + c * 9 + d;
                    let its = [r * 9 + c, 81 + r * 9 + d, 162 + c * 9 + d, 243 + (r / 3 * 3 + c / 3) * 9 + d];
                    for (k, &it) in its.iter().enumerate() {
                        item_opts[it][o / 64] |= 1 << (o % 64);
                        items_of[o][k] = it as u16;
                    }
                }
            }
        }
        let mut conflict = vec![[0u64; 12]; 729];
        for o in 0..729 {
            for &it in &items_of[o] {
                for w in 0..12 {
                    conflict[o][w] |= item_opts[it as usize][w];
                }
            }
        }
        Xc { item_opts, conflict, items_of, stats: Stats::default(), limit: 1, count: 0, chosen: Vec::with_capacity(81), first: [0; 81] }
    }

    #[inline]
    fn select(&self, avail: &mut Opts, uncovered: &mut [u64; 6], o: usize) {
        for w in 0..12 {
            avail[w] &= !self.conflict[o][w];
        }
        for &it in &self.items_of[o] {
            uncovered[it as usize / 64] &= !(1 << (it % 64));
        }
    }

    fn search(&mut self, mut avail: Opts, mut uncovered: [u64; 6]) {
        let base = self.chosen.len();
        loop {
            // item with the fewest remaining options
            let (mut best, mut best_n) = (usize::MAX, u32::MAX);
            'scan: for w in 0..6 {
                let mut x = uncovered[w];
                while x != 0 {
                    let it = w * 64 + x.trailing_zeros() as usize;
                    x &= x - 1;
                    let io = &self.item_opts[it];
                    let n: u32 = (0..12).map(|k| (avail[k] & io[k]).count_ones()).sum();
                    if n < best_n {
                        (best, best_n) = (it, n);
                        if n == 0 {
                            break 'scan;
                        }
                    }
                }
            }
            if best == usize::MAX {
                self.count += 1;
                if self.count == 1 {
                    for &o in &self.chosen {
                        self.first[o as usize / 9] = b'1' + (o % 9) as u8;
                    }
                }
                break;
            }
            if best_n == 0 {
                break;
            }
            let io = self.item_opts[best];
            if best_n == 1 {
                let w = (0..12).find(|&k| avail[k] & io[k] != 0).unwrap();
                let o = w * 64 + (avail[w] & io[w]).trailing_zeros() as usize;
                self.chosen.push(o as u16);
                self.select(&mut avail, &mut uncovered, o);
                continue;
            }
            self.stats.branch_nodes += 1;
            for w in 0..12 {
                let mut x = avail[w] & io[w];
                while x != 0 {
                    let o = w * 64 + x.trailing_zeros() as usize;
                    x &= x - 1;
                    self.stats.candidates_tried += 1;
                    let (mut a, mut u) = (avail, uncovered);
                    self.chosen.push(o as u16);
                    self.select(&mut a, &mut u, o);
                    self.search(a, u);
                    self.chosen.pop();
                    if self.count == self.limit {
                        self.chosen.truncate(base);
                        return;
                    }
                }
            }
            break;
        }
        self.chosen.truncate(base);
    }
}

impl Solver for Xc {
    fn name(&self) -> &'static str {
        "xc"
    }
    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        (self.limit, self.count) = (limit, 0);
        self.chosen.clear();
        let mut avail = [u64::MAX; 12];
        avail[11] = (1u64 << (729 - 11 * 64)) - 1;
        let mut uncovered = [u64::MAX; 6];
        uncovered[5] = (1u64 << (324 - 5 * 64)) - 1;
        for i in 0..81 {
            if (b'1'..=b'9').contains(&puzzle[i]) {
                let o = i * 9 + (puzzle[i] - b'1') as usize;
                if avail[o / 64] >> (o % 64) & 1 == 0 {
                    return 0;
                }
                self.chosen.push(o as u16);
                self.select(&mut avail, &mut uncovered, o);
            }
        }
        self.search(avail, uncovered);
        if self.count > 0 {
            *solution = self.first;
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
