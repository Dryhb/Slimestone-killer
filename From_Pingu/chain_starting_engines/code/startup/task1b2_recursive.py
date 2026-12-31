#!/usr/bin/env python3
"""Task 1B-2: Check recursive cascade feasibility — starting stationary a2 (N=3, 144b, phase=12)
or b1 (N=4, 151b, phase=12) using 0-kick pure block updates delivered by a moving host."""
import json, subprocess

TR = "../../../Chains_work_code/chains_joined_restart/join/C/huge/target/release/tr"
A2 = "../../../Chains_work_code/chains_joined_restart/join/A/hook/closed/a2.txt"
A2K = "../../../Chains_work_code/chains_joined_restart/join/A/hook/closed/a2.kicks"
B1 = "../../../Chains_work_code/chains_joined_restart/join/A/hook/closed/b1.txt"
B1K = "../../../Chains_work_code/chains_joined_restart/join/A/hook/closed/b1.kicks"
HOST14 = "../../../Chains_work/chain_tracted/chain_tracted_N14_b1_PL18.txt"
K14 = "../../../Chains_work/chain_tracted/chain_tracted_N14_b1_PL18.kicks"

def load_state_at(txt, kicks, pl, target_t):
    raw = [l.strip() for l in open(txt) if l.strip() and not l.startswith("#")]
    r = json.loads(subprocess.run([TR, txt, kicks, str(pl), str(target_t)], capture_output=True, text=True, check=True).stdout)
    coords = [[b[0], b[1], b[2]] for b in r["blocks"]]
    STEPS = [(0,-1,0),(0,1,0),(0,0,-1),(0,0,1),(-1,0,0),(1,0,0)]
    for t, f, ev, w, ids in r["strokes"]:
        sx, sy, sz = STEPS[w]
        for i in ids:
            coords[i][0] += sx
            coords[i][1] += sy
            coords[i][2] += sz
    out = []
    for (x, y, z), l in zip(coords, raw):
        ps = l.split()
        out.append((x, y, z, " ".join(ps[3:])))
    return out

