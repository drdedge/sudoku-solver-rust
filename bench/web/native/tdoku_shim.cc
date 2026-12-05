// Thin C shim around tdoku's C API (third_party/tdoku, BSD-2-Clause, (c) 2019 Tom Dillon) for the
// WebAssembly benchmark builds. No solver logic lives here.
//
//   tdoku_solve       : one puzzle. `in` must be 81 chars followed by a byte < '.' (the adapters write
//                       a NUL at in[81]); tdoku treats input[81] >= '.' as a 729-char pencilmark puzzle.
//   tdoku_solve_batch : n puzzles packed back to back (n*81 ascii, no separators). Each puzzle is copied
//                       into an 82-byte NUL-terminated stack buffer first, for the reason above; that
//                       81-byte copy is the only work done here besides the tdoku call.
//
// `config` is passed straight through as tdoku's `configuration` argument:
//   config == 0 : upstream default. limit == 1 -> solution written; limit > 1 -> count only.
//   config  > 0 : "return last" solver. Upstream only stores a solution when the number of solutions
//                 found reaches `limit`, so with limit == 2 on a uniquely solvable puzzle nothing is
//                 stored. The *_firstsol builds apply bench/scripts/patches/tdoku-first-solution.patch,
//                 which stores the FIRST solution instead; pristine builds must not use config > 0
//                 with limit > 1.
#include <cstddef>
#include <cstdint>
#include <cstring>
#include "tdoku.h"

extern "C" {

size_t tdoku_solve(const char *in, size_t limit, uint32_t config, char *out) {
    size_t guesses = 0;
    return TdokuSolverDpllTriadSimd(in, limit, config, out, &guesses);
}

size_t tdoku_solve_batch(const char *in, size_t n, size_t limit, uint32_t config, char *out) {
    size_t total = 0, guesses = 0;
    char buf[82];
    buf[81] = 0;
    for (size_t i = 0; i < n; i++) {
        memcpy(buf, in + 81 * i, 81);
        total += TdokuSolverDpllTriadSimd(buf, limit, config, out + 81 * i, &guesses);
    }
    return total;
}

}  // extern "C"
