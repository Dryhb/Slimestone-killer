#!/usr/bin/env python3
"""Build and functionally round-trip verify all showcase Version 7 .litematic files."""
import json, os, subprocess, sys, tempfile, time

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "py"))
import nbt, litematic

BASE = os.path.join(ROOT, "From_Pingu", "chain_starting_engines")
OUT = os.path.join(BASE, "showcase")
TR = os.path.join(ROOT, "From_Pingu", "Chains_work_code", "chains_joined_restart", "join", "C", "huge", "target", "release", "tr")
FLY = os.path.join(ROOT, "target", "release", "fly")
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

def parse_kicks(path):
    kicks = []
    with open(path) as f:
        for tok in f.read().split():
            x, y, z = (int(v) for v in tok.split(","))
            kicks.append((x, y, z))
    return kicks

def write_v7_litematic(path, norm_blocks, name, desc):
    sx = max(b[0] for b in norm_blocks) + 1
    sy = max(b[1] for b in norm_blocks) + 1
    sz = max(b[2] for b in norm_blocks) + 1
    key = lambda n, p: (n, tuple(sorted(p.items())))
    pal = [("air", ())]
    idx = {pal[0]: 0}
    arr = [0] * (sx * sy * sz)
    for x, y, z, n, p in norm_blocks:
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
        "TotalBlocks": (nbt.INT, len(norm_blocks)),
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

def litematic_to_txt_lines(litematic_path):
    blocks = litematic.read(litematic_path)
    lines = []
    for x, y, z, name, props in blocks:
        if name in ("piston", "sticky_piston"):
            sticky = 1 if name == "sticky_piston" else 0
            face = props["facing"]
            ext = 1 if props.get("extended") == "true" else 0
            lines.append(f"{x} {y} {z} piston sticky={sticky} facing={face} extended={ext}")
        elif "glazed_terracotta" in name:
            face = props.get("facing", "north")
            lines.append(f"{x} {y} {z} {name} facing={face}")
        else:
            lines.append(f"{x} {y} {z} {name}")
    return blocks, lines

