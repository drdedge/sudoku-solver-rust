//! Compiles two C++ tdoku variants as extra comparison solvers:
//!   upstream tdoku (third_party/tdoku, af42618) and tdoku + PR #14 (e1098a5).
//! Each is built from a copy of solver_dpll_triad_simd.cc with one benchmark-only change
//! (bench/scripts/patches/tdoku-first-solution.patch): with configuration bit 0 set the
//! solver keeps the FIRST solution for any limit. Configuration 0 behaves as upstream.
//! Entry points are renamed with -D so both variants can live in one binary.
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
    println!("cargo:rustc-link-lib=dylib=stdc++");
    if env::var("CARGO_FEATURE_FFI").is_ok() {
        // rust_sudoku is a shared library; sbench's own rpath does not reach dependents
        let dir = root.join("third_party/build").join(&flavour).canonicalize().unwrap();
        println!("cargo:rustc-link-arg=-Wl,-rpath,{}", dir.display());
    }
    println!("cargo:rustc-env=COMPETITORS_CXX=clang++ -O3 -march={march} -std=c++17 -DNDEBUG");
}
