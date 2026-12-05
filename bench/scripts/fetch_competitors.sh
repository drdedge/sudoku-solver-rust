#!/bin/bash
# Clone the 2026 rival solvers at pinned commits into third_party/competitors/ (git-ignored).
# Licences were read before use and are recorded in third_party/LICENSES.md and BENCHMARK.md:
#   hydrosudoku  BSD-2-Clause  https://github.com/tassiovirginio/hydrosudoku
#   fastdoku     BSD-2-Clause  https://github.com/rocketbombs/fastdoku
#   tdoku PR #14 BSD-2-Clause  https://github.com/TonyCongqianWang/tdoku (branch branch-volume)
#   sudoku-race  BSD-2-Clause (fastdoku/tdoku parts) + MIT (own parts)  https://github.com/jaykobdetar/sudoku-race
# This code is untrusted: it is only ever built and run inside the benchmark container.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
DST="$ROOT/third_party/competitors"; mkdir -p "$DST"
get() { # name url commit [branch]
  local d="$DST/$1"
  if [ ! -d "$d/.git" ]; then
    git clone --quiet ${4:+--branch "$4"} "$2" "$d"
  fi
  git -C "$d" checkout --quiet --detach "$3"
  [ "$(git -C "$d" rev-parse HEAD)" = "$3" ] || { echo "$1: wrong commit" >&2; exit 1; }
  echo "$1 $3"
}
get hydrosudoku https://github.com/tassiovirginio/hydrosudoku 567ac279ddca06c37ebe1ae450daad43a55e8a4a
get fastdoku    https://github.com/rocketbombs/fastdoku       93250e411ae862cded2a21f8ebd397882485458b
get tdoku-pr14  https://github.com/TonyCongqianWang/tdoku     e1098a55460bde68a1989ff27ea6c85d5572c5df branch-volume
get sudoku-race https://github.com/jaykobdetar/sudoku-race   aeb16ba301ba3368a510c498b45b9023405c9e29
