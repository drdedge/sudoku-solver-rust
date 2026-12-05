//! research/simd: front-end prototypes registered with the shared harness.
//!   fe_z4   : AVX-512 round-based front end (3 x 512-bit) + tdoku_port back end
//!   fe_x1   : same algorithm on 9 x 128-bit registers (SSE2/AVX; the wasm-shaped variant)
//!   hydrosudoku : the rival, in the same process (adapter copied from research/competitors)
//! Extra subcommand: `festats --dataset <file> [--n N]` prints front-end coverage and rounds.
use sbench::{BenchSolver, Out, Puz};
use sudoku_engine::tdoku::Tdoku;
use sudoku_engine::{Solver, Stats};

mod fe;
mod solver;
use solver::{ClueBack, Fe};
#[allow(dead_code, unused_imports, static_mut_refs)]
mod tdoku_instr;
mod batch;
mod hydro_adapter;
use fe::{Boards, Node, Outcome, Reg};

fn festats() {
    let args: Vec<String> = std::env::args().collect();
    let get = |k: &str| args.iter().position(|a| a == k).map(|i| args[i + 1].clone());
    let ds = get("--dataset").expect("--dataset");
    let n: usize = get("--n").map(|s| s.parse().unwrap()).unwrap_or(usize::MAX);
    let limit: u32 = get("--limit").map(|s| s.parse().unwrap()).unwrap_or(2);
    let budget: u32 = get("--budget").map(|s| s.parse().unwrap()).unwrap_or(0);
    let open: u32 = get("--open").map(|s| s.parse().unwrap()).unwrap_or(50);
    let all = sbench::load_puzzles(&ds);
    let n = n.min(all.len());
    let mut s = Fe::<fe::Y2, 5, ClueBack>::new("fe_y2", budget, open);
    (s.budget, s.max_open) = (budget, open);
    let mut out = [0u8; 81];
    let (mut total, mut clues) = (0u64, 0u64);
    let mut hist = [0u64; 12];
    for i in 0..n {
        let p = &all[(i as u128 * all.len() as u128 / n as u128) as usize];
        let q: &[u8; 81] = p[..81].try_into().unwrap();
        clues += q.iter().filter(|b| (b'1'..=b'9').contains(b)).count() as u64;
        let (r0, s0) = (s.c.rounds, s.c.solved);
        total += s.solve(q, limit, &mut out) as u64;
        if s.c.solved != s0 {
            hist[((s.c.rounds - r0) as usize).min(11)] += 1;
        }
    }
    println!("rounds histogram of puzzles solved without search (index = rounds, last = 11+): {:?}", hist);
    let c = s.c;
    let f = n as f64;
    let st = c.stuck.max(1) as f64;
    println!(
        "{} n {n} limit {limit} budget {budget} open {open}: solutions {total}; clues/puzzle {:.2}; no-search solved {:.4} contradiction {:.4} stuck {:.4} (of all puzzles: finished by front-end search {:.4}, handed to back end {:.4}); rounds/puzzle {:.3}; stuck puzzles: {:.2} rounds to first fixpoint, {:.1} cells decided; nodes/puzzle {:.4} tried/puzzle {:.4} (back end only: {:.4})",
        ds.rsplit('/').next().unwrap(),
        clues as f64 / f,
        c.solved as f64 / f,
        c.contra as f64 / f,
        c.stuck as f64 / f,
        c.searched as f64 / f,
        c.handed as f64 / f,
        c.rounds as f64 / f,
        c.stuck_rounds as f64 / st,
        c.stuck_decided as f64 / st,
        s.stats().branch_nodes as f64 / f,
        s.stats().candidates_tried as f64 / f,
        solver::Back::stats(&s.back).branch_nodes as f64 / f,
    );
}

