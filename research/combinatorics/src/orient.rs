//! Idea 3: how much does the orientation of a puzzle (a validity-preserving transformation
//! applied before solving) change the work of a solver?
//!
//! `orient --dataset D [--n N] [--k K] [--limit L] [--seed S] [--solver NAME] [--dump FILE]`
//! Variants per puzzle: 0 identity, 1 transpose, 2 digits reversed (d -> 10-d),
//! 3 rows reversed, 4 columns reversed, 5 rotated 180 degrees, then K random elements of
//! the full group (grid::Transform::random). Node counts only (deterministic).
use crate::{arg, arg_num, stride};
use sudoku_engine::grid::{Rng, Transform};

fn fixed(kind: usize) -> Transform {
    let mut map = [0u8; 81];
    let mut digits = [0u8, 1, 2, 3, 4, 5, 6, 7, 8];
    for r in 0..9 {
        for c in 0..9 {
            let (sr, sc) = match kind {
                1 => (c, r),
                3 => (8 - r, c),
                4 => (r, 8 - c),
                5 => (8 - r, 8 - c),
                _ => (r, c),
            };
            map[r * 9 + c] = (sr * 9 + sc) as u8;
        }
    }
    if kind == 2 {
        digits.reverse();
    }
    Transform { map, digits }
}

pub fn main(args: &[String]) {
    let puzzles = sbench::load_puzzles(&arg(args, "dataset").expect("--dataset"));
    let idx = stride(puzzles.len(), arg_num(args, "n", 0usize));
    let k: usize = arg_num(args, "k", 8);
    let limit: u32 = arg_num(args, "limit", 2);
    let name = arg(args, "solver").unwrap_or("tdoku_port".into());
    let mut solver = sudoku_engine::by_name(&name).expect("solver");
    let mut rng = Rng::new(arg_num(args, "seed", 1u64));
    const F: usize = 6;
    let fixed_t: Vec<Transform> = (0..F).map(fixed).collect();
    let mut rows: Vec<Vec<u64>> = Vec::with_capacity(idx.len());
    let mut out = [0u8; 81];
    for &i in &idx {
        let p: &[u8; 81] = puzzles[i][..81].try_into().unwrap();
        let mut v = Vec::with_capacity(F + k);
        for j in 0..F + k {
            let q = if j < F { fixed_t[j].apply(p) } else { Transform::random(&mut rng).apply(p) };
            solver.reset_stats();
            solver.solve(&q, limit, &mut out);
            v.push(solver.stats().branch_nodes);
        }
        rows.push(v);
    }
    if let Some(path) = arg(args, "dump") {
        let s: String = rows.iter().map(|v| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ") + "\n").collect();
        std::fs::write(path, s).unwrap();
    }
    let n = rows.len() as f64;
    let names = ["identity", "transpose", "digits-reversed", "rows-reversed", "cols-reversed", "rot180"];
    println!("solver {name} limit {limit} puzzles {} random orientations per puzzle {k}", rows.len());
    for j in 0..F {
        let tot: u64 = rows.iter().map(|v| v[j]).sum();
        let differ = rows.iter().filter(|v| v[j] != v[0]).count();
        println!("  {:<16} nodes/puzzle {:>9.3}  puzzles whose count differs from identity: {} ({:.1}%)", names[j], tot as f64 / n, differ, 100.0 * differ as f64 / n);
    }
    let rnd = |v: &Vec<u64>| v[F..].to_vec();
    let per_orient: Vec<f64> = (0..k).map(|j| rows.iter().map(|v| v[F + j]).sum::<u64>() as f64 / n).collect();
    let mean_tot: f64 = per_orient.iter().sum::<f64>() / k as f64;
    let (lo, hi) = per_orient.iter().fold((f64::MAX, 0f64), |(a, b), &x| (a.min(x), b.max(x)));
    let min_tot: u64 = rows.iter().map(|v| *rnd(v).iter().min().unwrap()).sum();
    let max_tot: u64 = rows.iter().map(|v| *rnd(v).iter().max().unwrap()).sum();
    println!("  random orientation: nodes/puzzle mean {:.3} (whole-dataset totals range {:.3}..{:.3} across the {k} draws)", mean_tot, lo, hi);
    println!(
        "  per-puzzle best of {k}: {:.3} nodes/puzzle ({:.3}x mean); worst of {k}: {:.3} ({:.3}x mean)",
        min_tot as f64 / n,
        min_tot as f64 / n / mean_tot.max(1e-12),
        max_tot as f64 / n,
        max_tot as f64 / n / mean_tot.max(1e-12)
    );
    // per-puzzle spread: (worst+1)/(best+1) over the random orientations
    let mut ratios: Vec<f64> = rows.iter().map(|v| (*rnd(v).iter().max().unwrap() + 1) as f64 / (*rnd(v).iter().min().unwrap() + 1) as f64).collect();
    ratios.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let q = |f: f64| ratios[((ratios.len() - 1) as f64 * f) as usize];
    let flat = rows.iter().filter(|v| rnd(v).iter().min() == rnd(v).iter().max()).count();
    println!(
        "  per-puzzle (worst+1)/(best+1): median {:.2} p90 {:.2} p99 {:.2} max {:.2}; puzzles with identical count in all {k}: {} ({:.1}%)",
        q(0.5),
        q(0.9),
        q(0.99),
        q(1.0),
        flat,
        100.0 * flat as f64 / n
    );
    // racing m orientations in lock-step costs m * min of the m
    for m in [2usize, 3, 4, 8] {
        if m > k {
            break;
        }
        let tot: u64 = rows.iter().map(|v| m as u64 * *v[F..F + m].iter().min().unwrap()).sum();
        println!("  racing {m} orientations in lock-step: {:.3} nodes/puzzle = {:.3}x a single random orientation", tot as f64 / n, tot as f64 / n / mean_tot.max(1e-12));
    }
}
