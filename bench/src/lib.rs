//! sbench: the single source of truth for native timings.
//!
//! Every solver (Rust engines and C/C++ solvers via FFI) is driven through the same
//! loop, the same timing boundary and the same validation:
//!
//! * one child process per (solver, dataset, mode), pinned to one core;
//! * a qualification pass with per-puzzle timing, a per-puzzle time limit enforced by a
//!   watchdog thread on another core, and full validation against frozen golden answers;
//! * warm-up passes, then N timed passes. A pass is timed as a whole (two clock reads
//!   per pass, none per puzzle). The timed region contains exactly: the call into the
//!   solver for every puzzle, with the solver writing its solution into a preallocated
//!   buffer. Parsing, golden lookup and validation are outside it;
//! * every timed pass is validated after the clock stops. Any mismatch voids the result.
//!
//! Modes: `--limit 1` (first solution) and `--limit 2` (uniqueness proof). They are
//! separate workloads; the report generator never puts them in one table.

mod ffi;
mod props;

use std::collections::HashMap;
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use sudoku_engine::{grid, Solver};

/// Puzzle record: 81 bytes + NUL (tdoku-style C solvers read byte 81 to tell a
/// vanilla puzzle from a 729-char pencilmark one).
pub type Puz = [u8; 82];
/// Output record with slack, because some C solvers NUL-terminate their output.
pub type Out = [u8; 96];

/// What the harness drives. Rust engines and FFI solvers both implement this.
pub trait BenchSolver {
    fn solve(&mut self, puzzle: &Puz, limit: u32, out: &mut Out) -> u32;
    /// (branch nodes, candidates tried), cumulative. FFI solvers report their own
    /// `num_guesses` in the first slot; see `guess_def`.
    fn guesses(&self) -> (u64, u64);
    /// Whether `out` holds a solution after a call with this limit.
    fn returns_solution(&self, limit: u32) -> bool;
    /// False if the solver cannot run this mode (e.g. it ignores `limit`).
    fn supports_limit(&self, _limit: u32) -> bool {
        true
    }
    fn guess_def(&self) -> &'static str;
    fn licence(&self) -> &'static str;
}

struct Engine(Box<dyn Solver>);
impl BenchSolver for Engine {
    #[inline]
    fn solve(&mut self, puzzle: &Puz, limit: u32, out: &mut Out) -> u32 {
        let p: &[u8; 81] = puzzle[..81].try_into().unwrap();
        let o: &mut [u8; 81] = (&mut out[..81]).try_into().unwrap();
        self.0.solve(p, limit, o)
    }
    fn guesses(&self) -> (u64, u64) {
        let s = self.0.stats();
        (s.branch_nodes, s.candidates_tried)
    }
    fn returns_solution(&self, _limit: u32) -> bool {
        true
    }
    fn guess_def(&self) -> &'static str {
        "branch_nodes + candidates_tried"
    }
    fn licence(&self) -> &'static str {
        "this repo"
    }
}

