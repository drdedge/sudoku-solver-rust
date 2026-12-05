// Reference-solution generator for the browser benchmark (bench/web/ref/<dataset>.sol).
// Uses native tdoku (third_party/tdoku, BSD-2-Clause) for the solution (limit 1) and the solution
// count capped at 2 (limit 2), then re-checks every solution independently of tdoku:
// all 27 units contain 1..9 exactly once and every clue of the puzzle is preserved.
//
// usage: ref_solve <dataset file> > <dataset>.sol
// input : one 81-char puzzle per line ('.' or '0' = blank), lines starting with '#' are skipped
// output: one line per puzzle, in input order:  <81-digit solution> <count>
//         count is the number of solutions capped at 2 (0, 1 or 2). If count == 0 the solution field
//         is 81 '.' characters. Lines starting with '#' are comments.
#include <cstdio>
#include <cstring>
#include <fstream>
#include <iostream>
#include <string>
#include "tdoku.h"

static bool ValidSolution(const char *puzzle, const char *sol) {
    int rows[9] = {0}, cols[9] = {0}, boxes[9] = {0};
    for (int i = 0; i < 81; i++) {
        if (sol[i] < '1' || sol[i] > '9') return false;
        if (puzzle[i] >= '1' && puzzle[i] <= '9' && puzzle[i] != sol[i]) return false;
        int bit = 1 << (sol[i] - '1'), r = i / 9, c = i % 9, b = (r / 3) * 3 + c / 3;
        if ((rows[r] & bit) || (cols[c] & bit) || (boxes[b] & bit)) return false;
        rows[r] |= bit; cols[c] |= bit; boxes[b] |= bit;
    }
    return true;
}

int main(int argc, char **argv) {
    if (argc != 2) { fprintf(stderr, "usage: %s <dataset>\n", argv[0]); return 2; }
    std::ifstream in(argv[1]);
    if (!in) { fprintf(stderr, "cannot open %s\n", argv[1]); return 2; }
    std::string line;
    size_t n = 0, bad = 0, nonunique = 0;
    printf("# reference solutions: <81-digit solution> <solution count capped at 2>; line i = puzzle i\n");
    while (std::getline(in, line)) {
        if (line.empty() || line[0] == '#') continue;
        if (line.size() < 81) { fprintf(stderr, "short line %zu\n", n); return 1; }
        char puzzle[82], sol[82];
        memcpy(puzzle, line.data(), 81);
        for (int i = 0; i < 81; i++) if (puzzle[i] < '1' || puzzle[i] > '9') puzzle[i] = '.';
        puzzle[81] = 0;
        memset(sol, '.', 81); sol[81] = 0;
        size_t guesses = 0;
        size_t c1 = TdokuSolverDpllTriadSimd(puzzle, 1, 0, sol, &guesses);
        char unused[82];
        size_t c2 = TdokuSolverDpllTriadSimd(puzzle, 2, 0, unused, &guesses);
        if (c1 == 0) memset(sol, '.', 81);
        if ((c1 == 0) != (c2 == 0)) { fprintf(stderr, "inconsistent counts at puzzle %zu\n", n); return 1; }
        if (c1 && !ValidSolution(puzzle, sol)) { bad++; fprintf(stderr, "INVALID solution at puzzle %zu\n", n); }
        if (c2 != 1) nonunique++;
        printf("%.81s %zu\n", sol, c2);
        n++;
    }
    fprintf(stderr, "%s: %zu puzzles, %zu with count != 1, %zu invalid solutions\n", argv[1], n, nonunique, bad);
    return bad ? 1 : 0;
}
