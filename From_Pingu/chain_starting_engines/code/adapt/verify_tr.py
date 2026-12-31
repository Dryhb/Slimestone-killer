import json, subprocess, os

TR = "From_Pingu/Chains_work_code/chains_joined_restart/join/C/huge/target/release/tr"
D = "From_Pingu/chain_starting_engines/adapted_chains"

checks = [
    ("chain_0_exact_15_PL15#_b15", 15, [14, 15, 16]),
    ("chain_0_exact_16_PL16#_b16", 16, [15, 16, 17]),
    ("chain_1_w1_PL14-23_b13", 13, [13, 14, 15, 16, 23, 24]),
    ("chain_1_w2_PL15-25_b14", 14, [14, 15, 16, 25, 26]),
    ("chain_1_wide_15_PL15-26_b14", 14, [14, 15, 16, 26, 27]),
    ("chain_2_w1_PL14-27_b13", 13, [13, 14, 15, 16, 27, 28]),
    ("chain_2_w2_PL15-29_b14", 14, [14, 15, 16, 29, 30]),
    ("chain_4_w1_PL14-18_b13", 13, [13, 14, 15, 16, 18, 19]),
    ("chain_4_w2_PL15-20_b14", 14, [14, 15, 16, 20, 21]),
    ("chain_4_wide_16_PL16-23_b15", 15, [15, 16, 23, 24]),
    ("chain_7_exact_15_PL15#_b15", 15, [14, 15, 16]),
    ("chain_7_exact_16_PL16#_b16", 16, [15, 16, 17]),
    ("chain_9_exact_15_PL15#_b15", 15, [14, 15, 16]),
    ("chain_9_exact_16_PL16#_b16", 16, [15, 16, 17]),
    ("new_3_diagonal_down_w1_PL13-26_b13", 13, [12, 13, 14, 15, 16, 26, 27]),
    ("new_3_diagonal_down_w2_PL14-28_b14", 14, [13, 14, 15, 16, 28, 29]),
    ("new_11_diagonal_down_w1_PL14-38_b13", 13, [13, 14, 15, 16, 38, 39]),
    ("new_11_diagonal_down_w2_PL15-41_b14", 14, [14, 15, 16, 41, 42]),
    ("new_11_diagonal_down_exact_16_PL16-30_35_40_50_b15", 15, [15, 16, 40, 50, 55]),
    ("new_13_straight_w1_PL14-40_b13", 13, [13, 14, 15, 16, 40, 41]),
    ("new_13_straight_w2_PL15-43_b14", 14, [14, 15, 16, 43, 44]),
    ("new_15_diagonal_up_exact_15_PL15#_b15", 15, [14, 15, 16]),
    ("new_15_diagonal_up_exact_16_PL16#_b16", 16, [15, 16, 17]),
]

for name, bpl, pls in checks:
    p = f"{D}/{name}"
    if not os.path.exists(p + ".txt"):
        print("MISSING", name)
        continue
    nb = sum(1 for l in open(p + ".txt") if l.strip())
    parts = []
    for pl in pls:
        r = json.loads(subprocess.check_output([TR, p + ".txt", p + ".kicks", str(pl), "30"]))
        xs = sorted(set(b[0] for b in r["blocks"]))
        mx = xs[len(xs) // 2]
        ids = [i for i, b in enumerate(r["blocks"]) if mx - 1 <= b[0] <= mx + 1]
        mv = {i: 0 for i in ids}
        bw = 0
        for s in r["strokes"]:
            for bid in s[4]:
                if bid in mv:
                    if s[3] != 3:
                        bw += 1
                    elif 15 <= s[0] < 30:
                        mv[bid] += 1
        good = sum(1 for i in ids if mv[i] == 4)
        ok = (good == len(ids) and bw == 0)
        tag = "OK" if ok else f"{good}/{len(ids)}bw{bw}"
        parts.append(f"{pl}:{tag}")
    print(f"{name:52s} ({nb:3d} blk, {bpl} b/l): " + "  ".join(parts))
