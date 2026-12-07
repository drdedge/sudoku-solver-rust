# Third-party solver licences

Recorded 2026-12-05. The licence evidence below (LICENSE files, file header comments, crate
metadata, and the upstream page named in `third_party/tdoku/other/README.md`, fetched
2026-12-05 where the tree has no statement) was collected before any solver implementation
was opened. For solvers marked **no** or **unclear**, the only non-header lines looked at
afterwards were the benchmark wrapper functions and the 1-5 lines around each guess-counter
increment (needed for `bench/results/tdoku_harness_notes.md`); nothing else was read.
"none stated" means exactly that: no licence text or grant was found in the tree or upstream.
This table is a factual record, not legal advice.

Legend for **port/reuse allowed?**

- **yes-with-attribution** – permissive licence; code/ideas may be ported if the copyright
  notice and licence text are kept.
- **no** – copyleft (GPL/AGPL) or non-commercial-only licence: benchmark only, never read for porting.
- **unclear** – no licence stated (all rights reserved by default): benchmark as a black box
  only; anything similar in our solver must be clean-room.

All paths are relative to `third_party/tdoku/` unless they start with `/`.
tdoku itself is pinned at commit `af426180dc53aef89b82868e7b3fdfcf42165654` (2023-05-24,
`https://github.com/t-dillon/tdoku`); "vendored @ tdoku" below means the file is part of that
commit and the sha256 is of the file as checked out.

