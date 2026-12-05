//! Compiles upstream C++ tdoku (third_party/tdoku @ af42618, BSD-2) twice, with clang++ and
//! with g++, as extra comparison solvers. Same single benchmark-only change as
//! research/competitors/build.rs (first-solution retention when configuration bit 0 is set).
//! LANG_OS_CXXFLAGS adds flags to both; LANG_OS_COMPILERS overrides "clang++,g++".
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let flavour = env::var("SBENCH_FFI_FLAVOUR").unwrap_or_else(|_| "native".into());
    let extra = env::var("LANG_OS_CXXFLAGS").unwrap_or_default();
    println!("cargo:rerun-if-env-changed=SBENCH_FFI_FLAVOUR");
    println!("cargo:rerun-if-env-changed=LANG_OS_CXXFLAGS");
    let march = if flavour == "v3" { "x86-64-v3" } else { "native" };
    let src = root.join("third_party/tdoku/src");
    let f = src.join("solver_dpll_triad_simd.cc");
    println!("cargo:rerun-if-changed={}", f.display());
    let code = fs::read_to_string(&f).unwrap();
    let needle = "if (solution_mode == 1 && num_solutions_ == limit_) solution_ = state;";
    assert_eq!(code.matches(needle).count(), 1);
    let code = code.replace(needle, "if (solution_mode == 1 && num_solutions_ == 1) solution_ = state;");
    let cc = out.join("tdoku_lang.cc");
    fs::write(&cc, code).unwrap();
    let mut sealed_objs = Vec::new();
    for (tag, cxx) in [("Clang", "clang++"), ("Gcc", "g++")] {
        let mut objs = Vec::new();
        for (name, file) in [("solver", cc.clone()), ("util", src.join("util.cc"))] {
            let o = out.join(format!("{name}_{tag}.o"));
            let mut a: Vec<String> = ["-O3", "-std=c++17", "-DNDEBUG", "-fPIC", "-c"].iter().map(|s| s.to_string()).collect();
            a.push(format!("-march={march}"));
            a.extend(extra.split_whitespace().map(|s| s.to_string()));
            a.push(format!("-I{}", src.display()));
            a.push(format!("-I{}", src.join("../include").display()));
            for sym in ["TdokuSolverDpllTriadSimd", "TdokuEnumerate", "TdokuConstrain", "TdokuMinimize"] {
                a.push(format!("-D{sym}={sym}{tag}"));
            }
            a.push(file.display().to_string());
            a.push("-o".into());
            a.push(o.display().to_string());
            let st = Command::new(cxx).args(&a).status().expect(cxx);
            assert!(st.success(), "{cxx} failed: {a:?}");
            objs.push(o);
        }
        let merged = out.join(format!("merged_{tag}.o"));
        let st = Command::new("ld").args(["-r", "--force-group-allocation", "-o"]).arg(&merged).args(&objs).status().unwrap();
        assert!(st.success());
        let sealed = out.join(format!("sealed_{tag}.o"));
        let st = Command::new("objcopy")
            .arg(format!("--keep-global-symbol=TdokuSolverDpllTriadSimd{tag}"))
            .arg(&merged)
            .arg(&sealed)
            .status()
            .unwrap();
        assert!(st.success());
        sealed_objs.push(sealed);
    }
    let lib = out.join("libtdokulang.a");
    let _ = fs::remove_file(&lib);
    let st = Command::new("ar").arg("crs").arg(&lib).args(&sealed_objs).status().unwrap();
    assert!(st.success());
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=tdokulang");
    println!("cargo:rustc-link-lib=dylib=stdc++");
}
