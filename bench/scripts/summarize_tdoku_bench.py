#!/usr/bin/env python3
"""Turn bench/results/raw/tdoku_bench_*.txt (written by run_tdoku_bench.sh) into
bench/results/tdoku_bench_summary.md.

    python3 bench/scripts/summarize_tdoku_bench.py

Only reformats what is in the raw files; microseconds are recomputed as 1e6 / puzzles_per_sec
because run_benchmark prints usec/puzzle with a single decimal.
"""
import os
import re
import sys
from collections import OrderedDict

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
RAW = os.path.join(ROOT, "bench", "results", "raw")
OUT = os.path.join(ROOT, "bench", "results", "tdoku_bench_summary.md")

# (key, file, build label, mode)
FILES = [
    ("clang_native", "tdoku_bench_clang_native.txt", "clang 18.1.3 `-O3 -march=native`", "uniqueness"),
    ("gcc_native", "tdoku_bench_gcc_native.txt", "gcc 13.3.0 `-O3 -march=native`", "uniqueness"),
    ("clang_v3", "tdoku_bench_clang_x86-64-v3.txt", "clang 18.1.3 `-O3 -march=x86-64-v3`", "uniqueness"),
    ("clang_native_first", "tdoku_bench_clang_native_first.txt", "clang 18.1.3 `-O3 -march=native`", "first"),
    ("gcc_native_first", "tdoku_bench_gcc_native_first.txt", "gcc 13.3.0 `-O3 -march=native`", "first"),
    ("clang_v3_first", "tdoku_bench_clang_x86-64-v3_first.txt", "clang 18.1.3 `-O3 -march=x86-64-v3`", "first"),
]
SHORT = {"clang_native": "clang native", "gcc_native": "gcc native", "clang_v3": "clang x86-64-v3",
         "clang_native_first": "clang native", "gcc_native_first": "gcc native",
         "clang_v3_first": "clang x86-64-v3"}
TOP = ["tdoku", "jczsolve", "sk_bforce2", "fsss2", "fsss2_locked", "rust_sudoku"]

ROW = re.compile(r"^\|(\S+)\s+(\S*)\s*\|\s*([\d.,']+)\s*\|\s*([\d.,']+)\s*\|\s*(N/A|[\d.]+%)\s*\|\s*(N/A|[\d.,']+)\s*\|\s*$")
HDR = re.compile(r"^\|(data/\S+)\s*\|\s*puzzles/sec\|")


def num(s):
    return float(s.replace(",", "").replace("'", ""))


def parse(path):
    """-> dict(meta=..., sections=[dict(title, cmd, data=OrderedDict(dataset -> OrderedDict(solver -> row)))])"""
    meta, sections, cur, dataset = {}, [], None, None
    notes = []
    with open(path, errors="replace") as f:
        for line in f:
            line = line.rstrip("\n")
            for key in ("date_utc:", "tdoku commit:", "binary:", "build info:", "kernel:"):
                if line.startswith(key) and key not in meta:
                    meta[key] = line[len(key):].strip()
            if line.startswith("Model name:"):
                meta["cpu"] = line.split(":", 1)[1].strip()
            if line.startswith("# SECTION:"):
                cur = {"title": line[len("# SECTION:"):].strip(), "cmd": "", "data": OrderedDict()}
                sections.append(cur)
                continue
            if line.startswith("# CMD:") and cur is not None:
                cur["cmd"] = line[len("# CMD:"):].strip()
                continue
            if line.startswith("# NOTE") or line.startswith("# FAILED") or line.startswith("Error during"):
                notes.append(line)
                continue
            m = HDR.match(line)
            if m and cur is not None:
                dataset = os.path.basename(m.group(1))
                cur["data"].setdefault(dataset, OrderedDict())
                continue
            m = ROW.match(line)
            if m and cur is not None and dataset is not None:
                name, desc, pps, us, pct, guesses = m.groups()
                cur["data"][dataset][name] = {
                    "desc": desc, "pps": num(pps), "us": 1e6 / num(pps),
                    "pct": None if pct == "N/A" else float(pct.rstrip("%")),
                    "guesses": None if guesses == "N/A" else num(guesses),
                }
    return {"meta": meta, "sections": sections, "notes": notes}


def args_of(cmd):
    m = re.search(r"run_benchmark (.*?) -s ", cmd)
    return m.group(1) if m else cmd


def fmt_us(v):
    if v is None:
        return "–"
    if v >= 1000:
        return f"{v:,.0f}"
    if v >= 100:
        return f"{v:.1f}"
    if v >= 10:
        return f"{v:.2f}"
    return f"{v:.3f}"