/// Extra engines registered by a research binary (see `cli_main`).
pub type EngineCtor = fn() -> Box<dyn Solver>;
static EXTRA: std::sync::OnceLock<Vec<(&'static str, EngineCtor)>> = std::sync::OnceLock::new();
/// Extra solvers registered at the harness level (foreign code with its own conventions
/// about which modes return a solution; see `cli_main_with`).
pub type BenchCtor = fn() -> Box<dyn BenchSolver>;
static EXTRA_BENCH: std::sync::OnceLock<Vec<(&'static str, BenchCtor)>> = std::sync::OnceLock::new();

fn make_solver(name: &str) -> Option<Box<dyn BenchSolver>> {
    if let Some((_, ctor)) = EXTRA_BENCH.get().and_then(|v| v.iter().find(|(n, _)| *n == name)) {
        return Some(ctor());
    }
    if let Some((_, ctor)) = EXTRA.get().and_then(|v| v.iter().find(|(n, _)| *n == name)) {
        return Some(Box::new(Engine(ctor())));
    }
    if let Some(e) = sudoku_engine::by_name(name) {
        return Some(Box::new(Engine(e)));
    }
    ffi::by_name(name)
}

fn all_solver_names() -> Vec<String> {
    let mut v: Vec<String> = EXTRA.get().map(|v| v.iter().map(|(n, _)| n.to_string()).collect()).unwrap_or_default();
    v.extend(EXTRA_BENCH.get().into_iter().flatten().map(|(n, _)| n.to_string()));
    v.extend(sudoku_engine::ENGINES.iter().map(|s| s.to_string()));
    v.extend(ffi::FFI_SOLVERS.iter().map(|s| s.name.to_string()));
    v
}

// ---------------------------------------------------------------------------------------
// corpus
// ---------------------------------------------------------------------------------------

pub fn load_puzzles(path: &str) -> Vec<Puz> {
    let txt = std::fs::read(path).unwrap_or_else(|e| die(&format!("cannot read {path}: {e}")));
    let mut v = Vec::new();
    for line in txt.split(|&b| b == b'\n') {
        if line.len() < 81 || line[0] == b'#' {
            continue;
        }
        let mut p = [0u8; 82];
        for i in 0..81 {
            p[i] = if (b'1'..=b'9').contains(&line[i]) { line[i] } else { b'.' };
        }
        v.push(p);
    }
    v
}

/// Golden line: `<81 digits or 81 zeros> <count as found with limit 2>`.
fn load_golden(path: &str) -> Vec<([u8; 81], u8)> {
    let txt = std::fs::read(path).unwrap_or_else(|e| die(&format!("cannot read golden {path}: {e}")));
    txt.split(|&b| b == b'\n')
        .filter(|l| l.len() >= 83)
        .map(|l| (l[..81].try_into().unwrap(), l[82] - b'0'))
        .collect()
}

/// Deterministic subset: `prefix` = first n, `stride` = n evenly spaced puzzles.
fn select(total: usize, n: usize, sample: &str) -> Vec<usize> {
    if n == 0 || n >= total {
        return (0..total).collect();
    }
    match sample {
        "prefix" => (0..n).collect(),
        "stride" => (0..n).map(|i| (i as u128 * total as u128 / n as u128) as usize).collect(),
        _ => die("--sample must be prefix or stride"),
    }
}

// ---------------------------------------------------------------------------------------
// small utilities
// ---------------------------------------------------------------------------------------

fn die(msg: &str) -> ! {
    eprintln!("sbench: {msg}");
    std::process::exit(2)
}

struct Args(HashMap<String, String>);
impl Args {
    fn parse(it: impl Iterator<Item = String>) -> Self {
        let v: Vec<String> = it.collect();
        let mut m = HashMap::new();
        let mut i = 0;
        while i < v.len() {
            let k = v[i].strip_prefix("--").unwrap_or_else(|| die(&format!("unexpected argument {}", v[i])));
            if i + 1 < v.len() && !v[i + 1].starts_with("--") {
                m.insert(k.to_string(), v[i + 1].clone());
                i += 2;
            } else {
                m.insert(k.to_string(), "1".into());
                i += 1;
            }
        }
        Args(m)
    }
    fn get(&self, k: &str) -> Option<&str> {
        self.0.get(k).map(|s| s.as_str())
    }
    fn str(&self, k: &str, d: &str) -> String {
        self.get(k).unwrap_or(d).to_string()
    }
    fn num<T: std::str::FromStr>(&self, k: &str, d: T) -> T {
        match self.get(k) {
            Some(s) => s.parse().unwrap_or_else(|_| die(&format!("bad value for --{k}"))),
            None => d,
        }
    }
    fn req(&self, k: &str) -> String {
        self.get(k).unwrap_or_else(|| die(&format!("missing --{k}"))).to_string()
    }
}

fn jstr(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o += "\\\"",
            '\\' => o += "\\\\",
            '\n' => o += "\\n",
            c if (c as u32) < 0x20 => o += &format!("\\u{:04x}", c as u32),
            c => o.push(c),
        }
    }
    o + "\""
}