| solver (benchmark id) | author | year | upstream URL | pinned version / commit / sha256 | licence (SPDX) | evidence | port/reuse allowed? |
|---|---|---|---|---|---|---|---|
| **tdoku** (`tdoku`, `_tdev_*`) – `src/`, `include/`, `test/`, wrappers `other/other_solvers.cc`, `other/other_minisat.cc` | Tom Dillon | 2019–2023 | https://github.com/t-dillon/tdoku | git `af426180dc53aef89b82868e7b3fdfcf42165654` | BSD-2-Clause | `LICENSE:1-4` ("BSD 2-Clause License / Copyright (c) 2019, Tom Dillon"); wrapper files carry no header of their own and fall under the repo LICENSE | yes-with-attribution |
| klib `ketopt.h` (option parser used by run_benchmark; `src/klib/ketopt.h`) | Attractive Chaos | 2018 | https://github.com/attractivechaos/klib | vendored @ tdoku; sha256 `aff6b7bf4eeda891377a90ebc55e77654d3f5c88a20d02d6f782831a19985965` | MIT | `src/klib/ketopt.h:1-3` | yes-with-attribution |
| **norvig** (`norvig`) – `other/module_norvig_sudoku/sudoku.en.cc` | algorithm: Peter Norvig; C++ port: Pau Fernández (+1 commit Jonathan Wakely); benchmark changes: Tom Dillon | essay 2006; port 2012–2013; fork 2019–2020 | https://github.com/t-dillon/norvig-sudoku-bench (fork of https://github.com/pauek/norvig-sudoku); essay https://norvig.com/sudoku.html | submodule git `b816c29b05bb18159b973029ef66b8ab954b94fa` | none stated | no LICENSE file and no header in the tree (`README.md` has no licence text); GitHub page of pauek/norvig-sudoku shows no licence; norvig.com/sudoku.html has no licence or copyright statement | unclear |
| **fast_solv_9r2** (`fast_solv_9r2`) – `other/fast_solv_9r2/fast_solv_9r2.c` | Ignacio Zelaya | 2007–2008 | https://github.com/attractivechaos/plb/blob/master/sudoku/incoming/fast_solv_9r2.c (orig. setbb forum post) | vendored @ tdoku (patched by tdoku); sha256 `2cc59e924206b320637eda4b8a16f4184e3dcd1449dd67842bc06aac6b4186dc` | BSD-3-Clause | `other/fast_solv_9r2/fast_solv_9r2.c:3-26` | yes-with-attribution |
| **zerodoku** (`zerodoku`) – `other/zerodoku/zerodoku_v2.c` | Jim Schirle | 2008 | https://github.com/attractivechaos/plb/tree/master/sudoku/incoming | vendored @ tdoku (patched by tdoku); sha256 `f76829b25c693f274d8c2c777307516ff70c346da6cf89f448ee4198368e8cf2` | GPL-3.0-or-later | `other/zerodoku/zerodoku_v2.c:3-7` | no (copyleft) |
| **bb_sudoku** (`bb_sudoku`) – `other/bb_sudoku/` | Brian Turner | 2008–2009 | https://sites.google.com/site/bbsudokufiles | vendored @ tdoku (patched by tdoku); sha256 `bb_sudoku_solver.cpp` `fd0ff2a42f26cf5c332d9eb1f2e7015e6c552e6e60f02b158c5858b71ae04beb`, `bb_sudoku_tables.h` `12d5ee0923d040629075fd3c809b478d57ebfd3701b5bc230345ae94ef75716b`, `random.h` `4654751bddcbf58aeef6a72d80b8142d1e14881a9214555b26f4bc6b20a475e1`, `bb_sudoku.cpp` (not compiled) `0e6fe5e820081e32ceceee6eae85ab92f86a2bd087e093c8aa3eba361a172ba0` | custom, non-commercial only (no SPDX id) | `other/bb_sudoku/bb_sudoku_solver.cpp:6-9`: "This file may be freely used, modified, and copied for personal, educational, or non-commercial purposes provided this notice remains attached." | no (non-commercial-only; not a permissive licence) |
| **JSolve** (`jsolve`) – `other/jsolve/` | Jason T. Linhart | 2009–2010 (v1.2, 2010-01-22) | http://www.enjoysudoku.com/JSolve12.zip | vendored @ tdoku (patched by tdoku, see `JSolve.c.diff`); sha256 `JSolve.c` `4bdbe91f803522a29ab5e022986d1c882690c05c474dd0db8f7d3b787fa4c8a8`, `JSolve.h` `a195a94a9a994a5ecddcd923f342e4654450098bbe366b72a77f0d1d11c8b1fe` | BSD-3-Clause | `other/jsolve/JSolve.c:5-16`, `other/jsolve/JSolve.h:5` | yes-with-attribution (note: `other/README.md` says JSolve "traces its lineage to bb_sudoku", which is non-commercial-only; the JSolve files themselves state only BSD-3-Clause) |
| **fsss** (`fsss`) – `other/fsss/fsss.cc` | Mladen Dobrichev (with parts from bb_sudoku by Brian Turner) | 2010 | https://sites.google.com/site/dobrichev/fsss/ | vendored @ tdoku (patched by tdoku); sha256 `ff610ca88e047922569f0b39b2abb02e2d3258e1f02bd3e8e9e131e354ce2647` | custom, non-commercial only (no SPDX id) | `other/fsss/fsss.cc:8-10`: "For commercial users the actions allowed to this file are limited to erasing. No limitations to other users, but citing somewhere my name is welcome. There are parts of code taken from bb_sudoku by Brian Turner." | no (non-commercial-only; also inherits bb_sudoku's terms) |
| **kudoku** (`kudoku`) – `other/kudoku/kudoku.c` | Attractive Chaos | 2011 | https://raw.githubusercontent.com/attractivechaos/plb/master/sudoku/sudoku_v1.c | vendored @ tdoku (patched by tdoku); sha256 `3b21208ca03f5121bd763cbb94b5fe6cfb70199df7f6c623439a6a00f9473785` | MIT | `other/kudoku/kudoku.c:1-3` | yes-with-attribution |
| **fsss2** (`fsss2`, `fsss2_locked`) – `other/module_fsss2/` | Mladen Dobrichev (one routine credited to forum member "Blue", `fsss2.cpp:394`); benchmark changes: Tom Dillon | 2014–2015; fork 2019 | https://github.com/t-dillon/fsss2_bench (fork of https://github.com/dobrichev/fsss2) | submodule git `12f450a9b1e51f56a5867d7390f9fc1424fddc3a` (v1.0-15-g12f450a) | none stated | no LICENSE file; headers say only "Author: Mladen Dobrichev" (`other/module_fsss2/fsss2.cpp:4`, `fsss2.h:5`, `t_128.h:5`); GitHub page of dobrichev/fsss2 shows no licence | unclear |
| **lhl_sudoku** (`lhl_sudoku`) – `other/module_lhl_sudoku/Sudoku2.cpp` | Lee Hsien Loong (published 2015; repo commit "PM Lee's Sudoku Solver" by darylyeo); benchmark changes: Tom Dillon | <2015; fork 2020 | https://github.com/t-dillon/LHL-Sudoku-Solver-bench (fork of https://github.com/medek/LHL-Sudoku-Solver) | submodule git `a1fd4ba2a1600dbd7a35d830ed3820940eabefb1` | none stated | no LICENSE file, no header in `Sudoku2.cpp`, `README.md` has no licence text; GitHub pages of both repos show no licence | unclear |
| **JCZSolve** (`jczsolve`) – `other/jczsolve/JCZSolve.{c,h}` (not in the tdoku tree; fetched by `other/setup_jczsolve.sh`) | zhouyundong_2012 (original), champagne (128-bit version), JasonLion (JCZSolve) | 2012–2016 (v1.0 posted 2016-01-25) | forum post http://forum.enjoysudoku.com/3-77us-solver-2-8g-cpu-testcase-17sodoku-t30470-210.html#p249309 ; download `http://forum.enjoysudoku.com/download/file.php?id=436` | `jczsolve.zip` (JCZSolve10.zip) sha256 `ee8912a019625930de585666f93720e51325910e0d339f91f324eaeceb0bbdd3`; `JCZSolve.c` from zip `b51b2208c44caef73853edf801c939f788df75e219597dc4e88dce50f6451bd0`, after `JCZSolve.c.diff` (guess counter, 3 added lines) `64d28a6528046713417ed954a77dce5a25dcc2aef747aa41ecaf61b5bbc97ffb`; `JCZSolve.h` `7505ff7ceae6a603ff56f67bde95bb63e79a22e4640801a806c5aa24fa2c1065` | none stated | `other/jczsolve/JCZSolve.h:8,12,15` and `JCZSolve.c:8,12,15`: "The copyright is not specified." (three times, once per contributor); the forum page with the attachment contains no licence/copyright text; `other/README.md`: "Copyright unspecified and sources not directly included" | unclear |
| **SK_BFORCE2** (`sk_bforce2`) – `other/module_sk_bforce2/` | Gérard Penet (GPenet); derived from zhouyundong_2012's solver; benchmark changes: Tom Dillon | 2018–2019 | https://github.com/t-dillon/SK_BFORCE2_bench (fork of https://github.com/GPenet/SK_BFORCE2) | submodule git `29baca0e893792af4569e0204a6c9542e9b867b0` | GPL-3.0 (repo LICENSE; "only" vs "or-later" not stated) – **inconsistent**: the tree also contains `licence.h` with a BSD-3-Clause text, and two headers say the underlying code has unspecified copyright | `other/module_sk_bforce2/LICENSE:1-2` (GPL v3 text, added by GPenet in the initial commit; GitHub labels the upstream repo "GPL-3.0"); `licence.h:2-17` (BSD-3-Clause, "Copyright (c) 2011, OWNER: Gérard Penet", not `#include`d by any source file); `Zhn.h:4-6` and `Zhn_cpp.h:2-4`: "Based on code posted ... by user zhouyundong_2012. The copyright is not specified." | no (copyleft; and partly of unspecified origin) |
| **rust_sudoku** (`rust_sudoku`) – `other/module_rust_sudoku/` (crate `sudoku` 0.7.0) | Emerentius (+ A. Ochagavía, R. Maas); benchmark changes: Tom Dillon | 2015–2019; fork 2019–2020 | https://github.com/t-dillon/rust_sudoku_bench (fork of https://github.com/Emerentius/sudoku); https://crates.io/crates/sudoku | submodule git `4c4599844f2b77234e42c1067f711576f3a815ce` (v0.7.0-32-g4c45998); built `libsudoku.so` (rustc 1.97.0, reproducible via `bench/scripts/build_tdoku.sh`) sha256 native `34b80cecbfef9b200a15e06114f9e49fc473ef0033b369b8b84940fc960c3d14`, x86-64-v3 `ec7dd911c60b49c4bf3a95b79ef81e84418274b9660092e8638266ddb27f872c` | AGPL-3.0 (crate metadata; "only" vs "or-later" not stated) | `other/module_rust_sudoku/Cargo.toml:4` (`license = "AGPL-3.0"`), `license.md:1-3`; GitHub labels the upstream repo "AGPL-3.0"; upstream README: fast solver "is based on jczsolve" | no (copyleft) |
| rust_sudoku's crates.io dependencies linked into `libsudoku.so` (no lockfile upstream; resolved versions saved in `bench/scripts/patches/rust_sudoku.Cargo.lock`, sha256 `b2f9a3b5cbc76e269fa2adc65a78456fd1279e941a5f39c2b0bc19b8d957e82a`) | rand / crunchy / libc authors | – | https://crates.io | rand 0.5.6, rand_core 0.3.2 + 0.4.3, crunchy 0.2.4, libc 0.2.191 | MIT OR Apache-2.0 (rand, rand_core, libc); MIT (crunchy) | `license` field of each crate's `Cargo.toml` in `~/.cargo/registry` | yes-with-attribution (not needed by us) |
| **gss** (`gss`, `gss1`…`gss8`) – `other/module_gss/` (+ wrapper `other/other_gss.c`) | Bart Pieters (bartp5); wrapper: B. Pieters / Tom Dillon | 2019–2020 | https://github.com/bartp5/gss | submodule git `bf82150333ae6a9a30be494d39ec093c5924fe0d`; wrapper vendored @ tdoku sha256 `bac02b33bec660b4aa31a69aafc344689e1f880940decaac49672aba4bbae966` | GPL-3.0-or-later (wrapper file: BSD-2-Clause) | `other/module_gss/LICENSE:1-2`; `other/module_gss/sudoku.c:3-8` ("either version 3 of the License, or (at your option) any later version"); `other/module_gss/README.md:14-16`; wrapper `other/other_gss.c:3-6` | no (copyleft) |
| **MiniSat** (`minisat_minimal`, `minisat_natural`, `minisat_complete`, `minisat_augmented`) – system library; the Sudoku-to-SAT encoding is tdoku's `other/other_minisat.cc` (BSD-2-Clause) | Niklas Eén, Niklas Sörensson | 2003–2010 | http://minisat.se/ ; Ubuntu 24.04 package `minisat` (source `minisat2`) | deb `minisat_2.2.1-8build1_amd64.deb` sha256 `5a5b0ca60d614caf9ab4c788e80358c95ce5f14277742f9f0a4e1305cae964ef`; `/usr/lib/libminisat.a` sha256 `bb6b2867dbd598d73e81a181e72794aab3c6c6f04d6eb2fb064b33213d8e3893`; `/usr/lib/libminisat.so.2.1.0` sha256 `229eaa628c3c28990740358af010e0162d93f21a4c6638ba11966bd3750c0cb9` | MIT | `/usr/share/doc/minisat/copyright` ("Copyright: 2003-2006, Niklas Een, Niklas Sorensson" + MIT permission text) | yes-with-attribution |
| **Sudoku Race** (`sudoku_race`) – `/third_party/competitors/sudoku-race/` (fetched by `bench/scripts/fetch_competitors.sh`; only `src/cancellation.hpp`, `src/challenger/*_bridge.cpp` + headers, `src/challenger/src/*.rs`, `src/challenger/entry.rs`, `tools/emit_cover.cpp` are compiled, by `research/competitors/build.rs`) | Jaykob Detar (own contributions, "including agent-authored additions"); contains modified fastdoku (rocketbombs) and tdoku (Tom Dillon) code | 2026 (licence of upstream parts 2019, 2026) | https://github.com/jaykobdetar/sudoku-race | git `aeb16ba301ba3368a510c498b45b9023405c9e29` (2026-12-05, 6 commits) | BSD-2-Clause (fastdoku/tdoku-derived parts) AND MIT (project's own contributions) | `LICENSE:1-4` ("BSD 2-Clause License / Copyright (c) 2019, Tom Dillon / Copyright (c) 2026, rocketbombs"; sha256 `cc9b6beeebd0f97e52f2f8de87b88438e1a9ced519270810aafda3f2675e9464`, identical to `src/challenger/LICENSE`); `LICENSE-MIT:1-3` ("MIT License / Copyright (c) 2026 Jaykob Detar", sha256 `d051a0961860bf1aa993fed3a796f0c9807a8eaf4543a59799f1eeb16e95bc54`); `NOTICE:1-16` (includes modified code from fastdoku and Tdoku, BSD-2; kernels "credit Tdoku and the JCZSolve algorithm family"; own contributions under LICENSE-MIT "to the extent the project holds rights in them"); `LICENSE-Tdoku`; `src/challenger/NOTICE` (fastdoku's notice: its JCZSolve-style module is "an original implementation ... written from the algorithm's published description", no JCZSolve code used) | yes-with-attribution (keep both the BSD-2 and the MIT notice); benchmarked through a thin adapter, and since round 2 **ported in part**: see "Code ported into `engine/`" below |
| **Schoku** (`schoku`, `schoku_md`, `schoku_regular`, `schoku_lib`, and the same source compiled with clang++ as `schoku_clang`, `schoku_lib_clang` and with g++ without hardening as `schoku_plain`, `schoku_lib_plain`) – `/third_party/codegolf/schoku-src/` (fetched by `bench/scripts/build_schoku.sh` or `codegolf_rivals.sh`; `src/schoku.cpp` is compiled unmodified, included by our adapter `bench/ffi/schoku_adapter.cc`) | Martin F. Schulz (Mart1nSchulz) | 2022–2026 | https://github.com/Mart1nSchulz/Schoku (branch `speed`) | git `56a4baba30df830e097b8c369c4dc5d52dc08850` (v1.0.2); archive hashes in `third_party/build/SCHOKU_BUILD.txt` | GPL-3.0 | file `Copying` (GNU GPL version 3) | **no**: benchmark only. Its source was read by a separate agent only to write the adapter; that agent reported interface facts (names, options, formats) and no description of how it solves (`DECISIONS.md` D50). Nothing of it is in `engine/`. |