/// Rough, unlocked timing for iteration only (never for the record): best-of-passes
/// ns/puzzle for several solvers interleaved in one process, on whatever core it runs.
fn quick() {
    let args: Vec<String> = std::env::args().collect();
    let get = |k: &str| args.iter().position(|a| a == k).map(|i| args[i + 1].clone());
    let ds = get("--dataset").expect("--dataset");
    let n: usize = get("--n").map(|s| s.parse().unwrap()).unwrap_or(usize::MAX);
    let limit: u32 = get("--limit").map(|s| s.parse().unwrap()).unwrap_or(2);
    let passes: usize = get("--passes").map(|s| s.parse().unwrap()).unwrap_or(7);
    let names = get("--solvers").expect("--solvers");
    let all = sbench::load_puzzles(&ds);
    let n = n.min(all.len());
    let puzzles: Vec<Puz> = (0..n).map(|i| all[(i as u128 * all.len() as u128 / n as u128) as usize]).collect();
    let mut solvers: Vec<(String, Box<dyn BenchSolver>)> = names.split(',').map(|nm| (nm.to_string(), make(nm))).collect();
    let mut best = vec![f64::MAX; solvers.len()];
    let mut sums = vec![0u64; solvers.len()];
    for _ in 0..passes {
        for (i, (_, s)) in solvers.iter_mut().enumerate() {
            let mut out: Out = [0; 96];
            let mut sum = 0u64;
            let t = std::time::Instant::now();
            for p in &puzzles {
                sum += s.solve(p, limit, &mut out) as u64 + out[40] as u64 * 0;
            }
            let ns = t.elapsed().as_nanos() as f64 / n as f64;
            best[i] = best[i].min(ns);
            sums[i] = sum;
        }
    }
    for (i, (nm, _)) in solvers.iter().enumerate() {
        println!("{:>14} {:>9.1} ns/puzzle  x{:.3} vs first  (solutions {})", nm, best[i], best[i] / best[0], sums[i]);
    }
}

/// Box/band update counts of the instrumented tdoku copy (build with --features tdcount).
/// `--reduced 1` first runs the front end and feeds tdoku the reduced puzzle (stuck puzzles only).
fn tdstats() {
    let args: Vec<String> = std::env::args().collect();
    let get = |k: &str| args.iter().position(|a| a == k).map(|i| args[i + 1].clone());
    let ds = get("--dataset").expect("--dataset");
    let n: usize = get("--n").map(|s| s.parse().unwrap()).unwrap_or(usize::MAX);
    let limit: u32 = get("--limit").map(|s| s.parse().unwrap()).unwrap_or(2);
    let reduced = get("--reduced").is_some();
    let all = sbench::load_puzzles(&ds);
    let n = n.min(all.len());
    let mut t = tdoku_instr::Tdoku::new();
    let mut out = [0u8; 81];
    let mut used = 0u64;
    for i in 0..n {
        let p = &all[(i as u128 * all.len() as u128 / n as u128) as usize];
        let mut q: [u8; 81] = p[..81].try_into().unwrap();
        if reduced {
            unsafe {
                let s = fe::slices(&q);
                let mut node = Node::<fe::Y2, 5>::root(&s);
                let (o, ones, _) = node.run();
                if o != Outcome::Stuck {
                    continue;
                }
                let mut b = Boards([[0; 4]; 12]);
                node.store(&mut b);
                fe::format(&b, ones, b'0', &mut q);
            }
        }
        used += 1;
        t.solve(&q, limit, &mut out);
    }
    let c = unsafe { tdoku_instr::CNT };
    let f = used as f64;
    let st = t.stats();
    println!(
        "{} limit {limit} reduced {reduced}: puzzles {used}; per puzzle: clues {:.2}, box_restrict calls {:.2} (working {:.2}, loop iterations {:.2}), band_eliminate calls {:.2} (working {:.2}), branch nodes {:.3}",
        ds.rsplit('/').next().unwrap(),
        c[6] as f64 / f,
        c[2] as f64 / f,
        c[3] as f64 / f,
        c[4] as f64 / f,
        c[0] as f64 / f,
        c[1] as f64 / f,
        st.branch_nodes as f64 / f
    );
}

/// Hand-off by state injection into the (copied, instrumented) tdoku engine: the search
/// state is built from the front end's candidate boards, with no clue initialisation.
/// `DIRECT`: install the boxes as given instead of passing them through `box_restrict`.
pub struct InjBack<const DIRECT: bool>(tdoku_instr::Tdoku);
impl<const DIRECT: bool> solver::Back for InjBack<DIRECT> {
    fn new() -> Self {
        InjBack(tdoku_instr::Tdoku::new())
    }
    #[inline]
    fn solve(&mut self, state: &Boards, _ones: fe::X, limit: u32, solution: &mut [u8; 81]) -> u32 {
        self.0.solve_boards(&state.0, DIRECT, limit, solution)
    }
    fn stats(&self) -> Stats {
        self.0.stats()
    }
    fn reset_stats(&mut self) {
        self.0.reset_stats()
    }
}

struct Eng<S: Solver>(S);
impl<S: Solver> BenchSolver for Eng<S> {
    #[inline]
    fn solve(&mut self, puzzle: &Puz, limit: u32, out: &mut Out) -> u32 {
        let p: &[u8; 81] = puzzle[..81].try_into().unwrap();
        let o: &mut [u8; 81] = (&mut out[..81]).try_into().unwrap();
        self.0.solve(p, limit, o)
    }
    fn guesses(&self) -> (u64, u64) {
        (0, 0)
    }
    fn returns_solution(&self, _: u32) -> bool {
        true
    }
    fn guess_def(&self) -> &'static str {
        ""
    }
    fn licence(&self) -> &'static str {
        ""
    }
}