def fmt_pps(v):
    return "–" if v is None else f"{v:,.0f}"


def fmt_g(v):
    return "n/a" if v is None else f"{v:,.2f}"


def fmt_pct(v):
    return "n/a" if v is None else f"{v:.1f}%"


def merged(parsed):
    """dataset -> solver -> row (row gets 'args'), across all sections of one file."""
    out = OrderedDict()
    for sec in parsed["sections"]:
        a = args_of(sec["cmd"])
        for ds, rows in sec["data"].items():
            for solver, row in rows.items():
                r = dict(row)
                r["args"] = a
                out.setdefault(ds, OrderedDict())[solver] = r
    return out


def tw(data, solvers):
    a = {" ".join(x for x in data[d][s]["args"].split() if x[:2] in ("-t", "-w"))
         for d in data for s in solvers if s in data[d]}
    return "`" + "`, `".join(sorted(a)) + "`"


def overview(w, title, data, solvers):
    title = f"{title}, {tw(data, solvers)}"
    datasets = [d for d in data if all(s in data[d] for s in solvers)]
    losses = []
    w(f"**{title}** — µs/puzzle (lower is better); **bold** = fastest in the row.\n")
    w("| dataset | " + " | ".join(solvers) + " | fastest | tdoku ÷ fastest |")
    w("|---|" + "---:|" * len(solvers) + "---|---:|")
    for ds in datasets:
        vals = {s: data[ds][s]["us"] for s in solvers if s in data[ds]}
        if not vals:
            continue
        best = min(vals, key=vals.get)
        cells = []
        for s in solvers:
            if s not in vals:
                cells.append("–")
            elif s == best:
                cells.append(f"**{fmt_us(vals[s])}**")
            else:
                cells.append(fmt_us(vals[s]))
        ratio = f"{vals['tdoku'] / vals[best]:.2f}" if "tdoku" in vals else "–"
        w(f"| {ds} | " + " | ".join(cells) + f" | {best} | {ratio} |")
        if best != "tdoku" and "tdoku" in vals:
            order = sorted(vals, key=vals.get)
            losses.append(f"{ds}: " + ", ".join(
                f"{s} {fmt_us(vals[s])}" for s in order[:order.index("tdoku") + 1]))
    w("")
    if losses:
        w("tdoku is **not** the fastest on: " + "; ".join(losses) + " (µs/puzzle).\n")
    else:
        w("tdoku is the fastest on every dataset in this table.\n")


