#!/usr/bin/env python3
"""Run a design and draw it each time it has settled.  show.py DIR [trigger.txt...] [-t TICKS] [-a]
DIR holds start.txt; view.txt says 'top' or 'side'. Legend: G glass, R redstone, S sandstone;
P> piston, Y> sticky piston, trailing = : extended; h> head, j> sticky head; ** moving."""
import sys, subprocess, os
here = os.path.dirname(os.path.abspath(__file__))
ARROW = "v^^v<>"   # down up north south west east, as drawn in a top view
def glyph(i, m, view):
    d = m & 7
    a = ["d", "u", "^", "v", "<", ">"][d] if view == "top" else ["v", "^", "n", "s", "<", ">"][d]
    if i == 20: return "G"
    if i == 152: return "R"
    if i == 24: return "S"
    if i == 69: return "L"
    if i in (29, 33): return ("Y" if i == 29 else "P") + a + ("=" if m & 8 else "")
    if i == 34: return ("j" if m & 8 else "h") + a
    if i == 36: return "**"
    return str(i)
def run(design, trigs, ticks):
    exe = os.path.join(here, "run")
    out = subprocess.run([exe, os.path.join(design, "start.txt"), str(ticks), *trigs], capture_output=True, text=True, check=True).stdout
    frames = []
    for line in out.splitlines():
        w = line.split()
        if w[0] == "T": frames.append({})
        elif w[0] == "B":
            i, m = map(int, w[4].split(":")); frames[-1][int(w[1]), int(w[2]), int(w[3])] = (i, m)
        elif w[0] == "ABORT": print(line)
    return frames
def draw(cells, view, box):
    (x0, x1), (r0, r1), depth = box
    for d in depth:
        if len(depth) > 1: print(f" layer {d}")
        rows = range(r0, r1 + 1) if view == "top" else range(r1, r0 - 1, -1)
        for r in rows:
            line = ""
            for x in range(x0, x1 + 1):
                key = (x, d, r) if view == "top" else (x, r, d)
                line += (glyph(*cells[key], view) if key in cells else ".").ljust(4)
            print(f"{r:4} {line.rstrip()}")
def box_of(frames, view):
    keys = {k for f in frames for k in f}
    ax = lambda i: sorted({k[i] for k in keys})
    x, y, z = ax(0), ax(1), ax(2)
    r, d = (z, y) if view == "top" else (y, z)
    return (x[0], x[-1]), (r[0], r[-1]), d
if __name__ == "__main__":
    args = sys.argv[1:]; ticks, every = 100, False
    if "-t" in args: i = args.index("-t"); ticks = int(args[i + 1]); del args[i:i + 2]
    if "-a" in args: every = True; args.remove("-a")
    design, trigs = args[0], args[1:]
    view = open(os.path.join(design, "view.txt")).read().strip()
    frames = run(design, trigs, ticks)
    box = box_of(frames, view)
    print("    x from", box[0][0])
    last = None
    for t, f in enumerate(frames):
        moving = any(i == 36 for i, _ in f.values())
        stable = t + 1 == len(frames) or frames[t + 1] == f
        if f != last and (every or t == 0 or (stable and not moving)):
            print(f"-- tick {t}"); draw(f, view, box); last = f
