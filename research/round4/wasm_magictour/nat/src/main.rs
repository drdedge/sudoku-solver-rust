//! Native control for the wasm experiments: the same loop as wb.mjs (batch API, 3 warm passes,
//! order rotated pass by pass, floor and median in µs per puzzle), engines by name.
//!   flock /tmp/sudoku-bench.lock taskset -c 3 natbench <tag> <inv> <set:limit:passes,...> <engine,engine,...>
use std::time::Instant;
use sudoku_engine::{by_name, solve_batch};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (tag, inv, jobs, names) = (&a[1], &a[2], &a[3], &a[4]);
    let d = "/home/user/sudoku-solver-rust/third_party/tdoku/data/";
    let k = "/tmp/claude-0/s/643369357025/scratchpad/r4wm/";
    for job in jobs.split(',') {
        let p: Vec<&str> = job.split(':').collect();
        let (set, limit, passes): (&str, u32, usize) = (p[0], p[1].parse().unwrap(), p.get(2).map_or(15, |s| s.parse().unwrap()));
        let path = match set {
            "mt" => format!("{d}puzzles3_magictour_top1465"),
            "kag" => format!("{d}puzzles0_kaggle"),
            "k17" => format!("{d}puzzles2_17_clue"),
            "h1106" => format!("{d}puzzles6_forum_hardest_1106"),
            "h1905" => format!("{d}puzzles5_forum_hardest_1905_11+"),
            s => format!("{k}{s}.txt"),
        };
        let text = std::fs::read(&path).unwrap();
        let mut puz = Vec::new();
        for l in text.split(|&c| c == b'\n').filter(|l| l.len() >= 81 && l[0] != b'#').take(2000) {
            puz.extend_from_slice(&l[..81]);
        }
        let n = puz.len() / 81;
        let (mut out, mut counts) = (vec![0u8; n * 81], vec![0u8; n]);
        let mut solvers: Vec<_> = names.split(',').map(|s| (s, by_name(s).unwrap_or_else(|| panic!("unknown engine {s}")), Vec::<f64>::new(), 0u64, 0u64)).collect();
        // a pass = reps batches, at least about 20 ms
        let mut reps = 1usize;
        for s in solvers.iter_mut() {
            for _ in 0..3 {
                s.3 = solve_batch(s.1.as_mut(), &puz, limit, &mut out, &mut counts);
            }
        }
        let t = Instant::now();
        solve_batch(solvers[0].1.as_mut(), &puz, limit, &mut out, &mut counts);
        let one = t.elapsed().as_secs_f64() * 1e3;
        reps = reps.max((20.0 / one).ceil() as usize);
        let ns = solvers.len();
        for p in 0..passes {
            for j in 0..ns {
                let s = &mut solvers[(j + p) % ns];
                let t = Instant::now();
                let mut sum = 0;
                for _ in 0..reps {
                    sum = solve_batch(s.1.as_mut(), &puz, limit, &mut out, &mut counts);
                }
                let us = t.elapsed().as_secs_f64() * 1e6 / (n * reps) as f64;
                assert_eq!(sum, s.3, "unstable count");
                s.2.push(us);
            }
        }
        // node counts, untimed
        for s in solvers.iter_mut() {
            let mut sol = [0u8; 81];
            // `stats()` is cumulative since the solver was made
            let before = s.1.stats().branch_nodes;
            for q in puz.chunks_exact(81) {
                s.1.solve(q.try_into().unwrap(), limit, &mut sol);
            }
            s.4 = s.1.stats().branch_nodes - before;
        }
        let stat = |v: &Vec<f64>| {
            let mut w = v.clone();
            w.sort_by(|x, y| x.partial_cmp(y).unwrap());
            (w[0], w[w.len() / 2])
        };
        let (bf, bm) = stat(&solvers[0].2);
        for s in &solvers {
            let (f, m) = stat(&s.2);
            println!("{{\"inv\":\"{inv}\",\"build\":\"{tag}\",\"set\":\"{set}\",\"n\":{n},\"limit\":{limit},\"solver\":\"{tag}:{}\",\"floor\":{f:.4},\"med\":{m:.4},\"rfloor\":{:.4},\"rmed\":{:.4},\"nodes\":{:.4},\"sum\":{},\"passes\":{passes},\"reps\":{reps}}}", s.0, f / bf, m / bm, s.4 as f64 / n as f64, s.3);
        }
    }
}
