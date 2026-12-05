// `wide_simd`: the build target has the SIMD tier that the volume chooser and the apex front
// end need (x86-64 with AVX2, or wasm32 with simd128). Everything else gets the portable
// engines only.
fn main() {
    println!("cargo:rustc-check-cfg=cfg(wide_simd)");
    let arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let feats = std::env::var("CARGO_CFG_TARGET_FEATURE").unwrap_or_default();
    let has = |f: &str| feats.split(',').any(|x| x == f);
    if (arch == "x86_64" && has("avx2")) || (arch == "wasm32" && has("simd128")) {
        println!("cargo:rustc-cfg=wide_simd");
    }
}
