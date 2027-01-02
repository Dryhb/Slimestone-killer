#!/usr/bin/env python3
"""halves.py MACHINE.txt ... : splits the blocks of an engine into its halves, as the first strokes of each way of flying move them."""
import re, subprocess, sys, pathlib, collections
tool = pathlib.Path(__file__).resolve().parents[2] / "target/release/diagonal"
for f in sys.argv[1:]:
    blocks = {}
    for l in open(f):
        p = l.split()
        if p and p[0].lstrip("-").isdigit():
            blocks[tuple(map(int, p[:3]))] = " ".join(p[3:]).replace(" powered=0", "").replace(" extended=0", "")
    out = subprocess.run([tool, "strokes", "--ticks", "9", f], capture_output=True, text=True).stdout
    for way in out.split("  by ")[1:]:
        print(f"== {f}: by {way.splitlines()[0]}")
        moves = [l for l in way.splitlines()[1:] if not l.rstrip().endswith("moves 0: []")]
        for l in moves[:2]:
            at = [tuple(map(int, m)) for m in re.findall(r"\[(-?\d+), (-?\d+), (-?\d+)\]", l.split(": ", 1)[1])]
            print("  " + l.strip().split(": ")[0])
            for p in sorted(at):
                print(f"     {p}  {blocks.get(p, '?')}")
            print("     kinds:", dict(collections.Counter(blocks.get(p, "?").split()[0] for p in at)))
