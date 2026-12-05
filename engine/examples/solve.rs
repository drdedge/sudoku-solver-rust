//! `cargo run --release -p sudoku-engine --example solve -- <81-char puzzle> [limit]`
use sudoku_engine::{by_name, solve_batch, BEST};

fn main() {
    let mut args = std::env::args().skip(1);
    let text = args.next().unwrap_or_else(|| "..............3.85..1.2.......5.7.....4...1...9.......5......73..2.1........4...9".into());
    let limit: u32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(2);
    let puzzle: &[u8; 81] = text.as_bytes().try_into().expect("81 characters");

    let mut solver = by_name(BEST).unwrap();
    let mut solution = [0u8; 81];
    let count = solver.solve(puzzle, limit, &mut solution);
    let st = solver.stats();
    println!("engine {BEST}: {count} solution(s) up to limit {limit}; branch nodes {}, candidates tried {}", st.branch_nodes, st.candidates_tried);
    if count > 0 {
        println!("{}", std::str::from_utf8(&solution).unwrap());
    }

    // the batch API on the same puzzle
    let (mut out, mut counts) = (vec![0u8; 81], vec![0u8; 1]);
    assert_eq!(solve_batch(solver.as_mut(), puzzle, limit, &mut out, &mut counts), count as u64);
    assert_eq!(&out[..], &solution[..]);
}