#[cfg(all(target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vl"))]
type Wide = fe::Z4;
#[cfg(all(target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vl"))]
const WIDE_NR: usize = 3;
#[cfg(all(target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vl"))]
const WIDE_N: usize = 4;
#[cfg(not(all(target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vl")))]
type Wide = fe::Y2;
#[cfg(not(all(target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vl")))]
const WIDE_NR: usize = 5;
#[cfg(not(all(target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vl")))]
const WIDE_N: usize = 2;

/// (name, register type, registers, back end, budget, max_open):
///   fe_*   front end, hand-off as extra clues to tdoku_port
///   fes_*  + bounded search on the front-end state before the hand-off
///   fei_*  front end, hand-off by state injection through box_restrict
///   feid_* front end, hand-off by direct state injection
///   fesd_* bounded front-end search + direct state injection
macro_rules! engines {
    ($($name:literal, $reg:ty, $nr:expr, $back:ty, $budget:expr, $open:expr;)*) => {
        fn make(name: &str) -> Box<dyn BenchSolver> {
            match name {
                "tdoku_port" => Box::new(Eng(Tdoku::new())),
                "hydrosudoku" => Box::new(hydro_adapter::Hydro),
                "tdoku_instr" => Box::new(Eng(tdoku_instr::Tdoku::new())),
                $($name => Box::new(Eng(Fe::<$reg, $nr, $back>::new($name, $budget, $open))),)*
                _ => panic!("unknown solver {name}"),
            }
        }
        const ENGINES: &[(&str, sbench::EngineCtor)] = &[
            ("tdoku_instr", || Box::new(tdoku_instr::Tdoku::new())),
            $(($name, || Box::new(Fe::<$reg, $nr, $back>::new($name, $budget, $open))),)*
        ];
    };
}
engines! {
    "fe_x1", fe::X1, 9, ClueBack, 0, 0;
    "fe_y2", fe::Y2, 5, ClueBack, 0, 0;
    "fe_z4", Wide, WIDE_NR, ClueBack, 0, 0;
    "fes_x1", fe::X1, 9, ClueBack, 16, 50;
    "fes_y2", fe::Y2, 5, ClueBack, 16, 50;
    "fes_z4", Wide, WIDE_NR, ClueBack, 16, 50;
    "fei_y2", fe::Y2, 5, InjBack<false>, 0, 0;
    "feid_y2", fe::Y2, 5, InjBack<true>, 0, 0;
    "feid_z4", Wide, WIDE_NR, InjBack<true>, 0, 0;
    "fesd_y2", fe::Y2, 5, InjBack<true>, 16, 50;
    "fesd_z4", Wide, WIDE_NR, InjBack<true>, 16, 50;
}

/// `fixed --dataset f --n N`: only the per-puzzle fixed part of the front end (parse into
/// bit-slices, build the root node, store, format) with no propagation rounds. Used under
/// callgrind to split the front-end cost into fixed work and rounds.
fn fixed() {
    let args: Vec<String> = std::env::args().collect();
    let get = |k: &str| args.iter().position(|a| a == k).map(|i| args[i + 1].clone());
    let ds = get("--dataset").expect("--dataset");
    let n: usize = get("--n").map(|s| s.parse().unwrap()).unwrap_or(usize::MAX);
    let all = sbench::load_puzzles(&ds);
    let n = n.min(all.len());
    let mut out = [0u8; 81];
    let mut sum = 0u64;
    for i in 0..n {
        let p = &all[(i as u128 * all.len() as u128 / n as u128) as usize];
        let q: &[u8; 81] = p[..81].try_into().unwrap();
        unsafe {
            let sl = fe::slices(std::hint::black_box(q));
            let node = Node::<fe::Y2, 5>::root(&sl);
            let mut b = Boards([[0; 4]; 12]);
            node.store(&mut b);
            fe::format(&b, sl[0], b'0', &mut out);
        }
        sum += std::hint::black_box(&out)[40] as u64;
    }
    println!("fixed n {n} checksum {sum}");
}