def main():
    parsed = OrderedDict()
    for key, fn, label, mode in FILES:
        p = os.path.join(RAW, fn)
        if os.path.exists(p):
            parsed[key] = dict(parse(p), file=fn, label=label, mode=mode)
    if "clang_native" not in parsed:
        sys.exit("no raw results found")
    data = {k: merged(v) for k, v in parsed.items()}
    lines = []
    w = lines.append
    m0 = parsed["clang_native"]["meta"]

    w("# tdoku `run_benchmark` results on this machine\n")
    w("Generated by `bench/scripts/summarize_tdoku_bench.py` from the raw logs in `bench/results/raw/`")
    w("(produced by `bench/scripts/run_tdoku_bench.sh`; builds from `bench/scripts/build_tdoku.sh`).")
    w("Read `bench/results/tdoku_harness_notes.md` first: it defines the timed region, the two modes")
    w("and what \"guesses\" means for each solver.\n")
    w("## Conditions\n")
    w(f"- tdoku commit `{m0.get('tdoku commit:', '?')}` plus the one-line build fix")
    w("  `bench/scripts/patches/0001-tdoku-solver_dpll_triad_scc-include-cstdint.patch`; solver sources and")
    w("  licences as pinned in `third_party/LICENSES.md`.")
    w(f"- CPU: {m0.get('cpu', '?')} (4 vCPUs, KVM guest; AVX2 + AVX-512 VL/BW/BITALG/VPOPCNTDQ/VBMI); kernel {m0.get('kernel:', '?')}.")
    w("- **Every run was pinned to core 3** and serialised with the shared lock:")
    w("  `flock /tmp/sudoku-bench.lock taskset -c 3 build_<x>/run_benchmark <args> -s <solvers> data/<file>`")
    w("  (one process and one lock acquisition per dataset per section; all recorded rows). Builds ran on cores 0-2. The machine")
    w("  is a shared VM and other jobs were building on cores 0-2 during the runs. There are no repeated runs and no")
    w("  error bars. Measured run-to-run noise: sk_bforce2 does identical work with and without `-f` (its wrapper")
    w("  ignores `limit`), and its two tuned-clang runs differ by -3 % to +18 % per dataset (section 2, last table).")
    w("  Treat any single difference below about 20 % as unresolved.")
    w("- Flags: plain `-O3` + `-march=...` as listed, C++ `-std=gnu++14`, no LTO, no PGO (upstream's published")
    w("  tables include `-Ofast`/PGO builds). rust_sudoku is built by rustc 1.97.0 (`--release`,")
    w("  `-C target-cpu=native` or `x86-64-v3`) and is the same `libsudoku.so` for the gcc and clang builds.")
    w("  MiniSat is Ubuntu's prebuilt `libminisat.so.2` (not built with our flags).")
    w("- Test set per dataset: `-n250000 -e1` (250 000 puzzles sampled/replicated from the file with seed 1, each")
    w("  randomly permuted; identical for every solver and every build), `-v0` (no validation).")
    w("- **Modes are never mixed in one table.** *Uniqueness* = run_benchmark default, every timed call uses")
    w("  `limit=2` (find the solution and prove there is no second one). *First solution* = `-f`, `limit=1`.")
    w("- µs/puzzle = 10⁶ ÷ (puzzles/sec column) = mean wall time per `Solve()` call including parsing the")
    w("  81-char string. guesses/puzzle and %no-guess are each solver's own counter (not comparable across")
    w("  solver families). n/a = the solver reports no guess count.\n")

    w("| raw file | build (from the binary's `build info`) | mode | date (UTC) | sections: run_benchmark args |")
    w("|---|---|---|---|---|")
    for key, v in parsed.items():
        secs = "; ".join(OrderedDict.fromkeys(
            f"{s['title'].split(',')[0]}: `{args_of(s['cmd'])}`" for s in v["sections"]))
        mode = "uniqueness (limit=2)" if v["mode"] == "uniqueness" else "first solution (`-f`, limit=1)"
        w(f"| `raw/{v['file']}` | {v['meta'].get('build info:', '?')} | {mode} | {v['meta'].get('date_utc:', '?')} | {secs} |")
    w("")
    w("Coverage and deviations from tdoku's standard `-t15 -w5` (the measurement core is shared; the lead capped")
    w("the remaining runs at `-t5 -w2`, top set only):\n")
    w("- tuned clang, uniqueness, top set (tdoku, jczsolve, sk_bforce2, fsss2, fsss2_locked, rust_sudoku): standard")
    w("  `-t15 -w5`, all 9 datasets;")
    w("- tuned clang, uniqueness, the 18 other solvers (jsolve, fsss, bb_sudoku, kudoku, zerodoku, fast_solv_9r2,")
    w("  norvig, lhl_sudoku, 6 `_tdev_*`, 4 `minisat_*`): `-t3 -w1`, **puzzles0, 1, 2 only**; not run on puzzles3-8;")
    w("- gss (9 configurations): built and passes run_tests, **not benchmarked** in tdoku's own harness (timed in ours: `gss_schoku_facts.md`);")
    w("- tuned clang first-solution mode, portable clang, tuned gcc: top set only, `-t5 -w2`, all 9 datasets;")
    w("- gcc and portable builds were not run in first-solution mode.\n")
    w("Solvers slower than n/(2t) puzzles/s are measured by run_benchmark's slow path (2·t seconds over a random")
    w("subset of the test set); at `-t3` that is only 6 s, so the slowest rows rest on few puzzles")
    w("(e.g. `_tdev_basic` on 17_clue: about 16 puzzles).\n")
    w("The top-set section of the tuned-clang uniqueness run loaded an earlier build of `libsudoku.so` (sha256")
    w("`8557ebf9…`), all later runs the reproducible rebuild (`34b80cec…`, built with `--remap-path-prefix`); the two")
    w("files have byte-identical `.text` and `.rodata` sections (same rustc, flags, lockfile); only embedded build")
    w("paths differ.\n")
    notes = [(k, n) for k, v in parsed.items() for n in v["notes"]
             if n.startswith(("# NOTE: exit status", "# FAILED", "Error during"))]
    if notes:
        w("Failures / aborts recorded in the raw logs:\n")
        for k, n in notes:
            w(f"- `{parsed[k]['file']}`: `{n}`")
        w("")

    # ------------------------------------------------------------------ overviews
    w("## 1. Overview: top set\n")
    if "clang_native" in data:
        overview(w, "Uniqueness mode (limit=2), tuned clang", data["clang_native"], TOP)
    if "gcc_native" in data:
        overview(w, "Uniqueness mode (limit=2), tuned gcc", data["gcc_native"], TOP)
    if "clang_v3" in data:
        overview(w, "Uniqueness mode (limit=2), portable clang (`-march=x86-64-v3`)", data["clang_v3"], TOP)
    if "clang_native_first" in data:
        overview(w, "First-solution mode (`-f`, limit=1), tuned clang", data["clang_native_first"], TOP)
    if "gcc_native_first" in data:
        overview(w, "First-solution mode (`-f`, limit=1), tuned gcc", data["gcc_native_first"], TOP)
    if "clang_v3_first" in data:
        overview(w, "First-solution mode (`-f`, limit=1), portable clang", data["clang_v3_first"], TOP)
    w("Reminder for the first-solution tables: sk_bforce2's wrapper ignores `limit`, so its `-f` numbers are")
    w("still uniqueness checks; fsss2 switches to a has-any-solution routine; tdoku additionally extracts the")
    w("81-char solution in this mode (it does not in uniqueness mode). See the harness notes, sections 4-5.\n")

    def ratio_table(title, num_key, den_key, solvers):
        if num_key not in data or den_key not in data:
            return
        w(f"**{title}**\n")
        w("| dataset | " + " | ".join(solvers) + " |")
        w("|---|" + "---:|" * len(solvers))
        for ds in data[den_key]:
            cells = []
            for s in solvers:
                a = data[num_key].get(ds, {}).get(s)
                b = data[den_key].get(ds, {}).get(s)
                cells.append(f"{a['us'] / b['us']:.2f}" if a and b else "–")
            w(f"| {ds} | " + " | ".join(cells) + " |")
        w("")

    w("## 2. Ratios (same solver, same test set)\n")
    w("Numerator and denominator come from separate runs (and the tuned-clang uniqueness run used `-t15 -w5`")
    w("against `-t5 -w2` for the others), each a single run on a shared VM. The sk_bforce2 column of the last table is a")
    w("noise gauge (identical work in both modes; observed 0.97 to 1.18): differences below about 20 % are unresolved.\n")
    ratio_table("Portable ÷ tuned clang, uniqueness mode (>1 = the x86-64-v3 build is slower)", "clang_v3", "clang_native", TOP)
    ratio_table("gcc ÷ clang, both tuned, uniqueness mode (>1 = gcc slower)", "gcc_native", "clang_native", TOP)
    ratio_table("First-solution ÷ uniqueness, tuned clang (<1 = first-solution mode is cheaper)", "clang_native_first", "clang_native", TOP)

    # ------------------------------------------------------------------ per dataset
    def full_tables(section_title, keys):
        keys = [k for k in keys if k in data]
        if not keys:
            return
        w(f"## {section_title}\n")
        datasets = list(data[keys[0]].keys())
        for ds in datasets:
            w(f"### {ds}\n")
            solvers = []
            for k in keys:
                for s in data[k].get(ds, {}):
                    if s not in solvers:
                        solvers.append(s)
            first = data[keys[0]].get(ds, {})
            solvers.sort(key=lambda s: (first[s]["us"] if s in first else float("inf")))
            head = "| solver | "
            sep = "|---|"
            for k in keys:
                head += f"{SHORT[k]} µs/puzzle | puzzles/s | guesses/puzzle | %no-guess | "
                sep += "---:|---:|---:|---:|"
            head += "args (" + " / ".join(SHORT[k] for k in keys) + ") |"
            sep += "---|"
            w(head)
            w(sep)
            for s in solvers:
                row = f"| {s} | "
                args = []
                for k in keys:
                    r = data[k].get(ds, {}).get(s)
                    if r:
                        row += f"{fmt_us(r['us'])} | {fmt_pps(r['pps'])} | {fmt_g(r['guesses'])} | {fmt_pct(r['pct'])} | "
                        args.append(" ".join(a for a in r["args"].split() if a[:2] in ("-t", "-w")))
                    else:
                        row += "– | – | – | – | "
                        args.append("–")
                row += " / ".join(args) + " |"
                w(row)
            w("")

    full_tables("3. Per dataset — UNIQUENESS mode (limit=2), all solvers",
                ["clang_native", "gcc_native", "clang_v3"])
    full_tables("4. Per dataset — FIRST-SOLUTION mode (`-f`, limit=1), top set",
                ["clang_native_first", "gcc_native_first", "clang_v3_first"])

    with open(OUT, "w") as f:
        f.write("\n".join(lines) + "\n")
    print(f"wrote {OUT} ({len(lines)} lines) from {', '.join(parsed)}")


if __name__ == "__main__":
    main()
