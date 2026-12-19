//! Tests specific to `apex` (builds with wide SIMD only).
//!
//! * The front end alone never claims more than it proved: `Solved` only on puzzles with
//!   exactly one solution (and with that solution), `Contradiction` only on puzzles with none.
//! * Every hand-over path gives the golden answer: stage 2 (both engines) forced on for every stuck puzzle,
//!   stage 2 off, each branching rule on the injected state, each register width, and the
//!   triad search from clues with each rule. This is the test of the direct state injection
//!   (`tdoku/inject.rs`), which installs the front end's candidates without re-propagating.
//! * The two kernels of the root template step (scalar and AVX2) give the same live
//!   permutations on every digit of every root state they see.
#![cfg(wide_simd)]

use sudoku_engine::apex::front::{self, Boards, Node, Outcome};
use sudoku_engine::apex::{DefaultReg, DEFAULT_NR};
use sudoku_engine::{by_name, grid};

type Corpus = Vec<([u8; 81], [u8; 81], u8)>;

fn load(puzzles: &str, golden: &str) -> Corpus {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../bench/");
    let p = std::fs::read_to_string(format!("{root}{puzzles}")).unwrap();
    let g = std::fs::read_to_string(format!("{root}{golden}")).unwrap();
    let ps: Vec<&str> = p.lines().filter(|l| l.len() >= 81 && !l.starts_with('#')).collect();
    let gs: Vec<&str> = g.lines().filter(|l| l.len() >= 83).collect();
    assert_eq!(ps.len(), gs.len());
    ps.iter().zip(&gs).map(|(p, g)| (p.as_bytes()[..81].try_into().unwrap(), g.as_bytes()[..81].try_into().unwrap(), g.as_bytes()[82] - b'0')).collect()
}

fn transformed(corpus: &Corpus, seed: u64) -> Corpus {
    let mut rng = grid::Rng::new(seed);
    corpus
        .iter()
        .map(|(p, s, c)| {
            let t = grid::Transform::random(&mut rng);
            (t.apply(p), if *c >= 1 { t.apply(s) } else { *s }, *c)
        })
        .collect()
}

fn corpora() -> Vec<(&'static str, Corpus)> {
    let props = load("data/props", "golden/props.sol");
    let mixed = load("data/mixed", "golden/mixed.sol");
    let tp = transformed(&props, 7);
    let tm = transformed(&mixed, 8);
    vec![("props", props), ("mixed", mixed), ("transformed props", tp), ("transformed mixed", tm)]
}

#[test]
fn front_end_outcomes_are_proofs() {
    let (mut solved, mut dead, mut stuck) = (0, 0, 0);
    for (what, corpus) in corpora() {
        for (i, (p, sol, count)) in corpus.iter().enumerate() {
            unsafe {
                let s = front::slices(p);
                let mut node = Node::<DefaultReg, DEFAULT_NR>::root(&s);
                let (outcome, ones, _) = node.run();
                match outcome {
                    Outcome::Solved => {
                        solved += 1;
                        assert_eq!(*count, 1, "{what} puzzle {i}: front end solved a puzzle with {count} solutions");
                        let mut b = Boards([[0; 4]; 12]);
                        node.store(&mut b);
                        let mut out = [0u8; 81];
                        front::format(&b, ones, b'0', &mut out);
                        assert_eq!(&out, sol, "{what} puzzle {i}: front-end solution");
                    }
                    Outcome::Contradiction => {
                        dead += 1;
                        assert_eq!(*count, 0, "{what} puzzle {i}: front end refuted a puzzle with {count} solutions");
                    }
                    Outcome::Stuck => stuck += 1,
                }
            }
        }
    }
    // the corpora must exercise all three outcomes
    assert!(solved > 1000 && dead > 1000 && stuck > 1000, "{solved} {dead} {stuck}");
}

