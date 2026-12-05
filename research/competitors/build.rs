//! Compiles two C++ tdoku variants as extra comparison solvers:
//!   upstream tdoku (third_party/tdoku, af42618) and tdoku + PR #14 (e1098a5).
//! Each is built from a copy of solver_dpll_triad_simd.cc with one benchmark-only change
//! (bench/scripts/patches/tdoku-first-solution.patch): with configuration bit 0 set the
//! solver keeps the FIRST solution for any limit. Configuration 0 behaves as upstream.
//! Entry points are renamed with -D so both variants can live in one binary.
//! Also builds Sudoku Race's single-threaded kernel (`build_sudoku_race` below).
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let flavour = env::var("SBENCH_FFI_FLAVOUR").unwrap_or_else(|_| "native".into());
    println!("cargo:rerun-if-env-changed=SBENCH_FFI_FLAVOUR");
    let march = if flavour == "v3" { "x86-64-v3" } else { "native" };
    let variants = [("Up", root.join("third_party/tdoku/src")), ("Pr14", root.join("third_party/competitors/tdoku-pr14/src"))];
    let mut objs = Vec::new();
    let cxx = |args: &[String]| {
        let st = Command::new("clang++").args(args).status().expect("clang++");
        assert!(st.success(), "clang++ failed: {args:?}");
    };
    for (tag, src) in &variants {
        let f = src.join("solver_dpll_triad_simd.cc");
        println!("cargo:rerun-if-changed={}", f.display());
        let code = fs::read_to_string(&f).unwrap();
        let needle = "if (solution_mode == 1 && num_solutions_ == limit_) solution_ = state;";
        assert_eq!(code.matches(needle).count(), 1, "patch site not found in {}", f.display());
        let code = code.replace(needle, "if (solution_mode == 1 && num_solutions_ == 1) solution_ = state;");
        let cc = out.join(format!("tdoku_{tag}.cc"));
        fs::write(&cc, code).unwrap();
        let o = out.join(format!("tdoku_{tag}.o"));
        let mut a: Vec<String> = ["-O3", "-std=c++17", "-DNDEBUG", "-fPIC", "-c"].iter().map(|s| s.to_string()).collect();
        a.push(format!("-march={march}"));
        a.push(format!("-I{}", src.display()));
        a.push(format!("-I{}", src.join("../include").display()));
        for sym in ["TdokuSolverDpllTriadSimd", "TdokuEnumerate", "TdokuConstrain", "TdokuMinimize"] {
            a.push(format!("-D{sym}={sym}{tag}"));
        }
        a.push(cc.display().to_string());
        a.push("-o".into());
        a.push(o.display().to_string());
        cxx(&a);
        objs.push(o);
    }
    // util.cc is identical in both trees (PR #14 does not touch it); compile it once.
    let util = variants[0].1.join("util.cc");
    let o = out.join("tdoku_util.o");
    cxx(&["-O3".into(), "-std=c++17".into(), "-DNDEBUG".into(), "-fPIC".into(), "-c".into(), format!("-march={march}"),
          format!("-I{}", variants[0].1.display()), util.display().to_string(), "-o".into(), o.display().to_string()]);
    objs.push(o);
    // Merge into one relocatable object with COMDAT groups dissolved and every symbol but
    // the two entry points made local, so this code cannot collide with (or be deduplicated
    // against) the copy of tdoku inside the comparison-solver archive.
    let merged = out.join("tdokucc_merged.o");
    let st = Command::new("ld").args(["-r", "--force-group-allocation", "-o"]).arg(&merged).args(&objs).status().expect("ld");
    assert!(st.success());
    let sealed = out.join("tdokucc_sealed.o");
    let st = Command::new("objcopy")
        .args(["--keep-global-symbol=TdokuSolverDpllTriadSimdUp", "--keep-global-symbol=TdokuSolverDpllTriadSimdPr14"])
        .arg(&merged)
        .arg(&sealed)
        .status()
        .expect("objcopy");
    assert!(st.success());
    let lib = out.join("libtdokucc.a");
    let _ = fs::remove_file(&lib);
    let st = Command::new("ar").arg("crs").arg(&lib).arg(&sealed).status().expect("ar");
    assert!(st.success());
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=tdokucc");
    build_sudoku_race(&root, &out, march);
    println!("cargo:rustc-link-lib=dylib=stdc++");
    if env::var("CARGO_FEATURE_FFI").is_ok() {
        // rust_sudoku is a shared library; sbench's own rpath does not reach dependents
        let dir = root.join("third_party/build").join(&flavour).canonicalize().unwrap();
        println!("cargo:rustc-link-arg=-Wl,-rpath,{}", dir.display());
    }
    println!("cargo:rustc-env=COMPETITORS_CXX=clang++ -O3 -march={march} -std=c++17 -DNDEBUG");
}