# (out_name, src_rel_txt, pl_label, test_pl, mode, start_info, desc)
# mode: ("closed", ticks) | ("open", ticks, min_fast_blocks) | ("update", (ux,uy,uz))
ITEMS = [
    # 01: Standalone 1-update engines
    ("01_engine_PL15_under_start", "engines/e48_q3.txt", "PL15+", 15, ("update", (3, 0, 1)), "update piston at (3,0,1)", "PL15 engine (48b), starts from 1 block update underneath."),
    ("02_engine_PL15_side_start", "engines/e48_q4.txt", "PL15+", 15, ("update", (0, 1, 2)), "update piston at (0,1,2)", "PL15 engine (48b), starts from 1 block update on side."),
    ("03_engine_PL16_45b_side_start", "engines/fm987_q4.txt", "PL16+", 16, ("update", (4, 3, 2)), "update piston at (4,3,2)", "Lightest PL16 engine (45b), starts from 1 block update on side."),
    ("04_engine_PL16_side_top_start", "engines/pat7_q0.txt", "PL16+", 16, ("update", (4, 3, 2)), "update piston at (4,3,2)", "PL16 engine (46b), starts from 1 block update on side or top."),
    ("05_engine_PL16_front_start", "engines/pat7_q2.txt", "PL16+", 16, ("update", (2, 2, 4)), "update piston at (2,2,4)", "PL16 engine (46b), starts from 1 block update on front face."),

    # 02: New PL16-28 closed records & lengths
    ("06_closed_N04_PL16-28_154b", "hook_pl16_allN/pl16-28_e48_f178_fm987sw_L4_b154.txt", "PL16-28", 16, ("closed", 180), ".kicks", "Smallest PL16-28 closed engine + 4L chain + engine (154b)."),
    ("07_closed_N09_PL16-28_224b", "hook_pl16/pl16-28_e48_f178_v2_L9_b224.txt", "PL16-28", 16, ("closed", 180), ".kicks", "Closed engine + 9L chain + engine at PL16-28 (224b)."),
    ("08_closed_N14_PL16-28_294b", "hook_pl16_allN/pl16-28_e48_f178_fm987sw_L14_b294.txt", "PL16-28", 16, ("closed", 180), ".kicks", "Closed engine + 14L chain + engine at PL16-28 (294b)."),
    ("09_closed_N19_PL16-28_364b", "hook_pl16/pl16-28_e48_f178_v2_L19_b364.txt", "PL16-28", 16, ("closed", 180), ".kicks", "Closed engine + 19L chain + engine at PL16-28 (364b)."),
    ("10_closed_N19_starts_PL15_engine_PL16-28", "hook_pl16/r0_L19_starts_e48_q3_I.txt", "PL16-28", 16, ("closed", 180), ".kicks (host only)", "Closed PL16-28 machine starting a resting PL15 engine from its middle chain (0 adapters, 0 engine kicks)."),

    # 03: New PL17 records
    ("11_closed_N10_PL17#_239b", "hook_pl17/pl17_exact_diet_e48m_f122_fm987m_L10_b239.txt", "PL17#", 17, ("closed", 180), ".kicks", "Zero-transient closed engine + 10L chain + engine at PL17# (239b)."),
    ("12_closed_N12_PL17-28_271b", "hook_pl17/pl17-28_pat7_f124_v2m_L12_b271.txt", "PL17-28", 17, ("closed", 180), ".kicks", "Closed engine + 12L chain + engine at PL17-28 (271b)."),
    ("13_closed_N22_starts_PL15_engine_PL17-26", "hook_pl17/r5_L22_starts_e48_q3_I.txt", "PL17-26", 17, ("closed", 180), ".kicks (host only)", "Closed PL17-26 machine starting a resting PL15 engine from its middle chain (0 adapters, 0 engine kicks)."),

    # 04: PL15-28 front hook
    ("14_front_hook_PL15-28_364b", "hook_pl15/front_pl15_e48_h0.txt", "PL15-28", 15, ("open", 150, 150), ".kicks", "PL15 engine pulling a 24L 3+1 chain at PL15-28."),

    # 05: Closed PL18-24 chain-starts-engine showcase (cascades, towers, sweep-by, 1-block adapters)
    ("15_closed_starts_1_engine_PL18-24_259b", "chain_starts_engine/chain_tracted_N09_starts_e48q3_259b_PL18.txt", "PL18-24", 18, ("closed", 180), ".kicks (host only)", "Smallest PL18-24 closed machine starting 1 resting PL15 engine (259b)."),
    ("16_closed_sweep40_starts_engine_PL18-24", "chain_starts_engine/chain_tracted_N14_sweep40_starts_e48q3_319b_PL18.txt", "PL18-24", 18, ("open", 240, 271), ".kicks (host only)", "Resting PL15 engine placed 40 blocks ahead; triggered cleanly when passing machine arrives at t=151."),
    ("17_closed_starts_3_engines_cascade_PL18-24", "chain_starts_engine/chain_tracted_N19_starts_3x_e48q3_stagger_475b_PL18.txt", "PL18-24", 18, ("open", 180, 331), ".kicks (host only)", "Sequential 3-engine cascade started along the middle chain at t=7, 22, 37."),
    ("18_closed_starts_5_engine_tower_PL18-24", "chain_starts_engine/chain_tracted_N14_tower_5x_e48q3_511b_PL18.txt", "PL18-24", 18, ("closed", 180), ".kicks (host only)", "5-high vertical engine-to-engine tower started from a passing chain below (511b)."),
    ("19_closed_cross_family_cascade_PL18-24", "chain_starts_engine/chain_tracted_N14_e48q3_fm987q4_364b_PL18.txt", "PL18-24", 18, ("closed", 180), ".kicks (host only)", "Chain starts a PL15 engine which in turn starts a 45b PL16 engine with 0 adapters."),
    ("20_closed_1b_terra_adapter_45b_engine_PL18-24", "chain_starts_engine/chain_tracted_N14_1b_terra_fm987q4_317b_PL18.txt", "PL18-24", 18, ("closed", 180), ".kicks (host only)", "1 terracotta riding block directly starts a side-mounted 45b PL16 engine."),
    ("21_closed_1b_rs_adapter_46b_engine_PL18-24", "chain_starts_engine/chain_tracted_N14_1b_rs_pat7q0_318b_PL18.txt", "PL18-24", 18, ("closed", 180), ".kicks (host only)", "1 redstone riding block directly starts a side-mounted 46b PL16 engine."),

    # 06: Open chains launching engines at PL15-20 & PL16-25
    ("22_open_chain_launches_PL15_engine_PL15-20", "chain_starts_engine/chain_yours_escape_e48q3_288b_PL15.txt", "PL15-20", 15, ("open", 180, 48), ".kicks (chain only)", "Open diagonal 3+1 chain launches a resting PL15 engine into free flight."),
    ("23_open_chain_launches_3_engine_tower_PL15-20", "chain_starts_engine/chain_yours_escape_tower_3x_e48q3_384b_PL15.txt", "PL15-20", 15, ("open", 180, 144), ".kicks (chain only)", "Open diagonal 3+1 chain launches a 3-high vertical tower of PL15 engines into free flight."),
    ("24_pulled_chain_starts_engine_PL16-25", "chain_starts_engine/pulls24c_chain_starts_e48q3_387b_PL16.txt", "PL16-25", 16, ("open", 180, 93), ".kicks (host only)", "Engine-pulled 24L chain starts a resting PL15 engine purely from chain layer 5."),

    # 07: Adapted wide-PL & exact-PL chains (from PL12#)
    ("25_adapted_flat_2plus2_chain_PL14-40", "adapted_chains/new_13_straight_w1_PL14-40_b13.txt", "PL14-40", 15, ("open", 60, 60), ".kicks", "Flat 2+2 chain widened with +1 block/layer (13 b/l, 25L)."),
    ("26_adapted_diag_down_2plus2_chain_PL14-38", "adapted_chains/new_11_diagonal_down_w1_PL14-38_b13.txt", "PL14-38", 15, ("open", 60, 60), ".kicks", "Diagonal-down 2+2 chain widened with +1 block/layer (13 b/l, 25L)."),
    ("27_adapted_flat_3plus1_chain_PL14-18", "adapted_chains/chain_4_w1_PL14-18_b13.txt", "PL14-18", 15, ("open", 60, 20), ".kicks", "Flat 3+1 chain widened with +1 block/layer (13 b/l, 25L)."),
    ("28_adapted_diag_up_2plus2_chain_PL15#", "adapted_chains/new_15_diagonal_up_exact_15_PL15#_b15.txt", "PL15#", 15, ("open", 60, 30), ".kicks", "Diagonal-up 2+2 chain adapted via ballast (15 b/l, 25L)."),

    # 08: Adapted chains starting stationary engines (0 adapters, 0 engine kicks)
    ("29_flat_2plus2_starts_PL15_engine_PL15-40", "adapted_chains/engine_starts/new13_w1_e48_q3_M_PL15-30_35_40.txt", "PL15-40", 15, ("open", 120, 480), ".kicks (chain only)", "Adapted flat 2+2 chain starting a resting PL15 engine with 0 adapters."),
    ("30_diag_2plus2_starts_PL15_engine_PL15-38", "adapted_chains/engine_starts/new11_w1_e48_q4_M_PL15-30_35.txt", "PL15-38", 15, ("open", 120, 480), ".kicks (chain only)", "Adapted diagonal-down 2+2 chain starting a resting PL15 engine (zero shared strokes)."),
    ("31_diag_2plus2_starts_PL16_engine_PL16-38", "adapted_chains/engine_starts/new11_w1_pat7_q0_I_PL16-30_35.txt", "PL16-38", 16, ("open", 120, 480), ".kicks (chain only)", "Adapted diagonal-down 2+2 chain starting a resting PL16 engine (zero shared strokes)."),
    ("32_diag_up_2plus2_starts_PL15_engine_PL15#", "adapted_chains/engine_starts/new15_b15_e48_q3_M_PL15#.txt", "PL15#", 15, ("open", 120, 400), ".kicks (chain only)", "Adapted diagonal-up 2+2 chain starting a resting PL15 engine (zero shared strokes)."),

    # 09: 2+2 rear hook & first closed 2+2 machines
    ("33_flat_2plus2_rear_hook_PL16-26+", "hook_2plus2/rear_new13_fm987_c0_PL16.txt", "PL16-26+", 16, ("open", 60, 45), ".kicks", "PL16 rear engine hooking a flat 2+2 chain with 0 added engine blocks."),
    ("34_closed_flat_2plus2_N10_PL22-38_216b", "hook_2plus2/closed_new13_N10_e48_fm987_PL22.txt", "PL22-38", 22, ("closed", 180), ".kicks", "First closed flat 2+2 engine + 10L chain + engine (216b)."),
    ("35_closed_diag_2plus2_N10_PL22-27_216b", "hook_2plus2/closed_new11_N10_e48_fm987_PL22.txt", "PL22-27", 22, ("closed", 180), ".kicks", "First closed diagonal-down 2+2 engine + 10L chain + engine (216b)."),
]

