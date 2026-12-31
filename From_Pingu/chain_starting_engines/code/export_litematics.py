#!/usr/bin/env python3
"""Export showcase machines in From_Pingu/chain_starting_engines/ to Version 7 .litematic files."""
import os, sys, time
ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "py"))
import nbt, litematic

BASE = os.path.join(ROOT, "From_Pingu", "chain_starting_engines")
OUT = os.path.join(BASE, "litematics")
os.makedirs(OUT, exist_ok=True)

def parse_txt(path):
    blocks = []
    with open(path) as f:
        for line in f:
            line = line.strip()
            if not line or line.startswith("#") or line.startswith("poke") or line.startswith("at ") or line.startswith("update"):
                continue
            parts = line.split()
            x, y, z = int(parts[0]), int(parts[1]), int(parts[2])
            bname = parts[3]
            props = {}
            for tok in parts[4:]:
                if "=" in tok:
                    k, v = tok.split("=", 1)
                    props[k] = v
            if bname == "piston":
                sticky = props.pop("sticky", "0") == "1"
                bname = "sticky_piston" if sticky else "piston"
                props["extended"] = "true" if props.get("extended", "0") in ("1", "true") else "false"
            blocks.append((x, y, z, bname, props))
    return blocks

def write_v7_litematic(path, blocks, name, desc):
    mx = min(b[0] for b in blocks)
    my = min(b[1] for b in blocks)
    mz = min(b[2] for b in blocks)
    norm = [(x - mx, y - my, z - mz, n, p) for x, y, z, n, p in blocks]
    sx = max(b[0] for b in norm) + 1
    sy = max(b[1] for b in norm) + 1
    sz = max(b[2] for b in norm) + 1
    key = lambda n, p: (n, tuple(sorted(p.items())))
    pal = [("air", ())]
    idx = {pal[0]: 0}
    arr = [0] * (sx * sy * sz)
    for x, y, z, n, p in norm:
        k = key(n, p)
        if k not in idx:
            idx[k] = len(pal)
            pal.append(k)
        arr[x + z * sx + y * sx * sz] = idx[k]
    bits = max(2, (len(pal) - 1).bit_length())
    big = 0
    for i, v in enumerate(arr):
        big |= v << (i * bits)
    nl = (len(arr) * bits + 63) // 64
    longs = [((big >> (64 * i)) & 0xFFFFFFFFFFFFFFFF) for i in range(nl)]
    longs = [l - (1 << 64) if l >= (1 << 63) else l for l in longs]
    P = []
    for n, p in pal:
        e = {"Name": (nbt.STR, "minecraft:" + n)}
        if p:
            e["Properties"] = (nbt.COMP, {k: (nbt.STR, v) for k, v in p})
        P.append(e)
    now = int(time.time() * 1000)
    reg = {
        "Position": (nbt.COMP, {"x": (nbt.INT, 0), "y": (nbt.INT, 0), "z": (nbt.INT, 0)}),
        "Size": (nbt.COMP, {"x": (nbt.INT, sx), "y": (nbt.INT, sy), "z": (nbt.INT, sz)}),
        "BlockStatePalette": (nbt.LIST, (nbt.COMP, P)),
        "BlockStates": (nbt.LARR, longs),
        "Entities": (nbt.LIST, (nbt.COMP, [])),
        "TileEntities": (nbt.LIST, (nbt.COMP, [])),
        "PendingBlockTicks": (nbt.LIST, (nbt.COMP, [])),
        "PendingFluidTicks": (nbt.LIST, (nbt.COMP, [])),
    }
    meta = {
        "Name": (nbt.STR, name),
        "Author": (nbt.STR, "Slimestone-killer"),
        "Description": (nbt.STR, desc),
        "EnclosingSize": (nbt.COMP, {"x": (nbt.INT, sx), "y": (nbt.INT, sy), "z": (nbt.INT, sz)}),
        "RegionCount": (nbt.INT, 1),
        "TimeCreated": (nbt.LONG, now),
        "TimeModified": (nbt.LONG, now),
        "TotalBlocks": (nbt.INT, len(norm)),
        "TotalVolume": (nbt.INT, sx * sy * sz),
    }
    root = {
        "MinecraftDataVersion": (nbt.INT, 5136),
        "Version": (nbt.INT, 7),
        "SubVersion": (nbt.INT, 1),
        "Metadata": (nbt.COMP, meta),
        "Regions": (nbt.COMP, {name: (nbt.COMP, reg)}),
    }
    nbt.dump(path, root)