Not built (not requested / dependency unavailable): `other/other_z3.cc` (Z3, MIT) and
`other/other_gurobi.cc` (Gurobi, proprietary). They are optional tdoku back-ends and are not
part of `-DALL=on`.

## Summary

| class | solvers |
|---|---|
| permissive (port/reuse allowed with attribution) | tdoku (BSD-2-Clause), klib ketopt (MIT), fast_solv_9r2 (BSD-3-Clause), JSolve (BSD-3-Clause), kudoku (MIT), MiniSat (MIT), Sudoku Race (BSD-2-Clause + MIT) |
| copyleft (benchmark only) | zerodoku (GPL-3.0-or-later), gss (GPL-3.0-or-later), Schoku (GPL-3.0), SK_BFORCE2 (GPL-3.0 per LICENSE file, internally inconsistent), rust_sudoku (AGPL-3.0) |
| non-commercial-only custom terms (benchmark only) | bb_sudoku, fsss |
| no licence stated (black box only, clean-room) | norvig C++ port, fsss2, lhl_sudoku, JCZSolve |

Consequences for this project:

- The three fastest comparison solvers besides tdoku (JCZSolve, SK_BFORCE2, rust_sudoku) and
  fsss2 are all **not** portable: none stated / GPL / AGPL / none stated. rust_sudoku and
  SK_BFORCE2 are also derived from JCZSolve's code of unspecified copyright.