/// `batch --dataset f --n N [--passes P] [--limit L] [--only w]`: idea 3. Times the
/// cross-puzzle batch (1, 2 and 4 puzzles per register) against the per-puzzle front end
/// in one process, after checking that all of them return identical counts and solutions.
/// `--only w` runs just the batch of width w once (for callgrind).
fn batch_cmd() {
    let args: Vec<String> = std::env::args().collect();
    let get = |k: &str| args.iter().position(|a| a == k).map(|i| args[i + 1].clone());
    let ds = get("--dataset").expect("--dataset");
    let n: usize = get("--n").map(|s| s.parse().unwrap()).unwrap_or(usize::MAX);
    let limit: u32 = get("--limit").map(|s| s.parse().unwrap()).unwrap_or(2);
    let passes: usize = get("--passes").map(|s| s.parse().unwrap()).unwrap_or(7);
    let only: Option<usize> = get("--only").map(|s| s.parse().unwrap());
    let all = sbench::load_puzzles(&ds);
    let n = n.min(all.len());
    let puzzles: Vec<[u8; 81]> =
        (0..n).map(|i| all[(i as u128 * all.len() as u128 / n as u128) as usize][..81].try_into().unwrap()).collect();
    let mut fb = Fe::<fe::Y2, 5, ClueBack>::new("fe_y2", 0, 0);
    let mut out = vec![[0u8; 81]; n];
    let mut cnt = vec![0u8; n];
    let mut run = |w: usize, out: &mut Vec<[u8; 81]>, cnt: &mut Vec<u8>| -> (f64, u64, u64) {
        let t = std::time::Instant::now();
        let (r, b) = match w {
            1 => batch::solve_all::<fe::X1, _>(&puzzles, limit, &mut fb, out, cnt),
            2 => batch::solve_all::<fe::Y2, _>(&puzzles, limit, &mut fb, out, cnt),
            _ => batch::solve_all::<Wide, _>(&puzzles, limit, &mut fb, out, cnt),
        };
        (t.elapsed().as_nanos() as f64 / n as f64, r, b)
    };
    if let Some(w) = only {
        let (_, r, b) = run(w, &mut out, &mut cnt);
        println!("batch width {w}: n {n} solutions {} rounds/batch {:.3}", cnt.iter().map(|&c| c as u64).sum::<u64>(), r as f64 / b as f64);
        return;
    }
    // reference: per-puzzle engines
    let mut refs: Vec<(&str, Box<dyn BenchSolver>)> = vec![("tdoku_port", make("tdoku_port")), ("fe_y2", make("fe_y2")), ("fe_z4", make("fe_z4"))];
    let mut ref_out = vec![[0u8; 81]; n];
    let mut ref_cnt = vec![0u8; n];
    {
        let mut s = Fe::<fe::Y2, 5, ClueBack>::new("fe_y2", 0, 0);
        for i in 0..n {
            ref_cnt[i] = s.solve(&puzzles[i], limit, &mut ref_out[i]) as u8;
        }
    }
    let widths = [1usize, 2, WIDE_N];
    for &w in &widths {
        let (_, r, b) = run(w, &mut out, &mut cnt);
        let mut bad = 0;
        for i in 0..n {
            if cnt[i] != ref_cnt[i] || (cnt[i] == 1 && out[i] != ref_out[i]) {
                bad += 1;
            }
        }
        println!("batch width {w}: n {n} mismatches vs fe_y2 {bad}; rounds/batch {:.3}", r as f64 / b as f64);
    }
    let padded: Vec<Puz> = (0..n).map(|i| all[(i as u128 * all.len() as u128 / n as u128) as usize]).collect();
    let mut best_ref = vec![f64::MAX; refs.len()];
    let mut best = [f64::MAX; 3];
    for _ in 0..passes {
        for (i, (_, s)) in refs.iter_mut().enumerate() {
            let mut o: Out = [0; 96];
            let mut sum = 0u64;
            let t = std::time::Instant::now();
            for q in &padded {
                sum += s.solve(q, limit, &mut o) as u64;
            }
            std::hint::black_box(sum);
            best_ref[i] = best_ref[i].min(t.elapsed().as_nanos() as f64 / n as f64);
        }
        for (k, &w) in widths.iter().enumerate() {
            best[k] = best[k].min(run(w, &mut out, &mut cnt).0);
        }
    }
    for (i, (nm, _)) in refs.iter().enumerate() {
        println!("{:>22} {:>9.1} ns/puzzle  x{:.3} vs tdoku_port", nm, best_ref[i], best_ref[i] / best_ref[0]);
    }
    for (k, &w) in widths.iter().enumerate() {
        println!("{:>20}{w:>2} {:>9.1} ns/puzzle  x{:.3} vs tdoku_port", "batch width", best[k], best[k] / best_ref[0]);
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("batch") {
        return batch_cmd();
    }
    if std::env::args().nth(1).as_deref() == Some("fixed") {
        return fixed();
    }
    if std::env::args().nth(1).as_deref() == Some("festats") {
        return festats();
    }
    if std::env::args().nth(1).as_deref() == Some("quick") {
        return quick();
    }
    if std::env::args().nth(1).as_deref() == Some("tdstats") {
        return tdstats();
    }
    sbench::cli_main_with(ENGINES, &[("hydrosudoku", || Box::new(hydro_adapter::Hydro))]);
}
