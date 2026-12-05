//! Correctness gate: every engine must agree with the frozen golden answers on
//! * the property corpus (unique, multi-solution, no-solution with visible and hidden
//!   contradictions, complete grids, the empty grid), and
//! * the mixed corpus (11,840 unique puzzles sampled from tdoku's datasets),
//! in both modes (limit 1 and limit 2), and under random validity-preserving transforms.

use sudoku_engine::{by_name, grid, ENGINES};

fn load(puzzles: &str, golden: &str) -> Vec<([u8; 81], [u8; 81], u8)> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../bench/");
    let p = std::fs::read_to_string(format!("{root}{puzzles}")).unwrap();
    let g = std::fs::read_to_string(format!("{root}{golden}")).unwrap();
    let ps: Vec<&str> = p.lines().filter(|l| l.len() >= 81 && !l.starts_with('#')).collect();
    let gs: Vec<&str> = g.lines().filter(|l| l.len() >= 83).collect();
    assert_eq!(ps.len(), gs.len());
    ps.iter().zip(&gs).map(|(p, g)| (p.as_bytes()[..81].try_into().unwrap(), g.as_bytes()[..81].try_into().unwrap(), g.as_bytes()[82] - b'0')).collect()
}

fn check(name: &str, corpus: &[([u8; 81], [u8; 81], u8)], what: &str) {
    let mut s = by_name(name).unwrap();
    for limit in [1u32, 2] {
        for (i, (p, sol, count)) in corpus.iter().enumerate() {
            let mut out = [0u8; 81];
            let c = s.solve(p, limit, &mut out);
            let expect = (*count as u32).min(limit);
            assert_eq!(c, expect, "{name} {what} puzzle {i} limit {limit}: count");
            if expect >= 1 {
                if *count == 1 {
                    assert_eq!(&out, sol, "{name} {what} puzzle {i} limit {limit}: solution");
                } else {
                    assert!(grid::solves(p, &out), "{name} {what} puzzle {i} limit {limit}: not a solution");
                }
            }
        }
    }
}

#[test]
fn property_corpus() {
    let corpus = load("data/props", "golden/props.sol");
    assert!(corpus.len() > 10000);
    for name in ENGINES {
        check(name, &corpus, "props");
    }
}

#[test]
fn mixed_corpus() {
    let corpus = load("data/mixed", "golden/mixed.sol");
    for name in ENGINES {
        check(name, &corpus, "mixed");
    }
}

#[test]
fn transformed_property_corpus() {
    // The answer of a transformed puzzle is the transformed answer.
    let corpus = load("data/props", "golden/props.sol");
    let mut rng = grid::Rng::new(99);
    let moved: Vec<_> = corpus
        .iter()
        .map(|(p, s, c)| {
            let t = grid::Transform::random(&mut rng);
            (t.apply(p), if *c >= 1 { t.apply(s) } else { *s }, *c)
        })
        .collect();
    for name in ENGINES {
        check(name, &moved, "transformed props");
    }
}

#[test]
fn blank_bytes_are_interchangeable() {
    // '.', '0', ' ' and any other non-digit byte all mean "blank".
    let corpus = load("data/mixed", "golden/mixed.sol");
    for name in ENGINES {
        let mut s = by_name(name).unwrap();
        for (p, sol, _) in corpus.iter().take(300) {
            for blank in [b'0', b' ', b'x', 0u8, 0xff] {
                let mut q = *p;
                q.iter_mut().for_each(|c| {
                    if !(b'1'..=b'9').contains(c) {
                        *c = blank
                    }
                });
                let mut out = [0u8; 81];
                assert_eq!(s.solve(&q, 2, &mut out), 1, "{name}");
                assert_eq!(&out, sol, "{name}");
            }
        }
    }
}

#[test]
fn batch_api_matches_single_calls() {
    let corpus = load("data/props", "golden/props.sol");
    let flat: Vec<u8> = corpus.iter().flat_map(|(p, _, _)| p.iter().copied()).collect();
    for name in ENGINES {
        let mut s = by_name(name).unwrap();
        for limit in [1u32, 2] {
            let mut sols = vec![0u8; flat.len()];
            let mut counts = vec![0u8; corpus.len()];
            let total = sudoku_engine::solve_batch(s.as_mut(), &flat, limit, &mut sols, &mut counts);
            let mut expect_total = 0u64;
            for (i, (p, sol, count)) in corpus.iter().enumerate() {
                let expect = (*count as u32).min(limit);
                expect_total += expect as u64;
                assert_eq!(counts[i] as u32, expect, "{name} batch puzzle {i} limit {limit}");
                let out: &[u8; 81] = sols[i * 81..i * 81 + 81].try_into().unwrap();
                if *count == 1 {
                    assert_eq!(out, sol, "{name} batch puzzle {i}");
                } else if expect >= 1 {
                    assert!(grid::solves(p, out), "{name} batch puzzle {i}");
                } else {
                    assert!(out.iter().all(|&b| b == b'0'), "{name} batch puzzle {i}");
                }
            }
            assert_eq!(total, expect_total);
        }
    }
}
