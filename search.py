#!/usr/bin/env python3
"""Looks for promising graphs, on and on, and keeps data about every graph. Stop it with Ctrl-C, start it again and it goes on.

    ./search.py                 until Ctrl-C
    ./search.py --hours 8       for 8 hours
    ./search.py --only 2in12    one speed (moves in gt), may be given more than once
    ./search.py --report        only writes the summary anew

What it leaves in search/:
    graphs.tsv      one line per graph: the guess of its push limit, what came of it, the real push limit
    best/           the lightest flyers per speed (.layout, and .txt with a start from rest)
    summary.md      the table of the best, and how good the guesses are
"""
import argparse, collections, csv, math, os, pathlib, random, shutil, subprocess, sys, tempfile, time

ROOT = pathlib.Path(__file__).resolve().parent
OUT, TOOL = ROOT / "search", ROOT / "target/release/graph-construct"
LOG, BEST = OUT / "graphs.tsv", OUT / "best"
HEAD = "moves cycle seed segments graph guess result pl loads blocks pistons".split()
# Moves in gt, and the most segments. Includes fast 5+ b/s targets (3in12, 3in11, 4in15, 5in19).
SPEEDS = {(1, 9): 6, (1, 10): 5, (2, 11): 6, (2, 12): 6, (2, 13): 6, (2, 14): 6, (2, 16): 6, (3, 11): 7, (3, 12): 7, (3, 14): 7, (3, 15): 7, (3, 16): 7, (3, 18): 7, (3, 20): 7, (4, 15): 8, (4, 18): 8, (4, 20): 8, (5, 19): 8}
KEEP = 5  # flyers per speed in best/


def rows():
    if not LOG.exists():
        return []
    with LOG.open(newline="") as f:
        # A line that was cut off by a stop is left out.
        return [r for r in csv.DictReader(f, delimiter="\t") if r.get("pistons") is not None]


def weight(row):
    loads = [int(n) for n in row["loads"].strip("[]").split(",")]
    return int(row["pl"]), sum(2.0 ** n for n in loads) / len(loads)


def flying(all_rows):
    by = collections.defaultdict(dict)
    for r in all_rows:
        if r["result"] == "flies":
            old = by[int(r["moves"]), int(float(r["cycle"]))]
            if r["graph"] not in old or weight(r) < weight(old[r["graph"]]):
                old[r["graph"]] = r
    return {speed: sorted(graphs.values(), key=weight) for speed, graphs in by.items()}


def report():
    all_rows = rows()
    best = flying(all_rows)
    lines = ["# What search.py found", "", f"{len(all_rows)} graphs, written {time.strftime('%Y-%m-%d %H:%M')}", "",
             "| moves in gt | blocks/s | looked | built | PL | graphs with that PL | lightest graph |", "|---|---|---|---|---|---|---|"]
    count = collections.Counter((int(r["moves"]), int(float(r["cycle"])), r["result"]) for r in all_rows)
    for m, c in sorted({k[:2] for k in count}, key=lambda s: s[0] / s[1]):
        looked, built = sum(n for k, n in count.items() if k[:2] == (m, c)), count[m, c, "flies"]
        good = best.get((m, c), [])
        pl = good[0]["pl"] if good else "-"
        lines.append(f"| {m} in {c} | {20 * m / c:.2f} | {looked} | {built} | {pl} | {sum(r['pl'] == pl for r in good)} | {good[0]['graph'] if good else ''} |")
    lines += ["", "## What became of the graphs", ""] + [f"- {k}: {n}" for k, n in collections.Counter(r["result"] for r in all_rows).most_common()]
    pairs = [(float(r["guess"]), int(r["pl"])) for r in all_rows if r["result"] == "flies" and r["guess"]]
    if pairs:
        off = [g - p for g, p in pairs]
        lines += ["", "## Guess against real push limit", "", f"{len(off)} flyers: {sum(map(abs, off)) / len(off):.2f} off on average, {sum(off) / len(off):+.2f} guess minus real", "", "| real PL | flyers | mean guess |", "|---|---|---|"]
        for p in sorted({p for _, p in pairs}):
            mine = [g for g, q in pairs if q == p]
            lines.append(f"| {p} | {len(mine)} | {sum(mine) / len(mine):.1f} |")
    (OUT / "summary.md").write_text("\n".join(lines) + "\n")
    return best


