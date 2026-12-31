#!/usr/bin/env python3
"""Generate phase-shifted rear engine files eng_<name>_p<dq>.txt for dq=0..4
so every engine covers all 5 rest phases r=0..4 (all 5 N mod 5 classes!)."""
import json, os, subprocess

ROOT = "/home/dryhb/Documents/MC/AI/Slimestone-killer"
HOOK_SRC = os.path.join(ROOT, "From_Pingu/Chains_work_code/chains_joined_restart/join/A/hook")
OUT_HOOK = os.path.join(ROOT, "From_Pingu/chain_starting_engines/code/hook_pl16_allN/hook")
os.makedirs(OUT_HOOK, exist_ok=True)

NAME = {
    "slime": "slime_block",
    "honey": "honey_block",
    "redstone": "redstone_block",
    "terracotta": "cyan_glazed_terracotta",
}

def load_imp_at_q(eng, q):
    raw = open(os.path.join(HOOK_SRC, f"imp_{eng}.txt")).read().strip().splitlines()[-1]
    j = json.loads(raw)
    W = j["words"]
    mvs = [[t for t in range(15) if w[t] == "1"] for w in W]
    def made(mv, t):
        return sum(1 for x in range(t) if x % 15 in mv)
    T = 2 + 3 * q
    # Per-slot mv bits (5 slots starting at T): slot s checks (T + 3*s) % 15 in mv
    def word5(mv):
        return "".join("1" if (T + 3 * s) % 15 in mv else "0" for s in range(5))
    lines = []
    # Match eng_*.txt format: x y z block|attrs mv5 tag kick
    for k in j["cells"]:
        x, y, z = k[3:6]
        pos = (z, y, x + made(mvs[k[1]], T))
        b = NAME[k[0]]
        if k[0] == "terracotta":
            b += "|facing=north"
        lines.append((pos[0], pos[1], pos[2], b, word5(mvs[k[1]]), f"c{k[1]}", 0))
    # Sort piston kicks carefully: match original imp_eng q=0 order when possible
    kicks = []
    for i, p in enumerate(j["pistons"]):
        x, y, z = p["at"]
        pos = (z, y, x + made(p["moves"], T))
        face = "south" if p["face"] == 0 else "north"
        b = f"piston|sticky={int(p['sticky'])}|facing={face}|extended=0"
        # Kick if piston fires at T (matches imp_*.txt shots[0][0] == T)
        mv = p["moves"]
        # Actually kick rank: 1 if fires at T, else 0
        k = 0
        if p["shots"][0][0] == T:
            k = len(kicks) + 1
            kicks.append(pos)
        lines.append((pos[0], pos[1], pos[2], b, word5(mv), f"p{i}", k))
    # Mirror-X version: swap east/west (here pistons face north/south so unchanged!), x -> max_x - x
    max_x = max(l[0] for l in lines)
    mx_lines = [(max_x - l[0], l[1], l[2], l[3], l[4], l[5], l[6]) for l in lines]
    return lines, mx_lines

def write_eng(path, lines):
    with open(path, "w") as f:
        for x, y, z, b, w5, tag, k in lines:
            f.write(f"{x} {y} {z} {b} {w5} {tag} {k}\n")

def check_eng_rs(lines):
    return sorted({l[4].index("0") for l in lines if l[5].startswith("c")})

for eng in ("e48", "fm987", "v2", "pat7"):
    for q in range(5):
        lines, mx_lines = load_imp_at_q(eng, q)
        write_eng(os.path.join(OUT_HOOK, f"eng_{eng}_q{q}.txt"), lines)
        write_eng(os.path.join(OUT_HOOK, f"eng_{eng}m_q{q}.txt"), mx_lines)
        print(f"eng_{eng}_q{q} / {eng}m_q{q}: {len(lines)}b, kicks={sum(1 for l in lines if l[6]>0)}, r={check_eng_rs(lines)}")

# Also swap honey<->slime in existing eng_*.txt? Wait: parity swap on the REAR engine lets N=4 match N=9!
# Note: we should ALSO test honey<->slime parity-swapped versions of each rear engine (keeping internal piston/RS intact!)
# Wait: does swapping honey<->slime inside fm987/v2/e48/pat7 keep them flying? Only swap the front segment 'c' that contacts the chain?
# Better: swap ALL honey<->slime in the whole engine (if it still flies) OR generate a parity-flipped hf176_16/h0!
# Check first which engines work cleanly with ALL honey<->slime swapped!
for eng in ("e48", "fm987", "v2", "pat7"):
    # Check using q=0 (known working kick order from hook/eng_*.txt)
    orig = [l.strip().split() for l in open(os.path.join(OUT_HOOK, f"eng_{eng}.txt")) if l.strip()]
    swapped = []
    for ps in orig:
        b = ps[3]
        if b == "slime_block": b = "honey_block"
        elif b == "honey_block": b = "slime_block"
        swapped.append((int(ps[0]), int(ps[1]), int(ps[2]), b, ps[4], ps[5], int(ps[6])))
    write_eng(os.path.join(OUT_HOOK, f"eng_{eng}_sw.txt"), swapped)
    max_x = max(l[0] for l in swapped)
    sw_mx = [(max_x - l[0], l[1], l[2], l[3], l[4], l[5], l[6]) for l in swapped]
    write_eng(os.path.join(OUT_HOOK, f"eng_{eng}m_sw.txt"), sw_mx)
print("Generated _q0..q4 and _sw rear engine variants.")