/// The cell-major front end (`apex_cm`): `Solved` only with the unique solution,
/// `Contradiction` only without a solution; `Stuck` hands over a state that keeps every
/// solution (the golden one is in it) and whose decided cells are single candidates.
#[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
#[test]
fn cell_major_front_end_outcomes_are_proofs() {
    use sudoku_engine::apex::cells::{front, front_core, jcz_words, Core, Front};
    let (mut solved, mut dead, mut stuck) = (0, 0, 0);
    for (what, corpus) in corpora() {
        for (i, (p, sol, count)) in corpus.iter().enumerate() {
            let mut out = [0u8; 81];
            let f = if what.contains("transformed") { unsafe { front::<true>(p, &mut out) } } else { unsafe { front::<false>(p, &mut out) } };
            match f.0 {
                Front::Solved => {
                    solved += 1;
                    assert_eq!(*count, 1, "{what} puzzle {i}: cell-major front end solved a puzzle with {count} solutions");
                    assert_eq!(&out, sol, "{what} puzzle {i}: cell-major solution");
                    let mut o2 = [0u8; 81];
                    let (mut cells, mut fixed) = unsafe { ([core::arch::x86_64::_mm256_setzero_si256(); 9], [core::arch::x86_64::_mm256_setzero_si256(); 9]) };
                    let c = unsafe { if what.contains("transformed") { front_core::<true, true, true, true>(p, &mut o2, &mut cells, &mut fixed) } else { front_core::<false, true, true, true>(p, &mut o2, &mut cells, &mut fixed) } };
                    assert_eq!(c.0, Core::Solved);
                    assert_eq!(&o2, sol, "{what} puzzle {i}: round-2 cell-major output");
                }
                Front::Contradiction => {
                    dead += 1;
                    assert_eq!(*count, 0, "{what} puzzle {i}: cell-major front end refuted a puzzle with {count} solutions");
                }
                Front::Stuck(b, words, n) => {
                    stuck += 1;
                    assert_eq!(n, words.iter().map(|w| w.count_ones()).sum::<u32>());
                    // the direct hand-over to stage 2 (band words from the cell masks) and the
                    // round-2 parse/output (`OLD`) agree with the converter to `Boards`
                    for old in [false, true] {
                        let mut o2 = [0u8; 81];
                        let (mut cells, mut fixed) = unsafe { ([core::arch::x86_64::_mm256_setzero_si256(); 9], [core::arch::x86_64::_mm256_setzero_si256(); 9]) };
                        let (cl, fx) = (&mut cells, &mut fixed);
                        let c = unsafe { if what.contains("transformed") { if old { front_core::<true, true, true, true>(p, &mut o2, cl, fx) } else { front_core::<true, true, false, true>(p, &mut o2, cl, fx) } } else if old { front_core::<false, true, true, true>(p, &mut o2, cl, fx) } else { front_core::<false, true, false, true>(p, &mut o2, cl, fx) } };
                        assert_eq!(c.0, Core::Stuck, "{what} puzzle {i}: front_core outcome differs");
                        let (poss, unsolved) = unsafe { jcz_words::<true>(&cells, &fixed) };
                        assert_eq!((poss, unsolved), unsafe { jcz_words::<false>(&cells, &fixed) });
                        for band in 0..3 {
                            assert_eq!(unsolved[band], 0o777_777_777 & !words[band], "{what} puzzle {i}: undecided cells, band {band}");
                            for d in 0..9 {
                                assert_eq!(poss[9 * band + d], b.0[d][band], "{what} puzzle {i}: band word d{d} b{band}");
                            }
                        }
                    }
                    for cell in 0..81 {
                        let (band, bit) = (cell / 27, 1u32 << (cell % 27));
                        let ds: Vec<usize> = (0..9).filter(|&d| b.0[d][band] & bit != 0).collect();
                        assert!(!ds.is_empty(), "{what} puzzle {i}: cell {cell} empty");
                        assert_eq!(words[band] & bit != 0, ds.len() == 1, "{what} puzzle {i}: cell {cell} decided flag");
                        if *count == 1 {
                            let g = (sol[cell] - b'1') as usize;
                            assert!(ds.contains(&g), "{what} puzzle {i}: cell {cell} lost the golden digit");
                        }
                    }
                }
            }
        }
    }
    assert!(solved > 1000 && dead > 1000 && stuck > 1000, "{solved} {dead} {stuck}");
}

