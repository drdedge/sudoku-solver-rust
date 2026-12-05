// Behaviour probe for every solver entry point in libcompsolvers_*.a. Evidence for
// third_party/build/SYMBOLS.md and bench/results/tdoku_harness_notes.md. Not a benchmark.
//
// For each solver in run_benchmark's default list (GetAllSolvers) it reports, each case in a
// forked child with a 20 s alarm so that a crash or hang in one solver cannot hide the rest:
//   - return value and guess count for limit = 1, 2, 5 on a unique / multi-solution /
//     unsolvable puzzle, and with '0' instead of '.' for empty cells;
//   - whether a valid solution was written to `solution` (limit = 1 and limit = 2);
//   - how many bytes past solution[80] were written (overrun of the documented 81-byte buffer).
//
// Build (same -D flags as the tdoku build so that the solver list is complete), e.g.:
//   clang++ -O2 -std=gnu++14 -I third_party/tdoku/src $(DEFS) bench/scripts/compsolvers_probe.cc \
//     third_party/build/libcompsolvers_native.a third_party/build/native/libsudoku.so \
//     -Wl,-rpath,third_party/build/native -lminisat -o probe
#include "all_solvers.h"
#include <cstdio>
#include <cstring>
#include <sys/wait.h>
#include <unistd.h>

static const char *kUnique = "4...3.......6..8..........1....5..9..8....6...7.2........1.27..5.3....4.9........";
// kUnique with its last three clues blanked (many solutions)
static const char *kMulti = "4...3.......6..8..........1....5..9..8....6...7.2........1.27..5.................";
// kUnique with r1c2 set to 5 (the solution has 6 there): no direct clash with a clue, no solution
static const char *kNone = "45..3.......6..8..........1....5..9..8....6...7.2........1.27..5.3....4.9........";

static bool Valid(const char *b) {
    unsigned cov[27] = {0};
    for (int i = 0; i < 9; i++)
        for (int j = 0; j < 9; j++) {
            if (b[i * 9 + j] < '1' || b[i * 9 + j] > '9') return false;
            unsigned bit = 1u << (b[i * 9 + j] - '1');
            cov[i] ^= bit, cov[9 + j] ^= bit, cov[18 + 3 * (i / 3) + j / 3] ^= bit;
        }
    for (unsigned c : cov) if (c != 0x1ff) return false;
    return true;
}

// Runs one call in a child; prints "count/guesses[/S][/OVERRUN]" or CRASH/TIMEOUT.
static void Probe(const Solver &s, const char *puzzle, size_t limit, bool zeros) {
    fflush(stdout);
    pid_t pid = fork();
    if (pid == 0) {
        alarm(20);
        char in[96] = {0};
        strcpy(in, puzzle);
        if (zeros) for (char *p = in; *p; p++) if (*p == '.') *p = '0';
        char out[128];
        memset(out, '?', sizeof(out));
        size_t guesses = 0;
        size_t count = s.Solve(in, limit, out, &guesses);
        int overrun = 0; // number of bytes written past the documented 81
        for (int i = 81; i < 128; i++) if (out[i] != '?') overrun = i - 80;
        bool given_ok = true; // solution agrees with the clues
        for (int i = 0; i < 81; i++) given_ok &= puzzle[i] == '.' || puzzle[i] == out[i];
        printf(" %zu/%zu%s", count, guesses,
               out[0] == '?' ? "" : (Valid(out) && given_ok ? "/S" : "/badS"));
        if (overrun) printf("/OVERRUN%d", overrun);
        fflush(stdout);
        _exit(0);
    }
    int status = 0;
    waitpid(pid, &status, 0);
    if (WIFSIGNALED(status)) printf(" %s", WTERMSIG(status) == SIGALRM ? "TIMEOUT" : "CRASH");
    else if (WEXITSTATUS(status) != 0) printf(" EXIT%d", WEXITSTATUS(status));
}

int main() {
    printf("cell format: return_value/num_guesses, then /S if a valid solution was written, "
           "/badS if something else was written, /OVERRUNn if n bytes past solution[80] were written\n");
    printf("%-24s| unique: lim1 lim2 | multi: lim1 lim2 lim5 | none: lim2 | '0' blanks: lim2\n", "solver");
    std::vector<Solver> solvers = GetAllSolvers();
    // not in run_benchmark's list: tdoku with configuration=1 ("return last solution")
    solvers.emplace_back(Solver(TdokuSolverDpllTriadSimd, 1, "tdoku(configuration=1)", "", 15));
    for (const Solver &s : solvers) {
        printf("%-24s|", s.Id().c_str());
        Probe(s, kUnique, 1, false); Probe(s, kUnique, 2, false); printf(" |");
        Probe(s, kMulti, 1, false); Probe(s, kMulti, 2, false); Probe(s, kMulti, 5, false); printf(" |");
        Probe(s, kNone, 2, false); printf(" |");
        Probe(s, kUnique, 2, true);
        printf("\n");
    }
    return 0;
}
