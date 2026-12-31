import json, subprocess, os

TR = "From_Pingu/Chains_work_code/chains_joined_restart/join/C/huge/target/release/tr"
D = "From_Pingu/chain_starting_engines/adapted_chains/engine_starts"

lines = [l.strip() for l in open(f"{D}/manifest.txt") if l.strip()]
print(f"Verifying {len(lines)} saved chain->engine starts independently in tr...")
for line in lines:
    parts = line.split("|")
    fname, ch_lbl, eng_name, mir, pl_s, st_t, ms, nfast = parts
    txt = f"{D}/{fname}.txt"
    kicks = f"{D}/{fname}.kicks"
    layers = [l.strip().split()[3] for l in open(f"{D}/{fname}.layers") if l.strip()]
    eng_ids = [i for i, t in enumerate(layers) if t == "engine"]
    ch_ids = set(i for i, t in enumerate(layers) if t == "chain")
    eng_set = set(eng_ids)
    # Test at min PL of range
    min_pl = int(pl_s.replace("PL", "").replace("#", "").split("-")[0].split(".")[0])
    # 1. Control: engine alone (0 kicks) -> 0 strokes for 60 gt
    ctrl_lines = [l for l, t in zip(open(txt), layers) if t == "engine"]
    open("/tmp/eng_ctrl.txt", "w").writelines(ctrl_lines)
    rc = json.loads(subprocess.check_output([TR, "/tmp/eng_ctrl.txt", "-", str(min_pl), "60"]))
    assert len(rc["strokes"]) == 0, f"{fname}: control moved!"

    # 2. Full combined run at min_pl for 150 gt
    r = json.loads(subprocess.check_output([TR, txt, kicks, str(min_pl), "150"]))
    # Check any stroke mixing engine AND chain blocks!
    mixed = 0
    eng_bw = 0
    ch_bw_mid = 0
    eng_mv = {i: [0]*10 for i in eng_ids}
    mid_x = 52 if "new15" in fname else 52
    # Determine exact middle chain layer rep=11..12 via x range
    cxs = sorted(r["blocks"][i][0] for i in ch_ids)
    x_lo = cxs[int(0.62 * len(cxs))]
    x_hi = cxs[int(0.75 * len(cxs))]
    ch_mid = [i for i in ch_ids if x_lo <= r["blocks"][i][0] <= x_hi]
    ch_mv = {i: [0]*10 for i in ch_mid}
    first_eng_t = -1
    max_st_minpl = 0
    for s in r["strokes"]:
        t, pi, ext, way, ids = s
        if not ids: continue
        max_st_minpl = max(max_st_minpl, len(ids))
        has_e = any(i in eng_set for i in ids)
        has_c = any(i in ch_ids for i in ids)
        if has_e and has_c:
            mixed += 1
        if has_e and first_eng_t < 0:
            first_eng_t = t
        cyc = t // 15
        for i in ids:
            if i in eng_set:
                if way != 3: eng_bw += 1
                elif cyc < 10: eng_mv[i][cyc] += 1
            elif i in ch_mv:
                if way != 3: ch_bw_mid += 1
                elif cyc < 10: ch_mv[i][cyc] += 1
    # Count how many consecutive final cycles ALL engine blocks moved 4 times
    ok_cycs = [all(eng_mv[i][c] == 4 for i in eng_ids) for c in range(10)]
    ch_ok_cycs = [all(ch_mv[i][c] == 4 for i in ch_mid) for c in range(1, 10)]
    # Check upper PL limit (just sample max_pl and max_pl+1 if range)
    ok_str = "".join("4" if x else "." for x in ok_cycs)
    ch_str = "".join("4" if x else "." for x in ch_ok_cycs)
    # Also check how many engine blocks moved on t=0 (to distinguish true trigger-delay vs immediate t=0!)
    print(f"{fname:38s} PL{min_pl}: ctrl=0  eng_cycs={ok_str} (first@{first_eng_t:2d})  ch_mid={ch_str}  mixed={mixed}  e_bw={eng_bw}  c_bw={ch_bw_mid}  max_st={max_st_minpl}")