extern "C" {
    fn sched_setaffinity(pid: i32, cpusetsize: usize, mask: *const u64) -> i32;
}
fn pin_to(cpus: &[usize]) -> bool {
    let mut mask = [0u64; 16];
    for &c in cpus {
        mask[c / 64] |= 1 << (c % 64);
    }
    unsafe { sched_setaffinity(0, 128, mask.as_ptr()) == 0 }
}

fn cmd_out(cmd: &str, args: &[&str]) -> String {
    std::process::Command::new(cmd)
        .args(args)
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

/// Hardware, compiler, flags and commit: attached to every result row.
fn env_json() -> String {
    let cpuinfo = std::fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    let field = |k: &str| {
        cpuinfo
            .lines()
            .find(|l| l.starts_with(k))
            .and_then(|l| l.split(':').nth(1))
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    };
    let flags = field("flags");
    let isa: Vec<&str> = ["sse4_1", "avx2", "bmi2", "avx512f", "avx512bw", "avx512vl", "avx512_bitalg", "avx512_vpopcntdq", "avx512vbmi", "gfni"]
        .into_iter()
        .filter(|f| flags.split(' ').any(|x| x == *f))
        .collect();
    let commit = cmd_out("git", &["rev-parse", "HEAD"]);
    let dirty = !cmd_out("git", &["status", "--porcelain", "--untracked-files=no"]).is_empty();
    let rustc = cmd_out("rustc", &["-V"]);
    let ffi_info = std::fs::read_to_string(format!(
        "{}/../third_party/build/BUILD_INFO_{}.txt",
        env!("CARGO_MANIFEST_DIR"),
        env!("SBENCH_FFI_FLAVOUR")
    ))
    .unwrap_or_default();
    format!(
        "{{\"cpu\":{},\"cpu_model_id\":{},\"cpu_mhz\":{},\"nproc\":{},\"isa\":{},\"hypervisor\":{},\"kernel\":{},\"rustc\":{},\"rustflags\":{},\"profile\":{},\"opt_level\":{},\"target\":{},\"target_features\":{},\"build_tag\":{},\"ffi_flavour\":{},\"ffi_build\":{},\"commit\":{},\"dirty\":{}}}",
        jstr(&field("model name")),
        jstr(&format!("family {} model {} stepping {}", field("cpu family"), field("model\t"), field("stepping"))),
        jstr(&field("cpu MHz")),
        std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0),
        jstr(&isa.join(" ")),
        flags.split(' ').any(|x| x == "hypervisor"),
        jstr(&cmd_out("uname", &["-sr"])),
        jstr(&rustc),
        jstr(env!("SBENCH_RUSTFLAGS")),
        jstr(&format!("{} lto=fat codegen-units=1 panic=abort", env!("SBENCH_PROFILE"))),
        jstr(env!("SBENCH_OPT_LEVEL")),
        jstr(env!("SBENCH_TARGET")),
        jstr(env!("SBENCH_TARGET_FEATURES")),
        jstr(env!("SBENCH_BUILD_TAG")),
        jstr(env!("SBENCH_FFI_FLAVOUR")),
        jstr(ffi_info.trim()),
        jstr(&commit),
        dirty
    )
}

// ---------------------------------------------------------------------------------------
// worker: one (solver, dataset, mode) measurement in this process
// ---------------------------------------------------------------------------------------

/// Expected count and whether the solution is checked exactly or only for validity.
fn check(puzzle: &Puz, golden: &([u8; 81], u8), limit: u32, count: u32, out: &Out, has_sol: bool) -> Result<(), String> {
    let expect = (golden.1 as u32).min(limit);
    if count != expect {
        return Err(format!("count {count}, expected {expect}"));
    }
    if expect >= 1 && has_sol {
        let sol: &[u8; 81] = out[..81].try_into().unwrap();
        if golden.1 == 1 {
            if sol != &golden.0 {
                return Err("solution differs from golden".into());
            }
        } else if !grid::solves(puzzle[..81].try_into().unwrap(), sol) {
            return Err("returned grid is not a solution".into());
        }
    }
    Ok(())
}