SHOWCASE = [
    ("chain_starts_engine/chain_tracted_N09_starts_e48q3_259b_PL18.txt", "Smallest closed chain_tracted (N=9) starting e48_q3, 0 adapters/kicks, PL18-24, 900gt. Sim only."),
    ("chain_starts_engine/chain_tracted_N14_diet_starts_e48q3_315b_PL18.txt", "Lightest N=14 closed machine starting e48_q3, 0 adapters/kicks, PL18-22, 900gt. Sim only."),
    ("chain_starts_engine/chain_tracted_N14_starts_e48q3_319b_PL18.txt", "Headline closed chain_tracted (N=14) starting e48_q3, 0 adapters/kicks, PL18-24, 900gt. Sim only."),
    ("chain_starts_engine/chain_tracted_N14_sweep40_starts_e48q3_319b_PL18.txt", "Long-distance sweep-by (dz=+40) start of e48_q3 at t=151, PL18-24, 900gt. Sim only."),
    ("chain_starts_engine/chain_tracted_N19_starts_3x_e48q3_stagger_475b_PL18.txt", "Sequential 3-engine cascade along N=19 chain (t=7,22,37), PL18-24, 900gt. Sim only."),
    ("chain_starts_engine/chain_tracted_N14_tower_5x_e48q3_511b_PL18.txt", "5-high vertical e48_q3 engine-to-engine tower started by N=14 chain, PL18-24, 900gt. Sim only."),
    ("chain_starts_engine/chain_tracted_N14_e48q3_fm987q4_364b_PL18.txt", "0-adapter cross-family cascade: N=14 chain -> e48_q3 -> 45b fm987_q4, PL18-24, 900gt. Sim only."),
    ("chain_starts_engine/chain_tracted_N14_1b_terra_fm987q4_317b_PL18.txt", "1-block terracotta riding adapter: N=14 chain -> 45b fm987_q4, PL18-24, 900gt. Sim only."),
    ("chain_starts_engine/chain_tracted_N14_1b_rs_pat7q0_318b_PL18.txt", "1-block redstone riding adapter: N=14 chain -> 46b pat7_q0, PL18-24, 900gt. Sim only."),
    ("chain_starts_engine/chain_yours_escape_e48q3_288b_PL15.txt", "Pure PL15 open chain_yours launching e48_q3 into free flight, PL15-20. Sim only."),
    ("chain_starts_engine/chain_yours_escape_tower_3x_e48q3_384b_PL15.txt", "Pure PL15 open chain_yours launching 3-high vertical e48_q3 tower, PL15-20. Sim only."),
    ("chain_starts_engine/pulls24c_chain_starts_e48q3_387b_PL16.txt", "PL16 open chain (engine_pulls_24_c) starting e48_q3 from layer 5, PL16-25. Sim only."),
    ("adapted_chains/new_13_straight_w1_PL14-40_b13.txt", "Adapted flat 2+2 chain (13 b/l, 1-block widener), PL14-40, 25L. Sim only."),
    ("adapted_chains/new_11_diagonal_down_w1_PL14-38_b13.txt", "Adapted diag-down 2+2 chain (13 b/l, 1-block widener), PL14-38, 25L. Sim only."),
    ("adapted_chains/chain_4_w1_PL14-18_b13.txt", "Adapted flat 3+1 chain (13 b/l, 1-block widener), PL14-18, 25L. Sim only."),
    ("adapted_chains/engine_starts/new13_w1_e48_q3_M_PL15-30_35_40.txt", "Adapted flat 2+2 chain starting PL15 e48_q3, 0 adapters/kicks, PL15-40. Sim only."),
    ("adapted_chains/engine_starts/new11_w1_e48_q4_M_PL15-30_35.txt", "Adapted diag-down 2+2 chain starting PL15 e48_q4, mixed=0, PL15-38. Sim only."),
    ("adapted_chains/engine_starts/new11_w1_pat7_q0_I_PL16-30_35.txt", "Adapted diag-down 2+2 chain starting PL16 pat7_q0, mixed=0, PL16-38. Sim only."),
    ("engines/e48_q3.txt", "Standalone PL15 48b engine rest pose q3 (14 single-update starts, bottom-face trigger). Sim only."),
    ("engines/fm987_q4.txt", "Standalone PL16 45b engine rest pose q4 (6 single-update starts). Sim only."),
    ("hook_pl16/pl16-28_e48_f178_v2_L9_b224.txt", "NEW RECORD: Closed engine+9L chain+engine, 224b, PL16-28, 900gt, 4 in 15. Sim only."),
    ("hook_pl16/pl16-28_e48_f178_v2_L19_b364.txt", "Lengthened closed engine+19L chain+engine, 364b, PL16-28, 900gt, 4 in 15. Sim only."),
    ("hook_pl16/r0_L19_starts_e48_q3_I.txt", "Closed PL16-28 machine starting resting PL15 e48_q3 from middle chain (0 kicks, 0 adapters). Sim only."),
    ("hook_pl17/pl17-28_pat7_f124_v2m_L12_b271.txt", "Closed engine+12L chain+engine, 271b, PL17-28, 900gt, 4 in 15. Sim only."),
    ("hook_pl17/pl17_exact_diet_e48m_f122_fm987m_L10_b239.txt", "Zero-transient closed engine+10L chain+engine, 239b, PL17#, 900gt, 4 in 15. Sim only."),
    ("hook_2plus2/closed_new13_N10_e48_fm987_PL22.txt", "First closed flat 2+2 engine+10L chain+engine, 216b, PL22-38, 900gt, 4 in 15. Sim only."),
    ("hook_pl16_allN/pl16-28_e48_f178_fm987sw_L4_b154.txt", "Smallest closed PL16-28 engine+4L chain+engine, 154b, 900gt, 4 in 15. Sim only."),
    ("hook_pl16_allN/pl16-28_e48_f178_fm987sw_L14_b294.txt", "Closed PL16-28 engine+14L chain+engine, 294b, 900gt, 4 in 15. Sim only."),
    ("hook_pl15/front_pl15_e48_h0.txt", "First PL15-28 front hook (e48m pulling 24L 3+1 chain), 364b, 4 in 15. Sim only."),
]

for rel, desc in SHOWCASE:
    src = os.path.join(BASE, rel)
    name = os.path.splitext(os.path.basename(rel))[0]
    dst = os.path.join(OUT, name + ".litematic")
    blocks = parse_txt(src)
    write_v7_litematic(dst, blocks, name, desc)
    check = litematic.read(dst)
    assert len(check) == len(blocks), f"Mismatch {name}: {len(check)} != {len(blocks)}"
    print(f"OK {name}.litematic ({len(blocks)} blocks)")
