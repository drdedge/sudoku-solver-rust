//! Combinatorics research prototypes (see REPORT.md).
//!
//! Engines registered with the shared harness (usable with `solve`, `worker`, `run`):
//!   lab_base   tdoku propagation + tdoku branching through LabState (sanity reference)
//!   tmpl1      lab_base + single-digit template closure at every node (idea 1)
//!   tmpl2      tmpl1 + pairwise template compatibility for digits with short lists
//!   tmpl1r     template closure at the root only
//!   tmplp      tmpl1's closure computed through the product structure, incremental (the cheap version)
//!   tmplq      the integrated version of tmplp on a vendored copy of the engine (src/tdk, src/tq.rs)
//!   tmplq120   tmplq with the closure only at nodes with >= 120 band configurations left
//!   tmplc/volc the closure reduced to a contradiction test (a digit with no template), no eliminations
//!   tmplqs/volts  tmplq/volt, skipping digits whose band network has no cycle (see tq.rs)
//!   vol/volt   PR #14's branching rule in f64 (node counts only), without / with the template closure
//!   volx/volxe PR #14's rule with exact template counts in place of its local estimate (src/vx.rs; node counts)
//!   tmple      tdoku branching + elimination of band configurations with no live template (src/te.rs)
//!   volr0/tmplevr  the vendored SIMD port of PR #14 (src/tdk/volume.rs) without / with tmple's elimination (timed)
//!   tdk_volume the vendored port itself, unchanged search
//!   tevol0/tmplev  PR #14's rule (f64, out of line) without / with tmple's elimination (cost estimate)
//!   xc         plain exact cover with the MRV rule over all 324 items (idea 2; node counts)
//!   la1/la2    lookahead branching (as the engine's lab_la1a / lab_la2a); la1t/la2t add the template closure
//!   guided_a/b/c/d  limit-2 by "find S, then refute F and (X != S)" (idea 4)
//! Extra subcommands (node-count / counting experiments, no timing):
//!   orient     node-count spread of tdoku_port over symmetry orientations (idea 3)
//!   canon      equivalence classes of a dataset under the symmetry group (idea 5)
//!   tmplstats  number of live templates per digit at the root (idea 1)
mod canon;
mod guided;
mod orient;
mod tmpl;
mod tmplp;
#[allow(dead_code, unused_imports, unexpected_cfgs, clippy::all)]
mod tdk;
mod te;
mod tq;
mod vx;
mod xc;

use sudoku_engine::tdoku::lab::LabState;
use sudoku_engine::{Solver, Stats};

/// tdoku's own search written against LabState; shared by the prototypes.
pub struct Search {
    pub stats: Stats,
    pub limit: u32,
    pub count: u32,
    pub first: Option<LabState>,
}

impl Search {
    pub fn new(limit: u32) -> Self {
        Search { stats: Stats::default(), limit, count: 0, first: None }
    }
    pub fn run(&mut self, s: &mut LabState) {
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
            self.run(&mut left);
            if self.count == self.limit {
                return;
            }
        }
        self.stats.candidates_tried += 1;
        if s.decide_band(band, bit, false) {
            self.run(s);
        }
    }
}

struct LabBase {
    stats: Stats,
}

impl Solver for LabBase {
    fn name(&self) -> &'static str {
        "lab_base"
    }
    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        let mut se = Search::new(limit);
        if let Some(mut s) = LabState::from_puzzle(puzzle) {
            se.run(&mut s);
        }
        self.stats.branch_nodes += se.stats.branch_nodes;
        self.stats.candidates_tried += se.stats.candidates_tried;
        if let Some(f) = &se.first {
            *solution = f.solution();
        }
        se.count
    }
    fn stats(&self) -> Stats {
        self.stats
    }
    fn reset_stats(&mut self) {
        self.stats = Stats::default();
    }
}

/// `--key value` lookup for the extra subcommands.
pub fn arg(args: &[String], key: &str) -> Option<String> {
    let k = format!("--{key}");
    args.iter().position(|a| *a == k).and_then(|i| args.get(i + 1).cloned())
}
pub fn arg_num<T: std::str::FromStr>(args: &[String], key: &str, d: T) -> T {
    arg(args, key).and_then(|s| s.parse().ok()).unwrap_or(d)
}
/// Same deterministic stride sample as the harness.
pub fn stride(total: usize, n: usize) -> Vec<usize> {
    if n == 0 || n >= total {
        return (0..total).collect();
    }
    (0..n).map(|i| (i as u128 * total as u128 / n as u128) as usize).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("orient") => orient::main(&args[2..]),
        Some("canon") => canon::main(&args[2..]),
        Some("tmplstats") => tmpl::stats_main(&args[2..]),
        Some("after1") => guided::after1_main(&args[2..]),
        _ => sbench::cli_main(&[
            ("lab_base", || Box::new(LabBase { stats: Stats::default() })),
            ("tmpl1", || Box::new(tmpl::Tmpl::new("tmpl1", 1, false))),
            ("tmpl2", || Box::new(tmpl::Tmpl::new("tmpl2", 2, false))),
            ("tmpl1r", || Box::new(tmpl::Tmpl::new("tmpl1r", 1, true))),
            ("tmplp", || Box::new(tmplp::TmplP::new())),
            ("tq_base", || Box::new(tq::Tq::new("tq_base", false, false))),
            ("tmplq", || Box::new(tq::Tq::new("tmplq", false, true))),
            ("tmplq120", || Box::new(tq::Tq::with_min_weight("tmplq120", false, true, 120))),
            ("tmplc", || Box::new(tq::Tq::check_only("tmplc", false))),
            ("volc", || Box::new(tq::Tq::check_only("volc", true))),
            ("tmplqs", || Box::new(tq::Tq::star_skip("tmplqs", false, 0))),
            ("volts", || Box::new(tq::Tq::star_skip("volts", true, 0))),
            ("vol", || Box::new(tq::Tq::new("vol", true, false))),
            ("volt", || Box::new(tq::Tq::new("volt", true, true))),
            ("volx", || Box::new(vx::Vx::new("volx", false))),
            ("volxe", || Box::new(vx::Vx::new("volxe", true))),
            ("vole", || Box::new(vx::Vx::with_pr_score("vole"))),
            ("tmple", || Box::new(te::Te::new())),
            ("volr0", || Box::new(te::Te::real_volume("volr0", false))),
            ("tmplevr", || Box::new(te::Te::real_volume("tmplevr", true))),
            ("tdk_volume", || Box::new(tdk::volume::Volume::new())),
            ("tevol0", || Box::new(te::Te::variant("tevol0", true, false))),
            ("tmplev", || Box::new(te::Te::variant("tmplev", true, true))),
            ("xc", || Box::new(xc::Xc::new())),
            ("la1", || Box::new(tmplp::LaT::new("la1", 1, false))),
            ("la1t", || Box::new(tmplp::LaT::new("la1t", 1, true))),
            ("la2", || Box::new(tmplp::LaT::new("la2", 2, false))),
            ("la2t", || Box::new(tmplp::LaT::new("la2t", 2, true))),
            ("guided_a", || Box::new(guided::Guided::new("guided_a", b'a'))),
            ("guided_b", || Box::new(guided::Guided::new("guided_b", b'b'))),
            ("guided_c", || Box::new(guided::Guided::new("guided_c", b'c'))),
            ("guided_d", || Box::new(guided::Guided::new("guided_d", b'd'))),
        ]),
    }
}