fn worker(a: &Args) {
    let solver_name = a.req("solver");
    let dataset = a.req("dataset");
    let golden_path = a.req("golden");
    let limit: u32 = a.num("limit", 2);
    let n_cap: usize = a.num("n", 0);
    let sample = a.str("sample", "stride");
    let warmup: usize = a.num("warmup", 3);
    let warmup_ms: u64 = a.num("warmup-ms", 300);
    let passes: usize = a.num("passes", 15);
    let min_time_ms: u64 = a.num("min-time-ms", 1000);
    let max_passes: usize = a.num("max-passes", 2000);
    let cpu: usize = a.num("cpu", 3);
    let timeout_ms: u64 = a.num("timeout-ms", 2000);
    let permute: u64 = a.num("permute", 0);
    let name = a.str("name", std::path::Path::new(&dataset).file_name().unwrap().to_str().unwrap());

    let all = load_puzzles(&dataset);
    let gold_all = load_golden(&golden_path);
    if all.len() != gold_all.len() {
        die(&format!("{dataset}: {} puzzles but {} golden lines", all.len(), gold_all.len()));
    }
    let total = all.len();
    let idx = select(total, n_cap, &sample);
    let mut puzzles: Vec<Puz> = idx.iter().map(|&i| all[i]).collect();
    let mut golden: Vec<([u8; 81], u8)> = idx.iter().map(|&i| gold_all[i]).collect();
    if permute != 0 {
        // Robustness mode: apply a random validity-preserving transform to each puzzle
        // (and the same transform to its golden solution).
        let mut rng = grid::Rng::new(permute);
        for (p, g) in puzzles.iter_mut().zip(golden.iter_mut()) {
            let t = grid::Transform::random(&mut rng);
            let q = t.apply(p[..81].try_into().unwrap());
            p[..81].copy_from_slice(&q);
            if g.1 >= 1 {
                g.0 = t.apply(&g.0);
            }
        }
    }
    drop(all);
    drop(gold_all);
    let n = puzzles.len();
    let mut solver = make_solver(&solver_name).unwrap_or_else(|| die(&format!("unknown solver {solver_name}; known: {}", all_solver_names().join(","))));
    let has_sol = solver.returns_solution(limit);

    let head = format!(
        "\"solver\":{},\"dataset\":{},\"n\":{},\"n_total\":{},\"sample\":{},\"limit\":{},\"mode\":{},\"permute\":{},\"returns_solution\":{},\"guess_def\":{},\"licence\":{},\"cpu\":{}",
        jstr(&solver_name),
        jstr(&name),
        n,
        total,
        jstr(if n == total { "all" } else { &sample }),
        limit,
        jstr(if limit == 1 { "first" } else { "unique" }),
        permute,
        has_sol,
        jstr(solver.guess_def()),
        jstr(solver.licence()),
        cpu
    );
    let env = env_json();
    let fail = |status: &str, detail: String| -> ! {
        println!("{{\"status\":{},{},\"detail\":{},\"env\":{}}}", jstr(status), head, jstr(&detail), env);
        std::io::stdout().flush().ok();
        std::process::exit(0)
    };

    if !solver.supports_limit(limit) {
        fail("unsupported", format!("{solver_name} does not implement limit {limit} (it ignores the limit argument, or never checks for a second solution)"));
    }

    // Watchdog: lives on the other cores. `beat` = deadline in ns since `epoch`, 0 = idle.
    let epoch = Instant::now();
    let beat = Arc::new(AtomicU64::new(0));
    let cur = Arc::new(AtomicU64::new(0));
    {
        let (beat, cur) = (beat.clone(), cur.clone());
        let (head, env) = (head.clone(), env.clone());
        let others: Vec<usize> = (0..std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)).filter(|&c| c != cpu).collect();
        std::thread::spawn(move || {
            if !others.is_empty() {
                pin_to(&others);
            }
            loop {
                std::thread::sleep(Duration::from_millis(5));
                let d = beat.load(Ordering::Relaxed);
                if d != 0 && epoch.elapsed().as_nanos() as u64 > d {
                    println!(
                        "{{\"status\":\"timeout\",{},\"detail\":{},\"env\":{}}}",
                        head,
                        jstr(&format!("exceeded time limit at puzzle index {}", cur.load(Ordering::Relaxed))),
                        env
                    );
                    std::io::stdout().flush().ok();
                    std::process::exit(0);
                }
            }
        });
    }
    if !pin_to(&[cpu]) {
        die(&format!("cannot pin to cpu {cpu}"));
    }

    let mut out: Vec<Out> = vec![[0u8; 96]; n];

    // Qualification pass: per-puzzle timing + limit, full validation, guess statistics.
    let mut puzzle_ns = vec![0u32; n];
    let mut puzzle_guess = vec![0u32; n];
    let (g0, c0) = solver.guesses();
    let mut gprev = g0;
    let q_start = Instant::now();
    for i in 0..n {
        cur.store(i as u64, Ordering::Relaxed);
        beat.store(epoch.elapsed().as_nanos() as u64 + timeout_ms * 1_000_000, Ordering::Relaxed);
        let t = Instant::now();
        let count = solver.solve(&puzzles[i], limit, &mut out[i]);
        puzzle_ns[i] = t.elapsed().as_nanos().min(u32::MAX as u128) as u32;
        beat.store(0, Ordering::Relaxed);
        let g = solver.guesses().0;
        puzzle_guess[i] = (g - gprev).min(u32::MAX as u64) as u32;
        gprev = g;
        if let Err(e) = check(&puzzles[i], &golden[i], limit, count, &out[i], has_sol) {
            fail("wrong", format!("qualification pass, puzzle index {i} ({}): {e}", String::from_utf8_lossy(&puzzles[i][..81])));
        }
    }
    let q_ns = q_start.elapsed().as_nanos() as u64;
    let (g1, c1) = solver.guesses();
    let no_guess = puzzle_guess.iter().filter(|&&g| g == 0).count();
    if let Some(path) = a.get("dump") {
        let mut f = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
        writeln!(f, "index,clues,qual_ns,guesses").unwrap();
        for i in 0..n {
            writeln!(f, "{},{},{},{}", idx[i], grid::clue_count(puzzles[i][..81].try_into().unwrap()), puzzle_ns[i], puzzle_guess[i]).unwrap();
        }
    }

    let pass_budget_ns = 20 * q_ns + 2_000_000_000;
    let run_pass = |solver: &mut Box<dyn BenchSolver>, out: &mut Vec<Out>| -> (u64, u64) {
        beat.store(epoch.elapsed().as_nanos() as u64 + pass_budget_ns, Ordering::Relaxed);
        let mut sum = 0u64;
        let t = Instant::now();
        for i in 0..n {
            sum += solver.solve(&puzzles[i], limit, &mut out[i]) as u64;
        }
        let ns = t.elapsed().as_nanos() as u64;
        beat.store(0, Ordering::Relaxed);
        (ns, sum)
    };
    let expect_sum: u64 = golden.iter().map(|g| (g.1 as u32).min(limit) as u64).sum();
    let validate = |out: &Vec<Out>, sum: u64, what: &str| -> Result<(), String> {
        if sum != expect_sum {
            return Err(format!("{what}: sum of counts {sum}, expected {expect_sum}"));
        }
        if has_sol {
            for i in 0..n {
                let sol: &[u8; 81] = out[i][..81].try_into().unwrap();
                let ok = match golden[i].1.min(limit as u8) {
                    0 => true,
                    _ if golden[i].1 == 1 => sol == &golden[i].0,
                    _ => grid::solves(puzzles[i][..81].try_into().unwrap(), sol),
                };
                if !ok {
                    return Err(format!("{what}: wrong solution at puzzle index {i}"));
                }
            }
        }
        Ok(())
    };

    // Warm-up.
    let mut warm = Vec::new();
    let w_start = Instant::now();
    while warm.len() < warmup || (w_start.elapsed().as_millis() as u64) < warmup_ms {
        let (ns, sum) = run_pass(&mut solver, &mut out);
        if let Err(e) = validate(&out, sum, "warm-up pass") {
            fail("wrong", e);
        }
        warm.push(ns);
        if warm.len() >= max_passes {
            break;
        }
    }
    // Timed passes.
    let mut times = Vec::new();
    let t_start = Instant::now();
    while times.len() < passes || ((t_start.elapsed().as_millis() as u64) < min_time_ms && times.len() < max_passes) {
        let (ns, sum) = run_pass(&mut solver, &mut out);
        if let Err(e) = validate(&out, sum, "timed pass") {
            fail("wrong", e);
        }
        times.push(ns);
    }
    let mut sorted = times.clone();
    sorted.sort();
    let median = sorted[sorted.len() / 2] as f64;
    let best = sorted[0] as f64;
    let us = |ns: f64| ns / 1e3 / n as f64;
    let pps = |ns: f64| n as f64 / (ns / 1e9);
    let mut pn = puzzle_ns.clone();
    pn.sort();
    let pct = |p: f64| pn[((pn.len() - 1) as f64 * p) as usize];
    let max_i = (0..n).max_by_key(|&i| puzzle_ns[i]).unwrap_or(0);
    let list = |v: &[u64]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",");
    println!(
        "{{\"status\":\"ok\",{head},\"median_us\":{:.4},\"best_us\":{:.4},\"median_pps\":{:.0},\"best_pps\":{:.0},\"passes\":{},\"pass_ns\":[{}],\"warmup_ns\":[{}],\"qual_us\":{:.4},\"puzzle_ns\":{{\"p50\":{},\"p90\":{},\"p99\":{},\"max\":{},\"max_index\":{}}},\"guesses_per_puzzle\":{:.4},\"candidates_per_puzzle\":{:.4},\"no_guess_pct\":{:.2},\"timeout_ms\":{},\"env\":{}}}",
        us(median),
        us(best),
        pps(median),
        pps(best),
        times.len(),
        list(&times),
        list(&warm),
        us(q_ns as f64),
        pct(0.5),
        pct(0.9),
        pct(0.99),
        pn[pn.len() - 1],
        idx[max_i],
        (g1 - g0) as f64 / n as f64,
        (c1 - c0) as f64 / n as f64,
        100.0 * no_guess as f64 / n as f64,
        timeout_ms,
        env
    );
}

