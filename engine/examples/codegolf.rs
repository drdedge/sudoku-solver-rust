//! File-to-file solver in the format of the Code Golf Stack Exchange challenge
//! "The Fastest Sudoku Solver" (codegolf.stackexchange.com question 190727).
//!
//! Input (stdin): first line the number of puzzles, then one puzzle per line, 81 characters,
//! `0` (or any character that is not `1`-`9`) for an empty cell.
//! Output (stdout): the number of puzzles, then one line `puzzle,solution` per puzzle.
//!
//!   RUSTFLAGS="-C target-cpu=native" cargo build --release -p sudoku-engine --example codegolf
//!   target/release/examples/codegolf [threads] < all_17_clue_sudokus.txt > out.txt
//!   target/release/examples/codegolf [threads] all_17_clue_sudokus.txt [out.txt]
//!
//! `threads` defaults to 1. With a file name the input is read from that file instead of
//! stdin, and with a second one the output is written there instead of stdout (for shells
//! without `<`, or whose `>` re-encodes the output). The whole run is timed by the
//! challenge (start-up, reading, solving, writing), so input is read in one piece and the
//! output is built in one buffer.
use std::io::{Read, Write};
use sudoku_engine::{by_name, BEST};

const LINE: usize = 81 + 1 + 81 + 1;

fn solve_chunk(input: &[u8], stride: usize, out: &mut [u8]) {
    let mut solver = by_name(BEST).unwrap();
    for (p, line) in input.chunks(stride).zip(out.chunks_exact_mut(LINE)) {
        let puzzle: &[u8; 81] = p[..81].try_into().unwrap();
        line[..81].copy_from_slice(puzzle);
        line[81] = b',';
        let (_, rest) = line.split_at_mut(82);
        let solution: &mut [u8; 81] = (&mut rest[..81]).try_into().unwrap();
        if solver.solve(puzzle, 1, solution) == 0 {
            solution.fill(b'0');
        }
        rest[81] = b'\n';
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let threads: usize = match args.first().and_then(|s| s.parse().ok()) {
        Some(t) => {
            args.remove(0);
            usize::max(t, 1)
        }
        None => 1,
    };
    let input = match args.first() {
        Some(path) => std::fs::read(path).unwrap(),
        None => {
            let stdin = std::io::stdin();
            // size the buffer once when stdin is a file (the challenge redirects a file)
            #[cfg(unix)]
            let hint = {
                use std::os::fd::AsFd;
                std::fs::File::from(stdin.as_fd().try_clone_to_owned().unwrap()).metadata().map(|m| m.len() as usize).unwrap_or(0)
            };
            #[cfg(not(unix))]
            let hint = 0;
            let mut input = Vec::with_capacity(hint + 1);
            stdin.lock().read_to_end(&mut input).unwrap();
            input
        }
    };

    // skip the count line (a first line that is itself a puzzle is accepted too)
    let first = input.iter().position(|&c| c == b'\n').map_or(input.len(), |i| i + 1);
    let mut body_in = if first > 81 { &input[..] } else { &input[first..] };
    // lines are "81 characters + line end": find the stride from the first line, then
    // fall back to a copy with normalised lines if the file is not uniform
    let stride = body_in.iter().position(|&c| c == b'\n').map_or(body_in.len().max(1), |i| i + 1);
    let uniform = stride >= 82 && body_in.chunks(stride).all(|l| l.len() >= 81 && (l.len() < stride || l[stride - 1] == b'\n'));
    let normalised: Vec<u8>;
    let stride = if uniform {
        stride
    } else {
        normalised = body_in.split(|&c| c == b'\n').filter(|l| l.len() >= 81).flat_map(|l| l[..81].iter().copied()).collect();
        body_in = &normalised;
        81
    };
    let n = if uniform { body_in.chunks(stride).filter(|l| l.len() >= 81).count() } else { body_in.len() / 81 };
    let body_in = &body_in[..if uniform { body_in.len().min(n * stride) } else { n * 81 }];

    let head = format!("{n}\n").into_bytes();
    let mut out = vec![0u8; head.len() + n * LINE];
    let (h, body) = out.split_at_mut(head.len());
    h.copy_from_slice(&head);
    if threads == 1 || n < 2 * threads {
        solve_chunk(body_in, stride, body);
    } else {
        let per = n.div_ceil(threads);
        std::thread::scope(|s| {
            for (ps, os) in body_in.chunks(per * stride).zip(body.chunks_mut(per * LINE)) {
                s.spawn(move || solve_chunk(ps, stride, os));
            }
        });
    }
    match args.get(1) {
        Some(path) => std::fs::write(path, &out).unwrap(),
        None => std::io::stdout().lock().write_all(&out).unwrap(),
    }
}
