//! Branching-heuristics research binary: registers heuristic engines with the shared harness
//! and adds an `exp` subcommand for deterministic node-count experiments.
pub use sudoku_engine::{Solver, Stats};
mod tdoku;
use std::sync::Mutex;
use sudoku_engine::grid;
use tdoku::fast::Fast;
use tdoku::heur::{Heur, Spec};

const DATA: &str = "/home/user/sudoku-solver-rust/third_party/tdoku/data";
fn dataset(short: &str) -> (String, usize) {
    let (file, n) = match short {
        "1106" => ("puzzles6_forum_hardest_1106", 0),
        "1905" => ("puzzles5_forum_hardest_1905_11+", 3000),
        "h1905" => ("puzzles4_forum_hardest_1905", 3000),
        "magic" => ("puzzles3_magictour_top1465", 0),
        "17" => ("puzzles2_17_clue", 5000),
        "serg" => ("puzzles7_serg_benchmark", 0),
        "gen" => ("puzzles8_gen_puzzles", 50000),
        "kaggle" => ("puzzles0_kaggle", 20000),
        "unb" => ("puzzles1_unbiased", 20000),
        "mixed" => return ("/home/user/sudoku-solver-rust/bench/data/mixed".into(), 0),
        "props" => return ("/home/user/sudoku-solver-rust/bench/data/props".into(), 0),
        other => return (other.to_string(), 0),
    };
    (format!("{DATA}/{file}"), n)
}

pub fn load(short: &str, n_override: Option<usize>, permute: u64, offset: usize) -> Vec<[u8; 81]> {
    let (path, n) = dataset(short);
    let n = n_override.unwrap_or(n);
    let all = sbench::load_puzzles(&path);
    let total = all.len();
    let idx: Vec<usize> = if n == 0 || n >= total { (0..total).collect() } else { (0..n).map(|i| ((i as u128 * total as u128 / n as u128) as usize + offset).min(total - 1)).collect() };
    let mut v: Vec<[u8; 81]> = idx.iter().map(|&i| all[i][..81].try_into().unwrap()).collect();
    if permute != 0 {
        let mut rng = grid::Rng::new(permute);
        for p in v.iter_mut() {
            let t = grid::Transform::random(&mut rng);
            *p = t.apply(p);
        }
    }
    v
}

fn arg(args: &[String], key: &str) -> Option<String> {
    args.iter().position(|a| a == key).and_then(|i| args.get(i + 1).cloned())
}

fn exp(args: &[String]) {
    let specs: Vec<(String, Spec)> = arg(args, "--specs")
        .expect("--specs 'label@spec;label@spec'")
        .split(';')
        .filter(|s| !s.trim().is_empty())
        .map(|s| {
            let (l, sp) = s.trim().split_once('@').unwrap_or((s.trim(), s.trim()));
            (l.to_string(), Spec::parse(sp))
        })
        .collect();
    let sets: Vec<String> = arg(args, "--sets").unwrap_or("1106,1905,magic,17,serg,gen".into()).split(',').map(|s| s.to_string()).collect();
    let limit: u32 = arg(args, "--limit").map(|s| s.parse().unwrap()).unwrap_or(2);
    let permute: u64 = arg(args, "--permute").map(|s| s.parse().unwrap()).unwrap_or(0);
    let n_override: Option<usize> = arg(args, "--n").map(|s| s.parse().unwrap());
    let offset: usize = arg(args, "--offset").map(|s| s.parse().unwrap()).unwrap_or(0);
    let threads: usize = arg(args, "--threads").map(|s| s.parse().unwrap()).unwrap_or(3);
    let extra = args.iter().any(|a| a == "--extra");
    let data: Vec<Vec<[u8; 81]>> = sets.iter().map(|s| load(s, n_override, permute, offset)).collect();
    let jobs: Vec<(usize, usize)> = (0..specs.len()).flat_map(|i| (0..sets.len()).map(move |j| (i, j))).collect();
    let next = Mutex::new(0usize);
    let results = Mutex::new(vec![vec![None; sets.len()]; specs.len()]);
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let k = {
                    let mut g = next.lock().unwrap();
                    let k = *g;
                    *g += 1;
                    k
                };
                if k >= jobs.len() {
                    break;
                }
                let (i, j) = jobs[k];
                let mut h = Heur::new("exp", specs[i].1);
                h.track = extra;
                let mut out = [0u8; 81];
                let mut sols = 0u64;
                for p in &data[j] {
                    sols += h.solve(p, limit, &mut out) as u64;
                }
                let st = h.stats();
                results.lock().unwrap()[i][j] = Some((st.branch_nodes, st.candidates_tried, sols, h.extra));
            });
        }
    });
    let results = results.into_inner().unwrap();
    println!("# limit {limit} permute {permute}; nodes/puzzle; sets: {}", sets.iter().zip(&data).map(|(s, d)| format!("{s}(n={})", d.len())).collect::<Vec<_>>().join(" "));
    print!("{:<28}", "spec");
    for s in &sets {
        print!(" {:>9}", s);
    }
    println!();
    for (i, (label, _)) in specs.iter().enumerate() {
        print!("{:<28}", label);
        for j in 0..sets.len() {
            let (nodes, _, sols, _) = results[i][j].unwrap();
            if results[0][j].unwrap().2 != sols {
                print!(" MISMATCH!");
            } else {
                print!(" {:>9.3}", nodes as f64 / data[j].len() as f64);
            }
        }
        println!();
        if extra {
            for j in 0..sets.len() {
                let (nodes, tried, sols, e) = results[i][j].unwrap();
                let np = data[j].len() as f64;
                println!(
                    "    {:<6} sols {} tried/p {:.3} to_first/solved {:.3} (solved {}) n_hist {:?} same_band {:.3} same_bd {:.3} arm1fail {:.3} arm2fail {:.3} depth_avg {:.2} max {} a_calls {} b_calls {}",
                    sets[j],
                    sols,
                    tried as f64 / np,
                    e.nodes_to_first as f64 / e.solved_puzzles.max(1) as f64,
                    e.solved_puzzles,
                    &e.n_hist[2..7],
                    e.same_band_as_td as f64 / nodes.max(1) as f64,
                    e.same_as_td as f64 / nodes.max(1) as f64,
                    e.first_arm_fail as f64 / nodes.max(1) as f64,
                    e.second_arm_fail as f64 / nodes.max(1) as f64,
                    e.depth_sum as f64 / nodes.max(1) as f64,
                    e.max_depth,
                    e.rule_a_calls,
                    e.rule_b_calls
                );
            }
        }
    }
}

