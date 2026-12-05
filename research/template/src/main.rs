//! Minimal research prototype: registers one engine with the shared harness.
//! Every sbench subcommand then works with it (`solve`, `worker`, `run`), so it is timed
//! and validated exactly like the built-in engines.
use sudoku_engine::tdoku::lab::LabState;
use sudoku_engine::{Solver, Stats};

/// Example: tdoku propagation with tdoku's own branching rule, written against LabState.
struct Example {
    stats: Stats,
    limit: u32,
    count: u32,
    first: Option<LabState>,
}

impl Example {
    fn search(&mut self, s: &mut LabState) {
        let Some((band, bit)) = s.default_choice() else {
            self.count += 1;
            if self.first.is_none() {
                self.first = Some(*s);
            }
            return;
        };
        self.stats.branch_nodes += 1;
        let mut left = *s;
        self.stats.candidates_tried += 1;
        if left.decide_band(band, bit, true) {
            self.search(&mut left);
            if self.count == self.limit {
                return;
            }
        }
        self.stats.candidates_tried += 1;
        if s.decide_band(band, bit, false) {
            self.search(s);
        }
    }
}

impl Solver for Example {
    fn name(&self) -> &'static str {
        "example"
    }
    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        (self.limit, self.count, self.first) = (limit, 0, None);
        if let Some(mut s) = LabState::from_puzzle(puzzle) {
            self.search(&mut s);
        }
        if let Some(f) = &self.first {
            *solution = f.solution();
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

fn main() {
    sbench::cli_main(&[("example", || Box::new(Example { stats: Stats::default(), limit: 1, count: 0, first: None }))]);
}
