#!/usr/bin/env python3
"""Task 1B-3: Search 1-block adapters (redstone/terra/glass/slime) letting N14 directly start fm987_q4/v2_q4/pat7_q0."""
import json, subprocess

TR = "../../../Chains_work_code/chains_joined_restart/join/C/huge/target/release/tr"
HOST = "../../../Chains_work/chain_tracted/chain_tracted_N14_b1_PL18.txt"
KICKS = "../../../Chains_work/chain_tracted/chain_tracted_N14_b1_PL18.kicks"
E = "../../engines"

def load(p):
    return [l.strip() for l in open(p) if l.strip() and not l.startswith("#")]

def sym(lines, mx):
    em = max(int(l.split()[0]) for l in lines)
    SWAP = {"east": "west", "west": "east"}
    out = []
    for l in lines:
        ps = l.split()
        x, y, z = (em - int(ps[0]) if mx else int(ps[0])), int(ps[1]), int(ps[2])
        rest = ["facing=" + SWAP.get(t.split("=")[1], t.split("=")[1]) if t.startswith("facing=") else t for t in ps[3:]]
        out.append((x, y, z, " ".join(rest)))
    return out

def main():
    host = load(HOST)
    h_occ = {(int(l.split()[0]), int(l.split()[1]), int(l.split()[2])) for l in host}
    host_glue = [
        (int(l.split()[0]), int(l.split()[1]), int(l.split()[2]), l.split()[3])
        for l in host
        if l.split()[3] in ("slime_block", "honey_block") and 6 <= int(l.split()[1]) <= 12
    ]
    print(f"Host glue blocks in y=6..12: {len(host_glue)}")

    # Quick pre-filter: which 1-block redstone/terra/glass adapters on host_glue keep N14 flying cleanly?
    valid_adapters = []
    for gx, gy, gz, ga in host_glue:
        for ad in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0)]:
            ax, ay, az = gx + ad[0], gy + ad[1], gz + ad[2]
            if (ax, ay, az) in h_occ:
                continue
            # Also check if adapter doesn't stick to a second chain layer (quick check via tr)
            for btype in ("redstone_block", "cyan_glazed_terracotta facing=north"):
                path = "/tmp/ad_pre.txt"
                with open(path, "w") as f:
                    for l in host:
                        f.write(l + "\n")
                    f.write(f"{ax} {ay} {az} {btype}\n")
                r = json.loads(subprocess.run([TR, path, KICKS, "18", "120"], capture_output=True, text=True, check=True).stdout)
                if r["end"] < 120:
                    continue
                cnt = [0] * len(r["blocks"])
                for t, f2, ev, w, ids in r["strokes"]:
                    if t >= 90:
                        for i in ids:
                            cnt[i] += 1
                if all(c == 8 for c in cnt):
                    valid_adapters.append((ax, ay, az, btype, (gx, gy, gz, ga)))
                    if btype == "redstone_block":
                        print(f"  valid riding redstone: ({ax},{ay},{az}) on {ga} ({gx},{gy},{gz})")
                    break
    print(f"Total valid riding 1-block adapters on y=6..12: {len(valid_adapters)}")

    # Now test attaching fm987_q4, v2_q4, pat7_q0 directly next to each valid adapter!
    # Also test placing adapter 2 blocks out on a redstone_block? No, 1-block only!
    hits = []
    for ename, trig_base in [("fm987_q4", (4, 3, 2)), ("v2_q4", (4, 3, 2)), ("pat7_q0", (4, 3, 2))]:
        eb_raw = load(f"{E}/{ename}.txt")
        em = max(int(l.split()[0]) for l in eb_raw)
        for mx in (False, True):
            eb = sym(eb_raw, mx)
            trig = (em - trig_base[0], trig_base[1], trig_base[2]) if mx else trig_base
            found = False
            for ax, ay, az, btype, glue in valid_adapters:
                for td in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)]:
                    for dz in (0, 1, 2, 4):
                        tp = (ax + td[0], ay + td[1], az + td[2] + dz)
                        off = (tp[0] - trig[0], tp[1] - trig[1], tp[2] - trig[2])
                        if any((x + off[0], y + off[1], z + off[2]) in h_occ or (x + off[0], y + off[1], z + off[2]) == (ax, ay, az) for x, y, z, _ in eb):
                            continue
                        path = "/tmp/ad_test.txt"
                        with open(path, "w") as f:
                            for l in host:
                                f.write(l + "\n")
                            f.write(f"{ax} {ay} {az} {btype}\n")
                            for x, y, z, a in eb:
                                f.write(f"{x + off[0]} {y + off[1]} {z + off[2]} {a}\n")
                        r = json.loads(subprocess.run([TR, path, KICKS, "18", "120"], capture_output=True, text=True, check=True).stdout)
                        if r["end"] < 120:
                            continue
                        cnt = [0] * len(r["blocks"])
                        first_mv = -1
                        for t, f2, ev, w, ids in r["strokes"]:
                            for i in ids:
                                if i >= 272 and first_mv < 0:
                                    first_mv = t
                            if t >= 90:
                                for i in ids:
                                    cnt[i] += 1
                        if all(c == 8 for c in cnt):
                            nb = len(r["blocks"])
                            print(f"HIT 1B-3: {ename} mx={mx} off={off} adapter=({ax},{ay},{az},{btype}) on {glue} first_mv={first_mv} tot={nb}b!")
                            hits.append((ename, mx, off, (ax, ay, az, btype), first_mv, nb))
                            found = True
                            break
                    if found:
                        break
                if found:
                    break
    print(f"Total 1B-3 hits: {len(hits)}")

if __name__ == "__main__":
    main()