fn rootstats(args: &[String]) {
    use tdoku::heur::*;
    let sets: Vec<String> = arg(args, "--sets").unwrap_or("1106,1905,magic,17,serg,gen,kaggle,unb".into()).split(',').map(|s| s.to_string()).collect();
    let dump = arg(args, "--dump");
    for s in &sets {
        let data = load(s, None, 0, 0);
        let mut rows: Vec<[f64; 10]> = Vec::new();
        let mut td = Heur::new("td", Spec::parse("a=td"));
        let mut out = [0u8; 81];
        for p in &data {
            let Some(f) = root_feat(p) else { continue };
            let w: u32 = f.r.iter().sum();
            let n2 = (0..6).flat_map(|b| (0..9).map(move |d| (b, d))).filter(|&(b, d)| f.n[b][d] == 2).count();
            let n1 = (0..6).flat_map(|b| (0..9).map(move |d| (b, d))).filter(|&(b, d)| f.n[b][d] == 1).count();
            let solved = (0..9).map(|bx| (0..11).filter(|&i| i % 4 < 3 && f.boxes[bx][i].count_ones() == 1).count()).sum::<usize>();
            let biv = (0..9).map(|bx| (0..11).filter(|&i| i % 4 < 3 && f.boxes[bx][i].count_ones() == 2).count()).sum::<usize>();
            let cands = (0..9).map(|bx| (0..11).filter(|&i| i % 4 < 3).map(|i| f.boxes[bx][i].count_ones() as usize).sum::<usize>()).sum::<usize>();
            let clues = p.iter().filter(|&&c| (b'1'..=b'9').contains(&c)).count();
            let before = td.stats().branch_nodes;
            td.solve(p, 2, &mut out);
            let nodes = td.stats().branch_nodes - before;
            let key = choose_pr8_key(&f).map_or(0, |x| x.1);
            rows.push([w as f64, n2 as f64, n1 as f64, solved as f64, biv as f64, cands as f64, clues as f64, nodes as f64, key as f64, td.puzzle_fails as f64]);
        }
        let names = ["weight", "n2", "n1", "solved", "bivalue", "cands", "clues", "td_nodes", "pr_key", "td_fails"];
        println!("{s}: {} puzzles survive init of {}", rows.len(), data.len());
        for (k, name) in names.iter().enumerate() {
            let mut v: Vec<f64> = rows.iter().filter(|r| r[7] > 0.0 || k == 7).map(|r| r[k]).collect();
            if v.is_empty() {
                continue;
            }
            v.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let q = |f: f64| v[((v.len() - 1) as f64 * f) as usize];
            println!("   {name:<9} (puzzles needing a guess: {}) p5 {} p25 {} p50 {} p75 {} p95 {}", v.len(), q(0.05), q(0.25), q(0.5), q(0.75), q(0.95));
        }
        if let Some(d) = &dump {
            use std::io::Write;
            let mut fh = std::fs::File::create(format!("{d}/root_{s}.csv")).unwrap();
            for r in &rows {
                writeln!(fh, "{}", r.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")).unwrap();
            }
        }
    }
}

fn env_spec(var: &str, name: &'static str) -> Box<dyn Solver> {
    let s = std::env::var(var).unwrap_or_else(|_| "a=td".into());
    Box::new(Heur::new(name, Spec::parse(&s)))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 && args[1] == "exp" {
        return exp(&args[2..]);
    }
    if args.len() > 1 && args[1] == "probe" {
        let set = arg(&args, "--set").unwrap();
        let n: Option<usize> = arg(&args, "--n").map(|s| s.parse().unwrap());
        let offset: usize = arg(&args, "--offset").map(|s| s.parse().unwrap()).unwrap_or(0);
        let depth: u32 = arg(&args, "--depth").map(|s| s.parse().unwrap()).unwrap_or(2);
        let mut w = std::io::BufWriter::new(std::fs::File::create(arg(&args, "--out").unwrap()).unwrap());
        return tdoku::heur::probe(&load(&set, n, 0, offset), depth, 12345, &mut w);
    }
    if args.len() > 1 && args[1] == "bench-choose" {
        let set = arg(&args, "--set").unwrap_or("1106".into());
        return tdoku::fast::bench_choose(&load(&set, None, 0, 0), 20000);
    }
    if args.len() > 1 && args[1] == "rootstats" {
        return rootstats(&args[2..]);
    }
    sbench::cli_main(&[
        ("h_td", || Box::new(Heur::new("h_td", Spec::parse("a=td")))),
        ("h_pr", || Box::new(Heur::new("h_pr", Spec::parse("a=pr")))),
        ("hx0", || env_spec("HX0", "hx0")),
        ("hx1", || env_spec("HX1", "hx1")),
        ("hx2", || env_spec("HX2", "hx2")),
        ("hx3", || env_spec("HX3", "hx3")),
        ("f_pr", || Box::new(Fast::new("f_pr", 0, 0, 0))),
        ("f_pr_fail1", || Box::new(Fast::new("f_pr_fail1", 0, 1, 1))),
        ("f_pr_fail2", || Box::new(Fast::new("f_pr_fail2", 0, 1, 2))),
        ("f_pr_first8", || Box::new(Fast::new("f_pr_first8", 0, 2, 8))),
        ("f_pr_w90", || Box::new(Fast::new("f_pr_w90", 0, 3, 90))),
        ("f_pr_r1f", || Box::new(Fast::new("f_pr_r1f", 0, 4, 1))),
        ("f_pr_r2f", || Box::new(Fast::new("f_pr_r2f", 0, 4, 2))),
        ("f_pr_w120f", || Box::new(Fast::new("f_pr_w120f", 0, 5, 120))),
        ("f_w_w120f", || Box::new(Fast::new("f_w_w120f", 1, 5, 120))),
        ("f_pr2", || Box::new(Fast::new("f_pr2", 3, 0, 0))),
        ("f_pr2_fail1", || Box::new(Fast::new("f_pr2_fail1", 3, 1, 1))),
        ("f_pr2_w120f", || Box::new(Fast::new("f_pr2_w120f", 3, 5, 120))),
        ("f_pz", || Box::new(Fast::new("f_pz", 4, 0, 0))),
        ("f_pz2", || Box::new(Fast::new("f_pz2", 5, 0, 0))),
        ("f_pz2_fail1", || Box::new(Fast::new("f_pz2_fail1", 5, 1, 1))),
        ("f_pz2_w120f", || Box::new(Fast::new("f_pz2_w120f", 5, 5, 120))),
        ("f_w", || Box::new(Fast::new("f_w", 1, 0, 0))),
        ("f_w_fail1", || Box::new(Fast::new("f_w_fail1", 1, 1, 1))),
        ("f_w2", || Box::new(Fast::new("f_w2", 2, 0, 0))),
        ("f_w2_fail1", || Box::new(Fast::new("f_w2_fail1", 2, 1, 1))),
        ("my_tdoku", || Box::new(tdoku::Tdoku::new())),
    ]);
}
