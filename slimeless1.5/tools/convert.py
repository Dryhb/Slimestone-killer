#!/usr/bin/env python3
"""Build ../source_understood from ../source: images by their 128 px cells, schematics and the world by their block ids.
Run with python3 -I. Needs Pillow and numpy."""
import sys, os, glob, gzip, zlib, struct, zipfile, tempfile
here = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, here)
from nbt import load
from PIL import Image
import numpy as np
root = os.path.dirname(here); SRC = root + "/source"; OUT = root + "/source_understood"
DIR = ["down", "up", "north", "south", "west", "east"]
V = [(0, -1, 0), (0, 1, 0), (0, 0, -1), (0, 0, 1), (-1, 0, 0), (1, 0, 0)]
b = lambda v: "true" if v else "false"
def piston(sticky, face, ext): return f"{'sticky_piston' if sticky else 'piston'} facing={DIR[face]} extended={b(ext)}"
def head(sticky, face): return f"piston_head facing={DIR[face]} type={'sticky' if sticky else 'normal'}"

def write(name, view, cells, notes):
    os.makedirs(f"{OUT}/{name}", exist_ok=True)
    order = sorted(cells, key=lambda p: (p[1], p[2], p[0]))
    open(f"{OUT}/{name}/start.txt", "w").write("".join(f"# {n}\n" for n in notes) + "".join(f"{p[0]} {p[1]} {p[2]} {cells[p]}\n" for p in order))
    open(f"{OUT}/{name}/view.txt", "w").write(view + "\n")