- Of tdoku's own comparison set, the only top-tier solver whose implementation may be read and
  ported is **tdoku** (BSD-2-Clause). The four 2026 rivals fetched by
  `bench/scripts/fetch_competitors.sh` are all BSD-2-Clause (Sudoku Race: BSD-2-Clause + MIT) and
  may be ported with attribution; what was ported is listed next.
- Any binary that links `libcompsolvers_*.a` (see `third_party/build/SYMBOLS.md`) contains
  GPL-3.0 code (zerodoku, gss, SK_BFORCE2; with `libschoku_*.a` also Schoku) and, with `libsudoku.so`, AGPL-3.0 code, together
  with code under non-commercial-only and unstated terms. Such a binary is for local
  benchmarking only and must not be distributed; none of these sources or binaries may be
  committed to our repository (the `.gitignore` entry `/third_party/` currently covers them).

## Code ported into `engine/`

Everything in `engine/` that is a translation or re-implementation of someone else's code,
with the commit it was taken from. Each file carries its notice in the header; the licence
texts are in `engine/`.

| our file | from | upstream commit | licence | licence text |
|---|---|---|---|---|
| `engine/src/tdoku/` (all but `volume.rs`, `template.rs`) | tdoku, `src/solver_dpll_triad_simd.cc` (Tom Dillon) | `af426180dc53aef89b82868e7b3fdfcf42165654` | BSD-2-Clause | `engine/LICENSE-tdoku` |
| `engine/src/tdoku/volume.rs` | tdoku pull request #14, branch `branch-volume` (TonyCongqianWang) | `e1098a55460bde68a1989ff27ea6c85d5572c5df` | BSD-2-Clause | `engine/LICENSE-tdoku` |
| `engine/src/apex/jcz.rs` | hydrosudoku `subband.rs` (Tássio Virgínio; its licence names portions derived from tdoku and informed by fastdoku) | `567ac279ddca06c37ebe1ae450daad43a55e8a4a` | BSD-2-Clause | `engine/LICENSE-hydrosudoku` |
| `engine/src/apex/cells.rs` | Sudoku Race `src/challenger/packed_cells.hpp`, `gridwave_bridge.cpp` (Jaykob Detar). These files have no licence header of their own and sit in a directory that carries fastdoku's BSD-2-Clause licence, so both notices are kept | `aeb16ba301ba3368a510c498b45b9023405c9e29` | MIT + BSD-2-Clause | `engine/LICENSE-sudoku-race` |
| `engine/src/tdoku/template.rs`, modules `avx2` (with `kernel512`) and `simd128` | Sudoku Race `src/challenger/compact.hpp`, `ternary.hpp` (re-implemented after its factorisation) | `aeb16ba301ba3368a510c498b45b9023405c9e29` | MIT + BSD-2-Clause | `engine/LICENSE-sudoku-race` |