rows = []
with tempfile.TemporaryDirectory() as td:
    for out_name, src_rel, pl_label, test_pl, mode, start_info, desc in ITEMS:
        src_txt = os.path.join(BASE, src_rel)
        src_kicks = src_txt[:-4] + ".kicks"
        blocks = parse_txt(src_txt)
        mx = min(b[0] for b in blocks)
        my = min(b[1] for b in blocks)
        mz = min(b[2] for b in blocks)
        norm = [(x - mx, y - my, z - mz, n, p) for x, y, z, n, p in blocks]

        lit_path = os.path.join(OUT, out_name + ".litematic")
        write_v7_litematic(lit_path, norm, out_name, f"{desc} [{pl_label}, 4 in 15, sim only]")

        # Export shifted kicks if not a standalone 1-update engine
        kicks_path = None
        if mode[0] != "update":
            kicks = parse_kicks(src_kicks)
            shifted_kicks = [(x - mx, y - my, z - mz) for x, y, z in kicks]
            kicks_path = os.path.join(OUT, out_name + ".kicks")
            with open(kicks_path, "w") as f:
                for x, y, z in shifted_kicks:
                    f.write(f"{x},{y},{z}\n")

        # Round-trip functional verification directly from the written .litematic!
        rt_blocks, rt_lines = litematic_to_txt_lines(lit_path)
        assert len(rt_blocks) == len(norm), f"{out_name}: block count mismatch"
        tmp_txt = os.path.join(td, out_name + ".txt")

        if mode[0] == "update":
            ux, uy, uz = mode[1]
            sx, sy, sz = ux - mx, uy - my, uz - mz
            with open(tmp_txt, "w") as f:
                f.write("\n".join(rt_lines) + f"\nupdate {sx} {sy} {sz}\n")
            res = subprocess.run([FLY, "--limit", str(test_pl), tmp_txt], capture_output=True, text=True, check=True).stdout.strip()
            assert "Flies { period: 15, by: [0, 0, 4]" in res, f"{out_name} failed fly: {res}"
            status = f"OK ({res.split(':', 1)[1].strip()})"
            start_info = f"update ({sx},{sy},{sz})"
        else:
            with open(tmp_txt, "w") as f:
                f.write("\n".join(rt_lines) + "\n")
            ticks = mode[1]
            r = json.loads(subprocess.check_output([TR, tmp_txt, kicks_path, str(test_pl), str(ticks)]))
            n = len(r["blocks"])
            dz = [0] * n
            bad = 0
            for t, f_id, e, way, ids in r["strokes"]:
                if way == 3:
                    for i in ids:
                        dz[i] += 1
                else:
                    bad += len(ids)
            assert r["end"] == ticks, f"{out_name} failed tr: end={r['end']}"
            exp = (ticks * 4) // 15
            if mode[0] == "closed":
                assert bad == 0, f"{out_name} closed bad={bad}"
                assert min(dz) >= exp - 2 and max(dz) <= exp + 1, f"{out_name} closed dz=[{min(dz)},{max(dz)}] exp={exp}"
                status = f"OK (all {n}b dz={min(dz)}..{max(dz)} in {ticks}gt @PL{test_pl})"
            else:
                min_fast = mode[2]
                fast = sum(1 for v in dz if v >= exp - 4)
                assert fast >= min_fast, f"{out_name} open fast={fast} < {min_fast} (max={max(dz)})"
                status = f"OK ({fast}/{n}b >= {exp-4} in {ticks}gt @PL{test_pl}, open_end_bw={bad})"

        print(f"VERIFIED {out_name}.litematic ({len(norm)}b, {pl_label}) -> {status}")
        rows.append((out_name, len(norm), pl_label, start_info, desc))

with open(os.path.join(OUT, "README.md"), "w") as f:
    f.write("# Showcase Litematics (4 in 15 = 5.333 b/s)\n\n")
    f.write("All 35 Version 7 `.litematic` files below were round-trip verified directly from the `.litematic` file in the simulator (`big/jsim` / `fly`). Nothing tested in-game.\n\n")
    f.write("Matching coordinate-aligned `.kicks` files sit next to each multi-block chain schematic for simulator replay; items `01`–`05` start from a single block update.\n\n")
    f.write("| File | Blocks | PL | Start | What it shows |\n|---|---:|---|---|---|\n")
    for name, nb, pl, st, desc in rows:
        f.write(f"| `{name}.litematic` | {nb} | `{pl}` | {st} | {desc} |\n")

print(f"\nALL {len(rows)} SHOWCASE LITEMATICS EXPORTED AND ROUND-TRIP VERIFIED IN {OUT}")