# ---- images: tile classes in the order they first appear, see tiles() ----
def tiles():
    uniq, grids = [], {}
    for f in sorted(glob.glob(SRC + "/*.png")):
        im = np.array(Image.open(f).convert("RGBA")).astype(int)
        g = []
        for r in range(im.shape[0] // 128):
            row = []
            for c in range(im.shape[1] // 128):
                t = im[r*128:r*128+128, c*128:c*128+128].copy(); t[t[..., 3] == 0] = (255, 255, 255, 0); t = t[..., :3]
                if (t > 250).all(): row.append(-1); continue
                for i, u in enumerate(uniq):
                    if np.abs(u - t).max() < 8: row.append(i); break
                else: uniq.append(t); row.append(len(uniq) - 1)
            g.append(row)
        grids[os.path.basename(f)[:-4]] = g
    assert len(uniq) == 14, "the tile set changed"
    return grids
# class: (kind, facing, sticky)
E, W, D = 5, 4, 0
TILE = {0: ("piston", E, 0), 13: ("piston", E, 1), 5: ("piston", W, 0), 10: ("piston", W, 1), 1: ("glass",), 6: ("glass",),
        2: ("redstone",), 3: ("head", W, 0), 7: ("head", W, 1), 9: ("head", E, 0), 4: ("base", W), 8: ("base", E),
        11: ("base", D), 12: ("head", D, 1)}

def images():
    names = {"2 Way Infinitely Expendable Piston Bridge": ("bridge_2way", "top"), "BACKWARDS_WIRE": ("backwards_wire", "top"),
             "delay_circuit": ("delay_circuit", "top"), "Downwards Extension2": ("downwards_extension_small", "side"),
             "Downwards Extension": ("downwards_extension_big", "side")}
    for src, g in tiles().items():
        name, view = names[src]; cells = {}; notes = [f"from source/{src}.png ({view} view, resting state). Column n is x = n - 1."]
        pos = (lambda c, r: (c, 10, r)) if view == "top" else (lambda c, r: (c, 20 - r, 0))
        notes.append("row A is z = 0, B is z = 1; y = 10" if view == "top" else "row A is y = 20, each row below is one less; z = 0")
        kind = {}
        for r, row in enumerate(g):
            for c, v in enumerate(row):
                if v >= 0: kind[pos(c, r)] = TILE[v]
        step = lambda p, d, n=1: tuple(a + n * q for a, q in zip(p, V[d]))
        for p, k in kind.items():
            if k[0] == "glass": cells[p] = "glass"
            elif k[0] == "redstone": cells[p] = "redstone_block"
            elif k[0] == "piston": cells[p] = piston(k[2], k[1], False)
            elif k[0] == "head":
                q = kind[step(p, k[1], -1)]; assert q == ("base", k[1]), (src, p)
                cells[p] = head(k[2], k[1])
            else:
                h = kind[step(p, k[1])]; assert h[0] == "head" and h[1] == k[1], (src, p)
                cells[p] = piston(h[2], k[1], True)
        if name == "downwards_extension_small":
            cells[pos(2, 0)] = "glass"; notes.append("glass at A3 is not in the image: added (your suggestion), without it nothing cascades")
        write(name, view, cells, notes)

# ---- schematics and the world: 1.5 block ids ----
def block(i, m):
    if i in (29, 33): return piston(i == 29, m & 7, m >> 3), None
    if i == 34: return head(m >> 3, m & 7), None
    if i in (20, 95): return "glass", None
    if i == 152: return "redstone_block", None
    if i in (41, 42, 57): return "sandstone", {41: "gold_block", 42: "iron_block", 57: "diamond_block"}[i]
    if i == 69:
        return f"lever facing={['down_x', 'east', 'west', 'south', 'north', 'up_z', 'up_x', 'down_z'][m & 7]} powered={b(m & 8)}", None
    if i == 68: return None, "wall sign, left out"
    raise ValueError(f"unknown block id {i}")

def checked(cells):
    for p, t in cells.items():
        w = t.split()
        if w[0].endswith("piston") and w[-1] == "extended=true":
            d = DIR.index(w[1][7:]); h = cells.get(tuple(a + q for a, q in zip(p, V[d])))
            assert h == head(w[0].startswith("sticky"), d), ("no head", p, t, h)

def add(cells, notes, p, i, m):
    t, note = block(i, m)
    if note: notes.append(f"{p[0]} {p[1]} {p[2]}: {'sandstone stands in for ' + note if t else note}")
    if t: cells[p] = t

def schematics():
    for f in sorted(glob.glob(SRC + "/*.schematic")):
        src = os.path.basename(f)[:-10]; d = load(gzip.open(f).read()); cells = {}
        notes = [f"from source/{src}.schematic; y is 10 + the schematic's y"]
        for i, v in enumerate(d["Blocks"]):
            if v:
                y, rest = divmod(i, d["Width"] * d["Length"]); z, x = divmod(rest, d["Width"])
                add(cells, notes, (x, y + 10, z), v, d["Data"][i])
        for s in d.get("TileEntities", []):
            if s.get("id") == "Sign": notes.append("sign: " + " ".join(s[k] for k in ("Text1", "Text2", "Text3", "Text4") if s[k]))
        checked(cells); write(src.replace(" ", "_").replace(".", "_"), "side", cells, notes)

def world():
    tmp = tempfile.mkdtemp(); zipfile.ZipFile(SRC + "/Simple_Manual_Engine.zip").extractall(tmp)
    raw = {}
    for f in glob.glob(tmp + "/Simple_Manual_Engine/region/*.mca"):
        buf = open(f, "rb").read()
        for i in range(1024):
            off = int.from_bytes(buf[i*4:i*4+3], "big") * 4096
            if not off: continue
            n = struct.unpack(">i", buf[off:off+4])[0]
            c = load(zlib.decompress(buf[off+5:off+4+n]))["Level"]
            if not (-4 <= c["xPos"] <= 0 and -41 <= c["zPos"] <= -38): continue
            for s in c["Sections"]:
                for j, v in enumerate(s["Blocks"]):
                    p = (c["xPos"]*16 + (j & 15), s["Y"]*16 + (j >> 8), c["zPos"]*16 + (j >> 4 & 15))
                    if v and -40 <= p[0] <= -11 and -628 <= p[2] <= -618 and 4 <= p[1] <= 12:
                        raw[p] = (v, s["Data"][j//2] >> (4*(j & 1)) & 15)
    cells = {}; notes = ["from source/Simple_Manual_Engine.zip, as saved (may not be at rest). World coordinates. Stained glass is glass."]
    for p, (v, m) in sorted(raw.items()): add(cells, notes, p, v, m)
    checked(cells); write("Simple_Manual_Engine", "top", cells, notes)

images(); schematics(); world()
