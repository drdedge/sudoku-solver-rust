// Link/smoke test for third_party/build/libcompsolvers_{native,v3}.a (see SYMBOLS.md there).
// Built and run by bench/scripts/build_tdoku.sh. Not a benchmark.
#include "all_solvers.h" // third_party/tdoku/src: SolverFn + extern "C" declarations
#include <cstdio>
#include <cstring>

int main() {
    // Zero-padded 96-byte buffer, like run_benchmark's: tdoku/fsss2/minisat read input[81]
    // (must be < '.'), and rust_sudoku needs a NUL-terminated string.
    char puzzle[96] = {0};
    strcpy(puzzle, "4...3.......6..8..........1....5..9..8....6...7.2........1.27..5.3....4.9........");
    struct { const char *name; SolverFn *fn; uint32_t configuration; } solvers[] = {
        {"tdoku", TdokuSolverDpllTriadSimd, 0},
        {"jczsolve", OtherSolverJCZSolve, 0},
        {"jsolve", OtherSolverJSolve, 0},
        {"kudoku", OtherSolverKudoku, 0},
        {"sk_bforce2", OtherSolverSKBFORCE2, 0},   // never writes a solution
        {"rust_sudoku", OtherSolverRustSudoku, 0}, // never writes a solution
#ifndef NO_MINISAT
        {"minisat_augmented", OtherSolverMiniSat, 3},
#endif
    };
    int failures = 0;
    for (auto &s : solvers) {
        char solution[96];
        memset(solution, '?', 81);
        solution[81] = 0;
        size_t guesses1 = 0, guesses2 = 0;
        // limit=2: uniqueness check (tdoku and minisat do not write a solution in this mode)
        size_t count2 = s.fn(puzzle, 2, s.configuration, solution, &guesses2);
        // limit=1: first solution
        size_t count1 = s.fn(puzzle, 1, s.configuration, solution, &guesses1);
        printf("%-18s limit2: count=%zu guesses=%-3zu limit1: count=%zu guesses=%-3zu solution=%s\n",
               s.name, count2, guesses2, count1, guesses1,
               solution[0] == '?' ? "(not written)" : solution);
        failures += count2 != 1 || count1 != 1;
    }
    return failures;
}