// ---------------------------------------------------------------------------------------
// golden: freeze answers (solution + count with limit 2) for a dataset
// ---------------------------------------------------------------------------------------

fn golden(a: &Args) {
    let dataset = a.req("dataset");
    let out_path = a.req("out");
    let threads: usize = a.num("threads", 3);
    let engine = a.str("solver", "faithful");
    let puzzles = Arc::new(load_puzzles(&dataset));
    let n = puzzles.len();
    let chunk = (n + threads - 1) / threads.max(1);
    let mut handles = Vec::new();
    for t in 0..threads {
        let (puzzles, engine) = (puzzles.clone(), engine.clone());
        handles.push(std::thread::spawn(move || {
            let mut s = sudoku_engine::by_name(&engine).unwrap_or_else(|| die("golden needs a Rust engine"));
            let mut lines = Vec::with_capacity(chunk * 84);
            for i in (t * chunk).min(n)..((t + 1) * chunk).min(n) {
                let p: &[u8; 81] = puzzles[i][..81].try_into().unwrap();
                let mut sol = [b'0'; 81];
                let c = s.solve(p, 2, &mut sol);
                if c == 0 {
                    sol = [b'0'; 81];
                } else if !grid::solves(p, &sol) {
                    // The referee is independent of every engine: a grid that passes it
                    // is a solution, whoever produced it.
                    die(&format!("{engine} produced an invalid solution for puzzle {i}"));
                }
                lines.extend_from_slice(&sol);
                lines.push(b' ');
                lines.push(b'0' + c as u8);
                lines.push(b'\n');
            }
            lines
        }));
    }
    let mut f = std::io::BufWriter::new(std::fs::File::create(&out_path).unwrap());
    let mut counts = [0usize; 3];
    for h in handles {
        let lines = h.join().unwrap();
        for l in lines.chunks(84) {
            counts[(l[82] - b'0') as usize] += 1;
        }
        f.write_all(&lines).unwrap();
    }
    eprintln!("{dataset}: {n} puzzles; solution counts (limit 2): 0:{} 1:{} 2+:{}", counts[0], counts[1], counts[2]);
}