def keep(folder, moves, cycle, seed):
    """The best flyer of a run goes to best/, if it is among the lightest there."""
    names = sorted(folder.glob(f"{moves}in{cycle}_pl*.layout"), key=lambda f: f.stat().st_mtime)
    pl = lambda f: int(f.name.split("_pl")[1].split("_")[0])
    if names:
        new = min(names, key=lambda f: (pl(f), -f.stat().st_mtime))
        for file in (new, new.with_suffix(".txt")):
            if file.exists():
                shutil.copy(file, BEST / f"{file.stem}_seed{seed}{file.suffix}")
    for old in sorted(BEST.glob(f"{moves}in{cycle}_pl*.layout"), key=lambda f: (pl(f), f.stat().st_mtime))[KEEP:]:
        old.unlink()
        old.with_suffix(".txt").unlink(missing_ok=True)
    for file in folder.glob("broken_*.layout"):  # flyers that the rules liked and the engine did not: good for tests
        (OUT / "broken").mkdir(exist_ok=True)
        shutil.copy(file, OUT / "broken" / f"{file.stem}_seed{seed}.layout")


def main():
    ask = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask.add_argument("--hours", type=float, default=math.inf)
    ask.add_argument("--seconds", type=int, default=120, help="per run (default 120)")
    ask.add_argument("--jobs", type=int, default=max(1, (os.cpu_count() or 2) // 2), help="graphs at the same time (default: half of the cores)")
    ask.add_argument("--only", action="append", metavar="MOVESinGT")
    ask.add_argument("--report", action="store_true")
    args = ask.parse_args()
    BEST.mkdir(parents=True, exist_ok=True)
    if args.report:
        report()
        return print(f"{OUT / 'summary.md'}")
    if not TOOL.exists():
        sys.exit("Build it first: . ./env.sh; cargo build --release --manifest-path tools/Cargo.toml --target-dir target")
    speeds = dict(SPEEDS)
    if args.only:
        wanted = [tuple(map(int, one.split("in"))) for one in args.only]
        speeds = {s: SPEEDS.get(s, 6) for s in wanted}
    if not LOG.exists():
        LOG.write_text("\t".join(HEAD) + "\n")
    elif not LOG.read_bytes().endswith(b"\n"):
        LOG.open("a").write("\n")
    end = time.time() + args.hours * 3600
    seed = max((int(r["seed"]) for r in rows()), default=0)
    print("Ctrl-C stops it, nothing is lost.", flush=True)
    try:
        while time.time() < end:
            for (moves, cycle), most in speeds.items():
                if time.time() >= end:
                    break
                seed += 1
                # Two of three runs go on from the lightest graphs so far, the others begin anew.
                good = flying(rows()).get((moves, cycle), [])
                start = [r["graph"] for r in random.sample(good[:12], min(4, len(good)))] if seed % 3 else []
                seconds = max(1, min(args.seconds, int(end - time.time()))) if end < math.inf else args.seconds
                with tempfile.TemporaryDirectory() as folder:
                    run = subprocess.run([TOOL, "evolve", str(moves), str(cycle), *start, "--segments", f"2-{most}", "--seconds", str(seconds), "--seed", str(seed),
                                          "--jobs", str(args.jobs), "--save", folder, "--log", LOG], capture_output=True, text=True, cwd=ROOT)
                    if run.returncode:
                        print(f"{moves} in {cycle}, seed {seed}: failed: {run.stderr.strip()[-300:]}", flush=True)
                        continue
                    keep(pathlib.Path(folder), moves, cycle, seed)
                best = report().get((moves, cycle), [])
                tally = next((l for l in run.stdout.splitlines() if " graphs, " in l), "")
                print(f"{time.strftime('%H:%M')}  {moves} in {cycle:2}  best PL {best[0]['pl'] if best else '-':>2}  {'from ' + str(len(start)) + ' good' if start else 'anew':11}  {tally}", flush=True)
    except KeyboardInterrupt:
        print("\nstopped")
    report()
    print(f"See {OUT / 'summary.md'}, and {BEST}/")


main()
