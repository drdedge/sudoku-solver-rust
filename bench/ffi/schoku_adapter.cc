// Benchmark adapter: Schoku (github.com/Mart1nSchulz/Schoku, GPL-3.0) behind the solver
// signature of tdoku's benchmark, one puzzle per call, one thread.
//
// This file is ours and contains no Schoku code. It includes Schoku's single source file
// into this translation unit and calls it, so the *compiled object* is a combined work under
// GPL-3.0: it is built into third_party/build/ (git-ignored) by bench/scripts/build_schoku.sh,
// linked into local benchmark binaries only, and never distributed. Schoku's file is used
// unmodified; nothing in it is patched.
//
// Build (see bench/scripts/build_schoku.sh):
//   g++ -std=gnu++17 -O3 -march=... -mavx2 -mbmi -mbmi2 -mlzcnt -DNDEBUG -DOPT_DGT -w \
//       -DSCHOKU_SRC='"<path>/schoku-src/src/schoku.cpp"' -c schoku_adapter.cc
// and the same with clang++ and -DSCHOKU_ENTRY=OtherSolverSchokuClang.
//
// What is used from Schoku (names as they appear in its source, pinned commit 56a4baba):
//   LIB_ONLY                       its compile switch that leaves out main() and compiles its
//                                  own library part instead (no OpenMP region is compiled)
//   initializeSchoku()             its library initialisation (CPU feature flags, work area)
//   Schoku::solve<VNone>(in, out, work area, line number, counters) -> Status{solved, unique}
//   Schoku::rules                  the puzzle-rules option of its command line (-r)
//   Schoku::mode_dgt               its command-line option -md (needs -DOPT_DGT at compile time)
//   Schoku::thorough_check         its command-line option -c
//   Schoku::guess_score_threshold  a tuning value that only its own library entry changes
//   OtherSolverSchoku              its own entry point with this same signature, renamed here
//                                  to schoku_upstream_entry and reachable as configuration 16
//
// configuration:
//   bits 0-1  puzzle rules   0 = Regular  (command line default, -rr)
//                            1 = FindOne  (-ro)
//                            2 = Multiple (-rm)
//                            3 = chosen from `limit` the way Schoku's own library entry does:
//                                FindOne when limit <= 1, Multiple otherwise
//   bit 2 (4)  -md
//   bit 3 (8)  -c
//   16         Schoku's own library entry, unchanged (it picks the rules from `limit` as in 3
//              and retunes itself from call history; bits 0-3 are ignored)
//
// Per call this adapter adds: one compare of `configuration` with the previous call's, one
// store to Schoku::rules, reading the guess counter before and after, and turning Schoku's
// status into a count clamped to `limit`. Schoku reads the 81 input bytes in place (any byte
// below '1' is an empty cell, so '.' needs no conversion) and writes the 81 solution bytes
// straight into `solution`; nothing is copied here. No allocation, I/O or threads per call.
// Not re-entrant: call from one thread only.

#include <cerrno>
#include <cstddef>
#include <cstdint>

#ifndef SCHOKU_SRC
#error "pass -DSCHOKU_SRC='\"/path/to/schoku-src/src/schoku.cpp\"'"
#endif

// Name of the exported entry point; a second build of this file (another compiler) can live
// in the same binary under another name.
#ifndef SCHOKU_ENTRY
#define SCHOKU_ENTRY OtherSolverSchoku
#endif

#define LIB_ONLY 1
#define OtherSolverSchoku schoku_upstream_entry
#include SCHOKU_SRC
#undef OtherSolverSchoku

namespace {

constexpr uint32_t kRulesMask = 3;
constexpr uint32_t kRulesByLimit = 3;
constexpr uint32_t kModeDgt = 4;
constexpr uint32_t kThoroughCheck = 8;
constexpr uint32_t kUpstreamEntry = 16;

struct AdapterState {
    Schoku::GridState *work = nullptr;        // work area of the fixed configurations
    uint32_t current = ~uint32_t{0};          // configuration the Schoku globals are set for
    bool rules_by_limit = false;
    Schoku::Rules fixed_rules = Schoku::Regular;
    int default_threshold = 0;                // Schoku::guess_score_threshold as compiled
    // Values the upstream entry had tuned, parked while a fixed configuration is active.
    bool upstream_mode_dgt = false;
    int upstream_threshold = 0;
};

AdapterState state;
// Counters of the fixed configurations. The upstream entry keeps using
// Schoku::global_counters, which its self-tuning reads, so the two never mix.
Schoku::Counters counters;

// Runs on the first call and whenever `configuration` differs from the previous call's.
__attribute__((noinline, cold)) void select_configuration(uint32_t configuration) {
    if (state.work == nullptr) {
        state.default_threshold = Schoku::guess_score_threshold;
        initializeSchoku();
        state.work = Schoku::stack;
        // Leave the upstream entry as if it had never been called: it initialises itself
        // (with a work area of its own) on its first call.
        Schoku::initialized = false;
        state.upstream_mode_dgt = Schoku::mode_dgt;
        state.upstream_threshold = state.default_threshold;
    } else if (state.current & kUpstreamEntry) {
        state.upstream_mode_dgt = Schoku::mode_dgt;
        state.upstream_threshold = Schoku::guess_score_threshold;
    }
    if (configuration & kUpstreamEntry) {
        Schoku::mode_dgt = state.upstream_mode_dgt;
        Schoku::guess_score_threshold = state.upstream_threshold;
        Schoku::thorough_check = 0;
    } else {
        Schoku::mode_dgt = (configuration & kModeDgt) != 0;
        Schoku::guess_score_threshold = state.default_threshold;
        Schoku::thorough_check = (configuration & kThoroughCheck) ? 1 : 0;
        state.rules_by_limit = (configuration & kRulesMask) == kRulesByLimit;
        state.fixed_rules = static_cast<Schoku::Rules>(configuration & kRulesMask);
    }
    state.current = configuration;
}

}  // namespace

extern "C" size_t SCHOKU_ENTRY(const char *input, size_t limit, uint32_t configuration,
                               char *solution, size_t *num_guesses) {
    if (__builtin_expect(configuration != state.current, 0)) select_configuration(configuration);

    size_t found;
    if (configuration & kUpstreamEntry) {
        found = schoku_upstream_entry(input, limit, 0, solution, num_guesses);
    } else {
        Schoku::rules = state.rules_by_limit
                            ? (limit <= 1 ? Schoku::FindOne : Schoku::Multiple)
                            : state.fixed_rules;
        const long guesses_before = counters.guesses;
        const Schoku::Status status = Schoku::solve<Schoku::VNone>(
            const_cast<char *>(input), solution, state.work, 0, counters);
        *num_guesses = static_cast<size_t>(counters.guesses - guesses_before);
        found = !status.solved ? 0 : status.unique ? 1 : 2;
    }
    return (limit != 0 && found > limit) ? limit : found;
}