def main():
    # 1. Verify minimal 4-update start of a2 phase=12 in a clean standalone file!
    a2_p12 = load_state_at(A2, A2K, 20, 12)
    occ = {(x, y, z): a for x, y, z, a in a2_p12}
    trigs = [(4, 3, 5), (4, 6, -6), (2, 1, -3), (3, 4, -3)]
    print("=== a2 phase=12 (144b) minimal 4-update pistons & free neighbors ===")
    for p in trigs:
        x, y, z = p
        free = []
        for dn, d in [("D",(0,-1,0)),("U",(0,1,0)),("N",(0,0,-1)),("S",(0,0,1)),("W",(-1,0,0)),("E",(1,0,0))]:
            q = (x+d[0], y+d[1], z+d[2])
            if q not in occ:
                free.append((dn, q))
        print(f"  {p} {occ.get(p)} -> free neighbors: {free}")

    # 2. Quick test: does a2 phase=12 start cleanly from those 4 updates (no kicks!) at PL20..25?
    a2_path = "/tmp/a2_p12_4u.txt"
    with open(a2_path, "w") as f:
        for x, y, z, a in a2_p12:
            f.write(f"{x} {y} {z} {a}\n")
        for p in trigs:
            f.write(f"update {p[0]} {p[1]} {p[2]}\n")
    with open("/tmp/empty.kicks", "w") as f:
        pass
    for pl in (19, 20, 21, 24, 25, 26):
        r = json.loads(subprocess.run([TR, a2_path, "/tmp/empty.kicks", str(pl), "120"], capture_output=True, text=True, check=True).stdout)
        cnt = [0]*len(r["blocks"])
        for t, f2, ev, w, ids in r["strokes"]:
            if t >= 90:
                for i in ids: cnt[i] += 1
        ok = sum(1 for c in cnt if c == 8)
        print(f"  a2 phase=12 4-update PL{pl}: end={r['end']}, eq8={ok}/144")

    # 3. Check b1 phase=12 (151b, PL18!) too!
    b1_p12 = load_state_at(B1, B1K, 18, 12)
    bocc = {(x, y, z): a for x, y, z, a in b1_p12}
    print("\n=== b1 phase=12 (151b, PL18) pistons with free neighbors ===")
    # Test which pistons need update vs which are already at rest
    free_pistons = []
    for (x, y, z), a in sorted(bocc.items()):
        if not a.startswith("piston"): continue
        free = []
        for dn, d in [("D",(0,-1,0)),("U",(0,1,0)),("N",(0,0,-1)),("S",(0,0,1)),("W",(-1,0,0)),("E",(1,0,0))]:
            q = (x+d[0], y+d[1], z+d[2])
            if q not in bocc:
                free.append((dn, q))
        # Check if adjacent to a redstone block (or QC +1y!)
        has_rs = any(bocc.get((x+d[0], y+d[1], z+d[2]), "").startswith("redstone") for d in [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)])
        has_qc = any(bocc.get((x+d[0], y+1+d[1], z+d[2]), "").startswith("redstone") for d in [(1,0,0),(-1,0,0),(0,1,0),(0,0,1),(0,0,-1)])
        if has_rs or has_qc:
            free_pistons.append(((x, y, z), a.split()[1], len(free), free))
    print(f"  QC/RS-powered pistons in b1 p12: {len(free_pistons)}")
    for p, st, nf, fr in free_pistons:
        print(f"    {p} {st} free={nf}: {fr}")

    # 4. Feasibility check: can 4 stationary/moving trigger blocks hit all 4 pistons of a2 phase=12 simultaneously
    #    using ONE trigger wave (e.g. a single redstone rail / flying plane / N14 chain)?
    # Test with 4 separate poke redstone_blocks (simulating 4 approaching flying triggers) at t=0, rm@1!
    print("\n=== Test a2 phase=12 triggered by 4 flying-style 1-gt redstone pulses on FREE outer faces ===")
    pulse_candidates = [
        (5, 3, 5),   # east of (4,3,5)
        (3, 6, -6),  # west of (4,6,-6)
        (2, 0, -3),  # down of (2,1,-3)
        (3, 5, -3),  # up of (3,4,-3) — check if free!
    ]
    print("  pulse cells occupied?", [(p, p in occ) for p in pulse_candidates])
    # Try alternative free neighbor for (3,4,-3)
    for alt in [(3,4,-2),(3,4,-4),(2,4,-3),(4,4,-3),(3,5,-3),(3,3,-3)]:
        if alt not in occ:
            print("  alt free for (3,4,-3):", alt)
            pc = [pulse_candidates[0], pulse_candidates[1], pulse_candidates[2], alt]
            p_path = "/tmp/a2_4pulse.txt"
            with open(p_path, "w") as f:
                for x, y, z, a in a2_p12:
                    f.write(f"{x} {y} {z} {a}\n")
                for p in pc:
                    f.write(f"poke {p[0]} {p[1]} {p[2]} redstone_block\n")
                    f.write(f"at 1 poke {p[0]} {p[1]} {p[2]} air\n")
            r = json.loads(subprocess.run([TR, p_path, "/tmp/empty.kicks", "20", "120"], capture_output=True, text=True, check=True).stdout)
            cnt = [0]*len(r["blocks"])
            for t, f2, ev, w, ids in r["strokes"]:
                if t >= 90:
                    for i in ids: cnt[i] += 1
            print(f"    4x pulse {pc} PL20: end={r['end']}, eq8={sum(1 for c in cnt if c==8)}/144")

    # 5. Also test: can a2 phase=12 start from 4 updates delivered by 4 SEPARATE e48_q3 engines?
    #    (First check if the 4 pulse cells have clear +z/-z flight corridors!)
    print("\n=== Test flight-corridor clearance behind pulse cells (z-10..z+10) for a2 phase=12 ===")
    for label, pc in [("front (4,3,5)", (5,3,5)), ("rear (4,6,-6)", (3,6,-6)), ("chain1 (2,1,-3)", (2,0,-3)), ("chain2 (3,4,-3)", (3,5,-3))]:
        blockers_back = [(pc[0], pc[1], z, occ[(pc[0], pc[1], z)]) for z in range(pc[2]-10, pc[2]) if (pc[0], pc[1], z) in occ]
        blockers_fwd = [(pc[0], pc[1], z, occ[(pc[0], pc[1], z)]) for z in range(pc[2]+1, pc[2]+11) if (pc[0], pc[1], z) in occ]
        print(f"  {label} via {pc}: back={blockers_back} fwd={blockers_fwd}")

if __name__ == "__main__":
    main()
