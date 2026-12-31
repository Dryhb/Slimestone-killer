#!/usr/bin/env python3
"""Extract all 4-in-15 engines normalized to +z flight with min corner (0,0,0)."""
import json, os, re

ROOT = "/home/dryhb/Documents/MC/AI/Slimestone-killer"
OUT = os.path.join(ROOT, "From_Pingu/chain_starting_engines/engines")
HOOK = os.path.join(ROOT, "From_Pingu/Chains_work_code/chains_joined_restart/join/A/hook")
os.makedirs(OUT, exist_ok=True)

DIRS = ["down", "up", "north", "south", "west", "east"]
# Rotate +x -> +z: (x,y,z) -> (-z,y,x)
def rot_x_to_z_pos(p):
    return (-p[2], p[1], p[0])
ROT_X_TO_Z_DIR = {"east": "south", "south": "west", "west": "north", "north": "east", "up": "up", "down": "down"}

def rot_x_to_z_line(line):
    parts = line.split()
    x, y, z = int(parts[0]), int(parts[1]), int(parts[2])
    nx, ny, nz = rot_x_to_z_pos((x, y, z))
    rest = []
    for tok in parts[3:]:
        if tok.startswith("facing="):
            d = tok.split("=", 1)[1]
            rest.append("facing=" + ROT_X_TO_Z_DIR[d])
        else:
            rest.append(tok)
    return (nx, ny, nz, " ".join(rest))

def parse_txt_blocks(path):
    blocks = []
    triggers = []
    with open(path) as f:
        for line in f:
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            parts = line.split()
            if parts[0] in ("poke", "update", "fire", "pulse", "extend", "power", "at"):
                triggers.append(line)
                continue
            x, y, z = int(parts[0]), int(parts[1]), int(parts[2])
            # Convert | separators (from eng_*.txt) to spaces
            name_tok = parts[3]
            if "|" in name_tok:
                attrs = " ".join(name_tok.split("|"))
            else:
                attrs = " ".join(parts[3:])
                # drop trailing metadata if present
                toks = attrs.split()
                keep = [toks[0]]
                for t in toks[1:]:
                    if "=" in t:
                        keep.append(t)
                    else:
                        break
                attrs = " ".join(keep)
            blocks.append((x, y, z, attrs))
    return blocks, triggers

def normalize(blocks):
    mx = min(b[0] for b in blocks)
    my = min(b[1] for b in blocks)
    mz = min(b[2] for b in blocks)
    out = [(x - mx, y - my, z - mz, a) for x, y, z, a in blocks]
    out.sort()
    return out, (mx, my, mz)

def save(name, blocks, kicks=None, comment=None):
    blocks, shift = normalize(blocks)
    with open(os.path.join(OUT, name + ".txt"), "w") as f:
        if comment:
            f.write(f"# {comment}\n")
        for x, y, z, a in blocks:
            f.write(f"{x} {y} {z} {a}\n")
    if kicks is not None:
        with open(os.path.join(OUT, name + ".kicks"), "w") as f:
            for x, y, z in kicks:
                f.write(f"{x - shift[0]},{y - shift[1]},{z - shift[2]}\n")
    return len(blocks), shift

# 1. Extract imp_*.txt all 5 rest states q=0..4
NAME_MAP = {
    "slime": "slime_block",
    "honey": "honey_block",
    "redstone": "redstone_block",
    "terracotta": "cyan_glazed_terracotta facing=north",
}
for eng in ("e48", "fm987", "v2", "pat7"):
    raw = open(os.path.join(HOOK, f"imp_{eng}.txt")).read().strip().splitlines()[-1]
    j = json.loads(raw)
    W = j["words"]
    mvs = [[t for t in range(15) if w[t] == "1"] for w in W]
    def made(mv, t):
        return sum(1 for x in range(t) if x % 15 in mv)
    for q in range(5):
        T = 2 + 3 * q
        blocks = []
        kicks = []
        for k in j["cells"]:
            x, y, z = k[3:6]
            pos = (z, y, x + made(mvs[k[1]], T))
            blocks.append((*pos, NAME_MAP[k[0]]))
        for p in j["pistons"]:
            x, y, z = p["at"]
            pos = (z, y, x + made(p["moves"], T))
            face = "south" if p["face"] == 0 else "north"
            blocks.append((*pos, f"piston sticky={int(p['sticky'])} facing={face} extended=0"))
            if p["shots"][0][0] == T:
                kicks.append(pos)
        n, _ = save(f"{eng}_q{q}", blocks, kicks, f"{eng} rest pose q={q} (T={T}), PL{j['limit']}, {len(blocks)}b, +z")
        print(f"{eng}_q{q}: {n}b, {len(kicks)} kicks, PL{j['limit']}")

# 2. Extract eng_*m.txt (mirrored versions)
for eng in ("e48", "fm987", "v2", "pat7"):
    for suf in ("", "m"):
        b, _ = parse_txt_blocks(os.path.join(HOOK, f"eng_{eng}{suf}.txt"))
        if suf == "m":
            n, _ = save(f"{eng}m_q0", b, None, f"{eng}m from hook/eng_{eng}m.txt, {len(b)}b, +z")
            print(f"{eng}m_q0: {n}b")

# 3. pingu987 and pingu46
for fname, outname in [
    ("search/pingu/5.33bps-from-987-PL16.txt", "pingu987"),
    ("search/pingu/5.33bps-4-moves-46-blocks-PL16.txt", "pingu46"),
]:
    b, tr = parse_txt_blocks(os.path.join(ROOT, fname))
    n, shift = save(outname, b, None, f"{outname} from {fname}, {len(b)}b, +z; original trigger: {tr}")
    print(f"{outname}: {n}b (orig triggers: {tr})")

# 4. fm987_4in15_pl16_one_stroke_left_46b.txt (flies +x -> rotate to +z)
b_raw, tr = parse_txt_blocks(os.path.join(ROOT, "search/pl16_step/fm987_4in15_pl16_one_stroke_left_46b.txt"))
b_rot = []
for x, y, z, a in b_raw:
    nx, ny, nz = rot_x_to_z_pos((x, y, z))
    toks = a.split()
    ntoks = [toks[0]]
    for t in toks[1:]:
        if t.startswith("facing="):
            ntoks.append("facing=" + ROT_X_TO_Z_DIR[t.split("=", 1)[1]])
        else:
            ntoks.append(t)
    b_rot.append((nx, ny, nz, " ".join(ntoks)))
n, shift = save("fm987_os46", b_rot, None, f"fm987_4in15_pl16_one_stroke_left_46b rotated +x->+z, {len(b_rot)}b; orig trigger: {tr}")
print(f"fm987_os46: {n}b (orig triggers: {tr})")

# 5. engine_PL15_48.txt from bundle (flies +x -> rotate to +z)
bundle = open(os.path.join(ROOT, "search/imported/23_4.5_bps_all_slime_and_2_more.bundle")).read()
m = re.search(r"=== engine_PL15_48\.txt\n(.*?)(?=\n=== |\Z)", bundle, re.S)
assert m, "engine_PL15_48.txt not found"
b_rot = []
for line in m.group(1).splitlines():
    line = line.strip()
    if not line or line.startswith("#"):
        continue
    b_rot.append(rot_x_to_z_line(line))
n, _ = save("e48_bundle", b_rot, None, f"engine_PL15_48 from bundle rotated +x->+z, {len(b_rot)}b")
print(f"e48_bundle: {n}b")