#[test]
fn every_hand_over_path_agrees_with_golden() {
    let names = [
        "apex",
        "apex_cheap",
        "apex_vol",
        "apex_vol_nosf",
        "apex_cheap_nob",
        "apex_vol_nob",
        "apex_rw120_nob",
        // stage 2 attempted on every stuck puzzle, with a small and a large budget
        "apex_rw120_o81_m0_b2",
        "apex_rw120_o81_m0_b1000000",
        "apex_cheap_o81_m0_b1000000",
        // the round-based stage 2 (the default before round 2) and the band-word search
        // on every stuck puzzle, with a small and a large budget, and as the extra gate
        "apex_rw120_fr_m6",
        "apex_rw120_fr_o81_m0_b2",
        "apex_rw120_j_o81_m0_b2",
        "apex_rw120_j_o81_m0_b1000000",
        "apex_cheap_j_o81_m0_b1000000",
        "apex_rw120_fr_m6_q81",
        "apex_w100",
        "apex_a100n8",
        // re-propagated injection; root template elimination always / gated / with stage 2 off
        "apex_rw120_rp",
        "apex_rw120_te1",
        "apex_rw120_te150",
        "apex_rw120_te150_tc21",
        // the template step with its scalar kernel forced (the WebAssembly path)
        "apex_rw120_te150_tc21_ts",
        "apex_rw120_te1_ts",
        "apex_vol_nob_rp_te1",
        "apex_cheap_te1",
        // the round-3 volume chooser checked against the round-2 kernel at every node (panics
        // on any difference), with both value orders; and the round-3 kernel alone
        "apex_vol_cvk",
        "apex_vol_nosf_cvk",
        "apex_rw120_cv1",
        // naked rounds first; the cell-major front end with each stage-2 path
        "apex_ns",
        "apex_ns_fr_m6",
        #[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
        "apex_cm",
        #[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
        "apex_cm_fr_m6",
        #[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
        "apex_cm_fr_o81_m0_b1000000",
        #[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
        "apex_cm_nob",
        #[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
        "apex_cmu",
        #[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
        "apex_cm_oh",
        "apex_rw120_oh",
        #[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
        "apex_rw120_c5",
        "apex_cmh",
        "apex_rw120_cc30",
        "apex_rw120_cc24",
        "apex_cmh_fr_m6",
        "apex_cmh_nob",
        "apex_cm_cv1_b32_l55",
        "apex_rw120_l81",
        #[cfg(target_arch = "x86_64")]
        "apex_rw120_x1",
        #[cfg(target_arch = "x86_64")]
        "apex_rw120_y2",
        #[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vl"))]
        "apex_rw120_z4",
        "search_cheap",
        "search_vol",
        "search_rw120",
    ];
    let corpora = corpora();
    for name in names {
        let mut s = by_name(name).unwrap_or_else(|| panic!("no engine {name}"));
        for (what, corpus) in &corpora {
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
    }
}

/// D53: `apex` is `apex_cm_cv1_b32_l55` in AVX2-only x86-64 builds and `apex_rw120`
/// (`Config::BASE`) in every other build: same counts, solutions and search statistics.
#[test]
fn default_is_the_documented_variant() {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2", not(target_feature = "avx512f")))]
    let twin = "apex_cm_cv1_b32_l55";
    #[cfg(all(not(target_arch = "wasm32"), not(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2", not(target_feature = "avx512f")))))]
    let twin = "apex_rw120";
    #[cfg(target_arch = "wasm32")]
    let twin = "apex_cheap";
    let mut a = by_name("apex").unwrap();
    let mut b = by_name(twin).unwrap_or_else(|| panic!("no engine {twin}"));
    for (what, corpus) in &corpora() {
        for limit in [1u32, 2] {
            a.reset_stats();
            b.reset_stats();
            for (i, (p, _, _)) in corpus.iter().enumerate() {
                let (mut oa, mut ob) = ([0u8; 81], [0u8; 81]);
                let (ca, cb) = (a.solve(p, limit, &mut oa), b.solve(p, limit, &mut ob));
                assert_eq!((ca, oa), (cb, ob), "apex vs {twin}: {what} puzzle {i} limit {limit}");
            }
            assert_eq!(a.stats(), b.stats(), "apex vs {twin}: {what} limit {limit}: statistics");
        }
    }
}

/// The scalar and the vector kernel of the template step agree on every digit of every root
/// state of the corpora (`_tk` runs both and panics on a difference; te1 runs the step on
/// every root state that reaches stage 3, with stage 2 off so that more do).
#[test]
fn template_kernels_agree() {
    let before = sudoku_engine::tdoku::template_kernel_checks();
    for name in ["apex_rw120_te1_tk", "apex_rw120_nob_te1_tk"] {
        let mut s = by_name(name).unwrap_or_else(|| panic!("no engine {name}"));
        for (what, corpus) in &corpora() {
            for limit in [1u32, 2] {
                for (i, (p, _, count)) in corpus.iter().enumerate() {
                    let mut out = [0u8; 81];
                    let c = s.solve(p, limit, &mut out);
                    assert_eq!(c, (*count as u32).min(limit), "{name} {what} puzzle {i} limit {limit}: count");
                }
            }
        }
    }
    let checked = sudoku_engine::tdoku::template_kernel_checks() - before;
    assert!(checked >= 300, "only {checked} digit results compared");
    eprintln!("template kernels: {checked} digit results compared");
}