// ---------------------------------------------------------------------------------------
// run: orchestrate workers, append JSON lines
// ---------------------------------------------------------------------------------------

fn run(a: &Args) {
    let solvers = a.req("solvers");
    let datasets = a.req("datasets"); // comma list of name=path (golden at <golden-dir>/<name>.sol)
    let golden_dir = a.str("golden-dir", "bench/golden/full");
    let limits = a.str("limits", "1,2");
    let out_path = a.str("out", "bench/results/raw/native.jsonl");
    let exe = std::env::current_exe().unwrap();
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&out_path).unwrap();
    for ds in datasets.split(',') {
        let (name, path) = ds.split_once('=').unwrap_or_else(|| die("--datasets wants name=path,..."));
        for limit in limits.split(',') {
            for s in solvers.split(',') {
                let mut c = std::process::Command::new(&exe);
                c.args(["worker", "--solver", s, "--dataset", path, "--name", name, "--limit", limit]);
                c.args(["--golden", &format!("{golden_dir}/{name}.sol")]);
                for k in ["n", "sample", "warmup", "warmup-ms", "passes", "min-time-ms", "max-passes", "cpu", "timeout-ms", "permute"] {
                    if let Some(v) = a.get(k) {
                        c.args([format!("--{k}"), v.to_string()]);
                    }
                }
                let o = c.output().unwrap();
                let line = String::from_utf8_lossy(&o.stdout).trim().to_string();
                let line = if line.starts_with('{') && o.status.success() {
                    line
                } else {
                    format!(
                        "{{\"status\":\"crash\",\"solver\":{},\"dataset\":{},\"limit\":{},\"detail\":{}}}",
                        jstr(s),
                        jstr(name),
                        limit,
                        jstr(&format!("{:?}: {}", o.status, String::from_utf8_lossy(&o.stderr).trim()))
                    )
                };
                writeln!(f, "{line}").unwrap();
                // one-line progress summary
                let grab = |k: &str| line.split(&format!("\"{k}\":")).nth(1).map(|r| r.split([',', '}']).next().unwrap().to_string()).unwrap_or_default();
                eprintln!(
                    "{:<26} {:<34} limit={} status={} median_us={} best_us={} guesses={}",
                    s,
                    name,
                    limit,
                    grab("status"),
                    grab("median_us"),
                    grab("best_us"),
                    grab("guesses_per_puzzle")
                );
            }
        }
    }
}