Not ported, benchmarked only: fastdoku (`93250e411ae862cded2a21f8ebd397882485458b`,
BSD-2-Clause; rocketbombs). Its code reaches `engine/` only through the two projects above
that build on it, and its copyright line is in both licence files.

Sudoku Race grants MIT on its own contributions "to the extent the project holds rights in
them" (its `NOTICE`); that is one more reason to keep its BSD-2-Clause notice next to the MIT one.

The SIMD WebAssembly module contains `jcz.rs` and, since round 3 (2026-12-06),
`template.rs`'s `simd128` module, which is the `avx2` module's algorithm on 128-bit vectors
and so carries the Sudoku Race notices. It contains no code from `cells.rs` (compiled only
for `target_arch = "x86_64"`). The npm package therefore ships `LICENSE-tdoku`,
`LICENSE-hydrosudoku` and `LICENSE-sudoku-race`.

## Downloads performed by the setup scripts

| script | what | from | sha256 |
|---|---|---|---|
| `git submodule update --init --recursive` | 6 submodules (fsss2, gss, lhl_sudoku, norvig_sudoku, rust_sudoku, sk_bforce2) | github.com (URLs in `.gitmodules`) | git commits listed above |
| `other/setup_jczsolve.sh` | `jczsolve.zip` (JCZSolve10.zip, 12 768 bytes); extracts `JCZSolve.c`, `JCZSolve.h`; applies `JCZSolve.c.diff` | `http://forum.enjoysudoku.com/download/file.php?id=436&sid=…` (plain HTTP, forum attachment) | `ee8912a019625930de585666f93720e51325910e0d339f91f324eaeceb0bbdd3` (identical on two downloads) |
| `other/setup_rust_sudoku.sh` (**not run as written**, see below) | would install rustc 1.38.0 / 1.45.0 / 1.47.0 with `rustup toolchain install`, switch the machine-wide default toolchain with `rustup default`, and build `libsudoku.so` into `clang-9/`, `clang-10/`, `clang-11/` | static.rust-lang.org, crates.io | – |
| our replacement in `bench/scripts/build_tdoku.sh` | `cargo build --release --locked` of the submodule with the installed rustc 1.97.0; downloads crates rand 0.5.6, rand_core 0.3.2/0.4.3, crunchy 0.2.4, libc 0.2.191 (and unused optional/target-specific crates listed in the lockfile) | crates.io | lockfile sha256 above |
| `apt-get install minisat` | Ubuntu package `minisat 1:2.2.1-8build1` (headers, `libminisat.a`, `libminisat.so.2`) | archive.ubuntu.com noble/universe | deb sha256 above |

The datasets in `data/` come from `data.zip` (sha256
`9be0601c721ac4e702e3fe097576f025fcb99b216aabfe9dbea37cac43e6bc4f`, part of the tdoku commit).
Their `#` header lines name the original sources (Kaggle, magictour, enjoysudoku forum, …);
no licence is stated for the puzzle collections.
