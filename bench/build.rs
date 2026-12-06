// Records the exact build configuration into the binary, and (with feature `ffi`)
// generates bindings for the C/C++ comparison solvers listed in bench/ffi/solvers.txt.
use std::{env, fs, path::PathBuf};

fn main() {
    let get = |k: &str| env::var(k).unwrap_or_default();
    println!("cargo:rustc-env=SBENCH_RUSTFLAGS={}", get("CARGO_ENCODED_RUSTFLAGS").replace('\u{1f}', " "));
    println!("cargo:rustc-env=SBENCH_PROFILE={}", get("PROFILE"));
    println!("cargo:rustc-env=SBENCH_OPT_LEVEL={}", get("OPT_LEVEL"));
    println!("cargo:rustc-env=SBENCH_TARGET={}", get("TARGET"));
    println!("cargo:rustc-env=SBENCH_TARGET_FEATURES={}", get("CARGO_CFG_TARGET_FEATURE"));
    println!("cargo:rustc-env=SBENCH_BUILD_TAG={}", get("SBENCH_BUILD_TAG"));
    println!("cargo:rerun-if-env-changed=SBENCH_BUILD_TAG");
    println!("cargo:rerun-if-env-changed=SBENCH_FFI_FLAVOUR");
    println!("cargo:rerun-if-changed=ffi/solvers.txt");

    let out = PathBuf::from(get("OUT_DIR")).join("ffi_gen.rs");
    let mut code = String::new();
    let mut flavour = String::new();
    if env::var("CARGO_FEATURE_FFI").is_ok() {
        let manifest = PathBuf::from(get("CARGO_MANIFEST_DIR"));
        flavour = env::var("SBENCH_FFI_FLAVOUR").unwrap_or_else(|_| "native".into());
        // Link line from third_party/build/SYMBOLS.md. The sealed archive exports only the
        // solver entry points; rust_sudoku is a separate dylib selected by rpath.
        let libdir = fs::canonicalize(manifest.join("../third_party/build")).expect("third_party/build (run bench/scripts/build_tdoku.sh)");
        let b = libdir.display();
        println!("cargo:rustc-link-search=native={b}");
        println!("cargo:rustc-link-search=native={b}/{flavour}");
        println!("cargo:rustc-link-lib=static=compsolvers_{flavour}_sealed");
        println!("cargo:rustc-link-lib=dylib=sudoku");
        println!("cargo:rustc-link-lib=dylib=minisat");
        println!("cargo:rustc-link-lib=dylib=stdc++");
        println!("cargo:rustc-link-arg=-Wl,-rpath,{b}/{flavour}");
        println!("cargo:rerun-if-changed={b}/libcompsolvers_{flavour}_sealed.a");
        let mut list = fs::read_to_string(manifest.join("ffi/solvers.txt")).expect("bench/ffi/solvers.txt");
        // Schoku is a separate archive (bench/scripts/build_schoku.sh); its rows are added
        // only when that archive has been built.
        let schoku = libdir.join(format!("libschoku_{flavour}_sealed.a"));
        println!("cargo:rerun-if-changed={}", schoku.display());
        println!("cargo:rerun-if-changed=ffi/solvers_schoku.txt");
        if schoku.exists() {
            println!("cargo:rustc-link-lib=static=schoku_{flavour}_sealed");
            list += &fs::read_to_string(manifest.join("ffi/solvers_schoku.txt")).expect("bench/ffi/solvers_schoku.txt");
        }
        let mut decls = String::new();
        let mut table = String::new();
        let mut seen = std::collections::BTreeSet::new();
        for l in list.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            // name | symbol | configuration | solution modes (bit0: limit 1, bit1: limit>=2) | guess definition | licence
            let f: Vec<&str> = l.split('|').map(str::trim).collect();
            assert!(f.len() == 6, "bad line in ffi/solvers.txt: {l}");
            if seen.insert(f[1].to_string()) {
                decls += &format!("    pub fn {}(input: *const u8, limit: usize, configuration: u32, solution: *mut u8, num_guesses: *mut usize) -> usize;\n", f[1]);
            }
            table += &format!(
                "    FfiSolver {{ name: {:?}, f: {}, configuration: {}, solution_modes: {}, guess_def: {:?}, licence: {:?} }},\n",
                f[0], f[1], f[2], f[3], f[4], f[5]
            );
        }
        code = format!("extern \"C\" {{\n{decls}}}\npub static FFI_SOLVERS: &[FfiSolver] = &[\n{table}];\n");
    } else {
        code += "pub static FFI_SOLVERS: &[FfiSolver] = &[];\n";
    }
    println!("cargo:rustc-env=SBENCH_FFI_FLAVOUR={}", flavour);
    fs::write(out, code).unwrap();
}
