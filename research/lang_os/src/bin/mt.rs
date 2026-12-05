//! Multi-threaded batch throughput: a SEPARATE claim category from the single-thread tables.
//! Trivial fan-out: T std threads, each pinned to its own core, each with its own solver
//! instance, pulling chunks of 64 puzzles from a shared atomic cursor. Every answer of a
//! first (untimed) pass is checked against the golden file (count at the given limit, and
//! the grid for puzzles with exactly one solution); timed passes then only solve.
//!   mt --solver tdoku_port --dataset <file> --golden <file.sol> --limit 2 --n 0 --reps 7 --threads 1,2,3,4
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier};
use std::time::Instant;

extern "C" {
    fn sched_setaffinity(pid: i32, cpusetsize: usize, mask: *const u64) -> i32;
}
fn pin(core: usize) {
    let mask = [1u64 << core, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    unsafe {
        sched_setaffinity(0, 128, mask.as_ptr());
    }
}

fn arg(name: &str, default: &str) -> String {
    let v: Vec<String> = std::env::args().collect();
    v.iter().position(|a| a == &format!("--{name}")).and_then(|i| v.get(i + 1).cloned()).unwrap_or_else(|| default.to_string())
}

fn main() {
    let solver = arg("solver", "tdoku_port");
    let limit: u32 = arg("limit", "2").parse().unwrap();
    let n_cap: usize = arg("n", "0").parse().unwrap();
    let reps: usize = arg("reps", "7").parse().unwrap();
    let dataset = arg("dataset", "");
    let mut puzzles: Vec<[u8; 81]> = std::fs::read_to_string(&dataset)
        .unwrap()
        .lines()
        .filter(|l| l.len() >= 81 && !l.starts_with('#'))
        .map(|l| l.as_bytes()[..81].try_into().unwrap())
        .collect();
    let golden: Vec<(Vec<u8>, u32)> = std::fs::read_to_string(arg("golden", ""))
        .unwrap()
        .lines()
        .map(|l| {
            let (g, c) = l.split_once(' ').unwrap();
            (g.as_bytes().to_vec(), c.trim().parse().unwrap())
        })
        .collect();
    assert_eq!(puzzles.len(), golden.len(), "golden file does not match the dataset");
    let mut golden = golden;
    if n_cap > 0 && n_cap < puzzles.len() {
        // stride sample, as the harness does
        let step = puzzles.len() as f64 / n_cap as f64;
        let idx: Vec<usize> = (0..n_cap).map(|i| (i as f64 * step) as usize).collect();
        puzzles = idx.iter().map(|&i| puzzles[i]).collect();
        golden = idx.iter().map(|&i| golden[i].clone()).collect();
    }
    // --inner K: the timed batch is the (sampled) dataset repeated K times, for small datasets
    let inner: usize = arg("inner", "1").parse().unwrap();
    let (base_p, base_g) = (puzzles.clone(), golden.clone());
    for _ in 1..inner {
        puzzles.extend_from_slice(&base_p);
        golden.extend_from_slice(&base_g);
    }
    let n = puzzles.len();
    let puzzles = Arc::new(puzzles);
    let golden = Arc::new(golden);
    for t in arg("threads", "1,2,3,4").split(',').map(|s| s.parse::<usize>().unwrap()) {
        let mut best = f64::MAX;
        let mut all = Vec::new();
        for rep in 0..=reps {
            let validate = rep == 0;
            let cursor = Arc::new(AtomicUsize::new(0));
            let barrier = Arc::new(Barrier::new(t + 1));
            let handles: Vec<_> = (0..t)
                .map(|k| {
                    let (puzzles, golden, cursor, barrier, solver) = (puzzles.clone(), golden.clone(), cursor.clone(), barrier.clone(), solver.clone());
                    std::thread::spawn(move || {
                        pin(3 - (k % 4)); // T=1 runs on the timing core 3, then 2, 1, 0
                        let mut s = sudoku_engine::by_name(&solver).expect("unknown engine");
                        let mut bad = 0usize;
                        barrier.wait();
                        let started = Instant::now();
                        loop {
                            let start = cursor.fetch_add(64, Ordering::Relaxed);
                            if start >= puzzles.len() {
                                break;
                            }
                            for i in start..(start + 64).min(puzzles.len()) {
                                let mut out = [b'0'; 81];
                                let c = s.solve(&puzzles[i], limit, &mut out);
                                if validate {
                                    let (g, gc) = &golden[i];
                                    if c != (*gc).min(limit) || (*gc == 1 && out[..] != g[..]) {
                                        bad += 1;
                                    }
                                } else {
                                    std::hint::black_box(c);
                                }
                            }
                        }
                        (bad, started, Instant::now())
                    })
                })
                .collect();
            barrier.wait();
            // wall time of the batch = first worker start to last worker finish, taken by the
            // workers themselves (the main thread may be descheduled right after the barrier)
            let res: Vec<(usize, Instant, Instant)> = handles.into_iter().map(|h| h.join().unwrap()).collect();
            let bad: usize = res.iter().map(|r| r.0).sum();
            let first = res.iter().map(|r| r.1).min().unwrap();
            let last = res.iter().map(|r| r.2).max().unwrap();
            let dt = (last - first).as_secs_f64();
            if validate {
                assert_eq!(bad, 0, "validation failed for {bad} puzzles");
            } else {
                best = best.min(dt);
                all.push(dt);
            }
        }
        all.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let med = all[all.len() / 2];
        println!(
            "{{\"category\":\"multi-thread batch\",\"solver\":\"{solver}\",\"dataset\":\"{}\",\"n\":{n},\"limit\":{limit},\"threads\":{t},\"validated\":true,\"best_pps\":{:.0},\"median_pps\":{:.0},\"best_us_per_puzzle_wall\":{:.4}}}",
            std::path::Path::new(&dataset).file_name().unwrap().to_str().unwrap(),
            n as f64 / best,
            n as f64 / med,
            best * 1e6 / n as f64
        );
    }
}