/// Sudoku Race (https://github.com/jaykobdetar/sudoku-race @ aeb16ba, BSD-2-Clause + MIT):
/// only its single-threaded, poll-free "solo Challenger" kernel (`src/challenger/`: the
/// `*_bridge.cpp` files, the Rust crate `src/lib.rs` and `entry.rs`), compiled the way its
/// `tools/build.py` compiles the solo kernel of the released build
/// (`--static-tables --static-cover --fine --integrated`), but with our compilers (clang++,
/// the rustc that runs this build) and our flavour flags. The race driver, threads, bulk
/// mode and PGO/LTO/BOLT experiments are not built. As in build.py, the kernel is
/// partially linked and every symbol except the two entry points is made local, so its
/// private copy of the Rust standard library cannot collide with ours.
/// Exported: `sudoku_race_solve` (= `race_challenger`, first solution, values 0..=9 in and
/// 1..=9 out) and `sudoku_race_count` (= `count_challenger`, 0 / 1 / 2 = two or more).
/// Source tree: $SUDOKU_RACE_DIR, default third_party/competitors/sudoku-race.
fn build_sudoku_race(root: &std::path::Path, out: &std::path::Path, march: &str) {
    println!("cargo:rerun-if-env-changed=SUDOKU_RACE_DIR");
    let dir = env::var("SUDOKU_RACE_DIR").map(PathBuf::from).unwrap_or_else(|_| root.join("third_party/competitors/sudoku-race"));
    let src = dir.join("src");
    let ch = src.join("challenger");
    assert!(ch.join("entry.rs").is_file(), "Sudoku Race not found at {} (bench/scripts/fetch_competitors.sh)", dir.display());
    println!("cargo:rerun-if-changed={}", src.display());
    let run = |cmd: &mut Command| {
        let st = cmd.status().unwrap_or_else(|e| panic!("{cmd:?}: {e}"));
        assert!(st.success(), "failed: {cmd:?}");
    };
    let w = out.join("sudoku_race");
    let _ = fs::remove_dir_all(&w);
    fs::create_dir_all(w.join("cover")).unwrap();
    // 1. The constant cover table of --static-cover: tools/emit_cover.cpp computes it from
    //    pair_chart_cover.hpp / generic_charts.hpp (fixed-seed enumeration, reads no input).
    let emit = w.join("emit_cover");
    run(Command::new("clang++").args(["-std=c++17", "-O3", "-I"]).arg(&ch).arg(dir.join("tools/emit_cover.cpp")).arg("-o").arg(&emit));
    let inc = fs::File::create(w.join("cover/generated_cover.inc")).unwrap();
    run(Command::new(&emit).stdout(inc));
    // 2. C++ bridges, with the flags of build.py's solo kernel (`kcc` + -DRACE_NO_POLLS).
    let mut objs = Vec::new();
    let mut bridges: Vec<PathBuf> = fs::read_dir(&ch)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.file_name().unwrap().to_str().unwrap().ends_with("_bridge.cpp"))
        .collect();
    bridges.sort();
    for f in &bridges {
        let o = w.join(f.file_stem().unwrap()).with_extension("o");
        run(Command::new("clang++")
            .args(["-std=c++20", "-O3", "-DNDEBUG", &format!("-march={march}"), "-fPIC", "-ffunction-sections", "-fdata-sections"])
            .args(["-fconstexpr-steps=30000000", "-Wno-invalid-feature-combination", "-include"])
            .arg(src.join("cancellation.hpp"))
            .args(["-DRACE_STATIC_TABLES", "-DRACE_STATIC_COVER", "-DRACE_DEEP_POLLS", "-DRACE_NO_POLLS", "-I"])
            .arg(w.join("cover"))
            .arg("-I")
            .arg(&ch)
            .arg("-c")
            .arg(f)
            .arg("-o")
            .arg(&o));
        objs.push(o);
    }
    // 3. Rust kernel: crate `fastdoku` (src/lib.rs) + entry.rs as a staticlib, with build.py's
    //    `krs` flags + --cfg race_no_polls (solo kernel) + --cfg race_deep_polls (--fine).
    let rustc = env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let rs = |c: &mut Command| {
        c.args(["--edition=2021", "-Copt-level=3", &format!("-Ctarget-cpu={march}"), "-Ccodegen-units=1", "-Clto=fat", "-Cpanic=abort"])
            .args(["--cfg", "triad_engine", "--cfg", "method_ufcaplearn", "--cfg", "race_no_polls", "--cfg", "race_deep_polls"])
            .args(["-Adead_code", "-Awarnings"]);
    };
    let rlib = w.join("libfastdoku.rlib");
    let mut c = Command::new(&rustc);
    rs(&mut c);
    run(c.args(["--crate-name", "fastdoku", "--crate-type", "rlib"]).arg(ch.join("src/lib.rs")).arg("-o").arg(&rlib));
    let kernel = w.join("libkernel.a");
    let mut c = Command::new(&rustc);
    rs(&mut c);
    run(c
        .args(["--crate-name", "challenger_kernel", "--crate-type", "staticlib", "--extern"])
        .arg(format!("fastdoku={}", rlib.display()))
        .arg(ch.join("entry.rs"))
        .arg("-o")
        .arg(&kernel));
    // 4. Partial link, dissolve COMDAT groups, keep only the two entry points, rename them.
    let raw = w.join("raw.o");
    run(Command::new("ld")
        .args(["-r", "--gc-sections", "-u", "race_challenger", "-u", "count_challenger", "-o"])
        .arg(&raw)
        .arg("--start-group")
        .args(&objs)
        .arg(&kernel)
        .arg("--end-group"));
    let grouped = w.join("grouped.o");
    run(Command::new("ld").args(["-r", "--force-group-allocation"]).arg(&raw).arg("-o").arg(&grouped));
    let kept = w.join("kept.o");
    run(Command::new("objcopy").args(["--keep-global-symbol=race_challenger", "--keep-global-symbol=count_challenger"]).arg(&grouped).arg(&kept));
    let sealed = w.join("sudoku_race_sealed.o");
    run(Command::new("objcopy")
        .args(["--redefine-sym=race_challenger=sudoku_race_solve", "--redefine-sym=count_challenger=sudoku_race_count"])
        .arg(&kept)
        .arg(&sealed));
    let undef = Command::new("nm").arg("-u").arg(&sealed).output().expect("nm");
    assert!(!String::from_utf8_lossy(&undef.stdout).contains("sudoku_race_poll"), "solo kernel references the race poll");
    let lib = out.join("libsudokurace.a");
    let _ = fs::remove_file(&lib);
    run(Command::new("ar").arg("crs").arg(&lib).arg(&sealed));
    println!("cargo:rustc-link-lib=static=sudokurace");
}