/// Mixed corpus: `--per` stride-sampled puzzles from each input, shuffled with a fixed seed.
fn mix(a: &Args) {
    let per: usize = a.num("per", 2000);
    let seed: u64 = a.num("seed", 20261205);
    let inputs = a.req("inputs");
    let mut all: Vec<Puz> = Vec::new();
    let mut desc = Vec::new();
    for path in inputs.split(',') {
        let p = load_puzzles(path);
        let idx = select(p.len(), per, "stride");
        desc.push(format!("{}:{}", std::path::Path::new(path).file_name().unwrap().to_str().unwrap(), idx.len()));
        all.extend(idx.iter().map(|&i| p[i]));
    }
    grid::Rng::new(seed).shuffle(&mut all);
    let mut f = std::io::BufWriter::new(std::fs::File::create(a.req("out")).unwrap());
    writeln!(f, "# mixed corpus: sbench mix --per {per} --seed {seed}; stride samples: {}", desc.join(" ")).unwrap();
    for p in &all {
        f.write_all(&p[..81]).unwrap();
        f.write_all(b"\n").unwrap();
    }
    eprintln!("wrote {} puzzles", all.len());
}

/// Print one line per puzzle: `solution count branch_nodes candidates_tried`.
/// Used for cross-language parity checks (engine.js vs the faithful port).
fn solve_cmd(a: &Args) {
    let puzzles = load_puzzles(&a.req("dataset"));
    let limit: u32 = a.num("limit", 2);
    let mut s = make_solver(&a.req("solver")).unwrap_or_else(|| die("unknown solver"));
    let stdout = std::io::stdout();
    let mut w = std::io::BufWriter::new(stdout.lock());
    let (mut g, mut c) = (0u64, 0u64);
    // --quiet --reps N: no output, N passes; a plain driver for perf/valgrind.
    if a.get("quiet").is_some() {
        let n_cap: usize = a.num("n", 0);
        let idx = select(puzzles.len(), n_cap, &a.str("sample", "stride"));
        let mut sum = 0u64;
        for _ in 0..a.num("reps", 1usize) {
            for &i in &idx {
                let mut out = [b'0'; 96];
                sum += s.solve(&puzzles[i], limit, &mut out) as u64;
            }
        }
        eprintln!("solutions counted: {sum}; guesses {:?}", s.guesses());
        #[cfg(feature = "count")]
        #[allow(static_mut_refs)]
        unsafe {
            eprintln!("events [band visits, band work, box visits, box work, box iterations, band iterations]: {:?}", sudoku_engine::tdoku::CNT);
        }
        return;
    }
    for p in &puzzles {
        let mut out = [b'0'; 96];
        let n = s.solve(p, limit, &mut out);
        let (g1, c1) = s.guesses();
        let sol = if n >= 1 && s.returns_solution(limit) { String::from_utf8_lossy(&out[..81]).to_string() } else { "-".into() };
        writeln!(w, "{sol} {n} {} {}", g1 - g, c1 - c).unwrap();
        g = g1;
        c = c1;
    }
}

