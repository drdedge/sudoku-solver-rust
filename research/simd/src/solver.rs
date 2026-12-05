//! Front end + optional bounded search on the front-end state + tdoku_port back end.
use crate::fe::{self, Boards, Node, Outcome, Reg, X};
use sudoku_engine::tdoku::Tdoku;
use sudoku_engine::{Solver, Stats};

/// What the front end needs from a search engine: finish a puzzle from the front end's
/// fixpoint state (`state` = candidate boards, `ones` = decided cells).
pub trait Back {
    fn new() -> Self;
    fn solve(&mut self, state: &Boards, ones: X, limit: u32, solution: &mut [u8; 81]) -> u32;
    fn stats(&self) -> Stats;
    fn reset_stats(&mut self);
}

/// Hand-off through the public interface of today's engine: the decided cells become extra
/// clues of an ordinary puzzle, which `tdoku_port` then initialises from scratch.
pub struct ClueBack(pub Tdoku);
impl Back for ClueBack {
    fn new() -> Self {
        ClueBack(Tdoku::new())
    }
    #[inline]
    fn solve(&mut self, state: &Boards, ones: X, limit: u32, solution: &mut [u8; 81]) -> u32 {
        let mut aug = [0u8; 81];
        unsafe { fe::format(state, ones, b'0', &mut aug) };
        self.0.solve(&aug, limit, solution)
    }
    fn stats(&self) -> Stats {
        self.0.stats()
    }
    fn reset_stats(&mut self) {
        self.0.reset_stats()
    }
}

#[derive(Default, Clone, Copy)]
pub struct FeCounters {
    pub solved: u64,
    pub contra: u64,
    pub stuck: u64,
    pub searched: u64,
    pub handed: u64,
    pub rounds: u64,
    pub stuck_rounds: u64,
    pub stuck_decided: u64,
}

/// Front end + (optional) bounded search on the front-end state + tdoku_port back end.
pub struct Fe<R: Reg, const NR: usize, B: Back = ClueBack> {
    pub back: B,
    pub c: FeCounters,
    name: &'static str,
    /// Search on the front-end state for at most this many branch nodes (0 = never) ...
    pub budget: u32,
    /// ... and only if at most this many cells are undecided at the first fixpoint ...
    pub max_open: u32,
    /// ... and the front end decided at least this many cells beyond the clues (a puzzle on
    /// which propagation got nowhere is a search puzzle: give it to the back end at once).
    pub min_new: u32,
    stats: Stats,
    limit: u32,
    count: u32,
    guesses: u32,
    aborted: bool,
    first: Boards,
    _r: core::marker::PhantomData<R>,
}

impl<R: Reg, const NR: usize, B: Back> Fe<R, NR, B> {
    pub fn new(name: &'static str, budget: u32, max_open: u32) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let env = |k: &str, d: u32| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        #[cfg(target_arch = "wasm32")]
        let env = |_k: &str, d: u32| d;
        Fe {
            back: B::new(),
            c: FeCounters::default(),
            name,
            budget: env("FE_BUDGET", budget),
            max_open: env("FE_OPEN", max_open),
            min_new: env("FE_MINNEW", 6),
            stats: Stats::default(),
            limit: 1,
            count: 0,
            guesses: 0,
            aborted: false,
            first: Boards([[0; 4]; 12]),
            _r: core::marker::PhantomData,
        }
    }

    /// `node` is at a fixpoint with undecided cells: branch on a cell with the fewest
    /// candidates (a two-candidate cell if there is one).
    unsafe fn search(&mut self, node: &mut Node<R, NR>) {
        if self.guesses >= self.budget {
            self.aborted = true;
            return;
        }
        self.guesses += 1;
        self.stats.branch_nodes += 1;
        let mut b = Boards([[0; 4]; 12]);
        node.store(&mut b);
        let (mut band, mut bit, mut best) = (0usize, 0u32, 0u32);
        for bd in 0..3 {
            let (mut c1, mut c2, mut c3) = (0u32, 0u32, 0u32);
            for d in 0..9 {
                let w = b.0[d][bd];
                c3 |= c2 & w;
                c2 |= c1 & w;
                c1 |= w;
            }
            let two = c2 & !c3;
            if two != 0 {
                (band, bit, best) = (bd, two & two.wrapping_neg(), 2);
                break;
            }
            if c2 != 0 && best == 0 {
                (band, bit, best) = (bd, c2 & c2.wrapping_neg(), 3);
            }
        }
        debug_assert!(best != 0);
        let mut ds = [0usize; 9];
        let mut nd = 0;
        for d in 0..9 {
            if b.0[d][band] & bit != 0 {
                ds[nd] = d;
                nd += 1;
            }
        }
        for i in 0..nd {
            self.stats.candidates_tried += 1;
            if i + 1 < nd {
                let mut c = *node;
                c.place(ds[i], band, bit);
                self.descend(&mut c);
                if self.count >= self.limit || self.aborted {
                    return;
                }
                node.remove(ds[i], band, bit);
            } else {
                node.place(ds[i], band, bit);
                self.descend(node);
            }
        }
    }

    unsafe fn descend(&mut self, node: &mut Node<R, NR>) {
        let (outcome, _, rounds) = node.run();
        self.c.rounds += rounds as u64;
        match outcome {
            Outcome::Solved => {
                self.count += 1;
                if self.count == 1 {
                    node.store(&mut self.first);
                }
            }
            Outcome::Contradiction => {}
            Outcome::Stuck => self.search(node),
        }
    }
}

impl<R: Reg, const NR: usize, B: Back> Solver for Fe<R, NR, B> {
    fn name(&self) -> &'static str {
        self.name
    }
    #[inline]
    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        unsafe {
            let s = fe::slices(puzzle);
            let mut node = Node::<R, NR>::root(&s);
            let (outcome, ones, rounds) = node.run();
            self.c.rounds += rounds as u64;
            match outcome {
                Outcome::Solved => {
                    self.c.solved += 1;
                    let mut state = Boards([[0; 4]; 12]);
                    node.store(&mut state);
                    fe::format(&state, ones, b'0', solution);
                    1
                }
                Outcome::Contradiction => {
                    self.c.contra += 1;
                    0
                }
                Outcome::Stuck => {
                    self.c.stuck += 1;
                    self.c.stuck_rounds += rounds as u64;
                    let w = fe::x_to_words(ones);
                    let decided = w[0].count_ones() + w[1].count_ones() + w[2].count_ones();
                    self.c.stuck_decided += decided as u64;
                    let w = fe::x_to_words(s[0]);
                    let clues = w[0].count_ones() + w[1].count_ones() + w[2].count_ones();
                    if self.budget > 0 && 81 - decided <= self.max_open && decided - clues >= self.min_new {
                        (self.limit, self.count, self.guesses, self.aborted) = (limit, 0, 0, false);
                        let mut root = node;
                        self.search(&mut root);
                        if !self.aborted {
                            self.c.searched += 1;
                            if self.count > 0 {
                                fe::format(&self.first, fe::allx(), b'0', solution);
                            }
                            return self.count;
                        }
                    }
                    self.c.handed += 1;
                    let mut state = Boards([[0; 4]; 12]);
                    node.store(&mut state);
                    self.back.solve(&state, ones, limit, solution)
                }
            }
        }
    }
    fn stats(&self) -> Stats {
        let b = self.back.stats();
        Stats { branch_nodes: b.branch_nodes + self.stats.branch_nodes, candidates_tried: b.candidates_tried + self.stats.candidates_tried }
    }
    fn reset_stats(&mut self) {
        self.back.reset_stats();
        self.stats = Stats::default();
    }
}