/// Entry point of the `sbench` binary, and of research binaries that add their own
/// engines: `fn main() { sbench::cli_main(&[("my_engine", || Box::new(My::new()))]) }`.
/// Extra engines are then usable by name in every subcommand, through exactly the same
/// timing boundary and validation as the built-in ones.
pub fn cli_main(extra: &[(&'static str, EngineCtor)]) {
    cli_main_with(extra, &[]);
}

/// As `cli_main`, plus solvers that implement `BenchSolver` directly.
pub fn cli_main_with(extra: &[(&'static str, EngineCtor)], extra_bench: &[(&'static str, BenchCtor)]) {
    EXTRA.set(extra.to_vec()).ok();
    EXTRA_BENCH.set(extra_bench.to_vec()).ok();
    let mut it = std::env::args().skip(1);
    let cmd = it.next().unwrap_or_default();
    let a = Args::parse(it);
    match cmd.as_str() {
        "worker" => worker(&a),
        "golden" => golden(&a),
        "run" => run(&a),
        "env" => println!("{}", env_json()),
        "solvers" => println!("{}", all_solver_names().join("\n")),
        "props" => props::generate(&a),
        "mix" => mix(&a),
        "solve" => solve_cmd(&a),
        _ => die("usage: sbench <worker|run|golden|props|mix|env|solvers> [--key value ...]  (see bench/README.md)"),
    }
}
