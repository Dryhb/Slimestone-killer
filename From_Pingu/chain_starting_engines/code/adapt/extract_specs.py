import json
from collections import defaultdict

def load_chain(path):
    blocks = {}
    for line in open(path + ".txt"):
        line = line.strip()
        if not line:
            continue
        w = line.split(" ", 3)
        blocks[(int(w[0]), int(w[1]), int(w[2]))] = w[3]
    kicks = [tuple(map(int, l.strip().split(","))) for l in open(path + ".kicks") if l.strip()]
    return blocks, kicks

def short(k):
    if k == "slime_block": return "S"
    if k == "honey_block": return "H"
    if k == "redstone_block": return "R"
    if k == "glass": return "G"
    if "terracotta" in k: return "T"
    if k.startswith("piston"):
        st = "Q" if "sticky=1" in k else "P"
        d = {"down":0,"up":1,"north":2,"south":3,"west":4,"east":5}[k.split("facing=")[1].split()[0]]
        return f"{st}{d}"
    return k

def flip_sh(k):
    return {"S": "H", "H": "S"}.get(k, k)

def glue_components(bmap):
    adj = [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)]
    seen = set()
    comps = []
    for p, k in sorted(bmap.items()):
        if p in seen or k not in ("S", "H"):
            continue
        col = k
        comp = []
        q = [p]
        seen.add(p)
        while q:
            u = q.pop()
            comp.append(u)
            for d in adj:
                v = (u[0]+d[0], u[1]+d[1], u[2]+d[2])
                if v in bmap and v not in seen and bmap[v] == col:
                    seen.add(v)
                    q.append(v)
        comps.append((col, sorted(comp)))
    return comps

def extract_exact_6(name, path, dy, is31):
    blocks, kicks = load_chain(path)
    kset = set(kicks)
    bmap = {p: short(k) for p, k in blocks.items()}
    seen = set()
    orbits = []
    for p in sorted(bmap.keys()):
        if p in seen:
            continue
        orb = []
        cur = p
        while cur in bmap:
            orb.append(cur)
            seen.add(cur)
            cur = (cur[0]+5, cur[1]+5*dy, cur[2]-9)
        orbits.append(orb)
    assert len(orbits) == 60, f"{name}: {len(orbits)}"
    tile = []
    kick_orbs = []
    for orb in orbits:
        rep = orb[0]
        ks = [kicks.index(o) for o in orb if o in kset]
        tile.append([rep[0], rep[1], rep[2], bmap[rep]])
        if ks:
            kick_orbs.append((min(ks), [rep[0], rep[1], rep[2]]))
    kick_orbs.sort()

    # Exact 5-layer anchor positions (for attaching body ballast to every layer cleanly)
    comps = glue_components(bmap)
    if len(comps) == 20:
        comps.sort(key=lambda c: min(p[0] for p in c[1]))
        anchors = []
        for i in range(5):
            col, comp = comps[i]
            anc = comp[0]
            anchors.append({"col": col, "pos": list(anc), "blocks": [list(p) for p in comp]})
        for i in range(5):
            a = anchors[i]["pos"]
            assert (a[0]+5, a[1]+5*dy, a[2]-9) == comps[i+5][1][0], f"{name} anchor mismatch {i}"
    else:
        # chain_4: each layer has two glue components sharing the same x
        by_x = defaultdict(list)
        for col, comp in comps:
            by_x[min(p[0] for p in comp)].append((col, comp))
        anchors = []
        for x in sorted(by_x.keys())[:5]:
            col = by_x[x][0][0]
            allp = sorted(p for _, c in by_x[x] for p in c)
            anchors.append({"col": col, "pos": list(allp[0]), "blocks": [list(p) for p in allp]})
        # verify shifted by (5, 5*dy, -9) matches x+5
        for i in range(5):
            a = anchors[i]["pos"]
            xs = sorted(by_x.keys())
            x5 = xs[i+5]
            all5 = sorted(p for _, c in by_x[x5] for p in c)
            assert (a[0]+5, a[1]+5*dy, a[2]-9) == all5[0], f"{name} chain4 mismatch {i}"

    # Verify exact 240/240 reconstruction!
    recon = {}
    for rep in range(4):
        for x, y, z, k in tile:
            p = (x + 5*rep, y + 5*dy*rep, z - 9*rep)
            recon[p] = flip_sh(k) if rep % 2 == 1 else k
    assert recon == bmap, f"{name} mismatch!"

    # Also build exact layer_of map using body glue proximity & verify 12 blocks/layer
    pos_list = [a["pos"] for a in anchors]
    print(f"OK {name:12s} dy={dy:+d} is31={int(is31)} tile=60 kicks={len(kick_orbs)} anchors5={pos_list}")
    return {
        "name": name,
        "dy": dy,
        "is31": is31,
        "tile": tile,
        "kicks": [ko[1] for ko in kick_orbs],
        "anchors5": anchors,
    }

def extract_new_chain(name, path, dy):
    """For 7-8 layer new_* chains, extract exact 12-block layer template (body[8] + seam[4])
    and exact rest-slot offset pattern so we can emit ANY length N (e.g., 20 or 25)."""
    blocks, kicks = load_chain(path)
    kset = set(kicks)
    bmap = {p: short(k) for p, k in blocks.items()}
    comps = glue_components(bmap)
    comps.sort(key=lambda c: min(p[0] for p in c[1]))
    # Print anchors and deltas
    ancs = [(col, comp[0]) for col, comp in comps]
    deltas = [(ancs[i+1][1][0]-ancs[i][1][0], ancs[i+1][1][1]-ancs[i][1][1], ancs[i+1][1][2]-ancs[i][1][2]) for i in range(len(ancs)-1)]
    # Find which step has dz == -1 (the rest boundary!)
    dzs = [d[2] for d in deltas]
    # Body blocks: all 8 blocks of an interior layer i (e.g., i=3) relative to anchor i
    # Seam blocks: the 4 pistons between layer i and i+1 (NOT touching i-1 or touching both i,i+1 with exact offsets)
    # Simply look at the body[3] and adjacent pistons
    col3, comp3 = comps[3]
    a3 = comp3[0]
    body_rel = []
    # glue blocks
    for p in comp3:
        rk = flip_sh(bmap[p]) if col3 == "H" else bmap[p]
        body_rel.append((p[0]-a3[0], p[1]-a3[1], p[2]-a3[2], rk))
    # adjacent non-glue non-piston (R) blocks
    adj = [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)]
    for p in comp3:
        for d in adj:
            q = (p[0]+d[0], p[1]+d[1], p[2]+d[2])
            if q in bmap and bmap[q] in ("R", "G", "T"):
                rel = (q[0]-a3[0], q[1]-a3[1], q[2]-a3[2], bmap[q])
                if rel not in body_rel:
                    body_rel.append(rel)
    body_rel.sort()
    # Find the EXACT 4 seam pistons per layer by taking ALL pistons in file and finding the 4 relative offsets
    # that appear at ALL interior layers i -> i+1!
    pistons = [(p, k) for p, k in bmap.items() if k[0] in ("P", "Q")]
    from collections import Counter
    # Match each piston to its owning layer i using rest coordinate:
    # A piston owned by layer i moves with layer i (relative to anchor[i]).
    # Check count of (p - anc[i], k) across all layers i!
    pcnt = Counter()
    for i, (col, a) in enumerate(ancs):
        for p, k in pistons:
            rel = (p[0]-a[0], p[1]-a[1], p[2]-a[2])
            if -2 <= rel[0] <= 2 and -4 <= rel[1] <= 6 and -4 <= rel[2] <= 4:
                pcnt[(rel, k)] += 1
    # Top 4 distinct offsets with highest count (appearing at almost every layer!)
    seam_cands = []
    seen_pos = set()
    for (rel, k), cnt in pcnt.most_common():
        if rel not in seen_pos and cnt >= len(ancs) - 2:
            seen_pos.add(rel)
            seam_cands.append((rel, k, cnt))
        if len(seam_cands) == 4:
            break
    # Check exact kick offsets relative to layer i anchor!
    kcnt = Counter()
    for kp in kicks:
        for i, (col, a) in enumerate(ancs):
            rel = (kp[0]-a[0], kp[1]-a[1], kp[2]-a[2])
            if any(rel == sr and bmap[kp] == sk for sr, sk, _ in seam_cands):
                kcnt[(rel, bmap[kp])] += 1
    # Reconstruct the 7-8 layer chain from (body_rel, seam_cands) and compare against original!
    recon = {}
    for i, (col, a) in enumerate(ancs):
        for rx, ry, rz, rk in body_rel:
            p = (a[0]+rx, a[1]+ry, a[2]+rz)
            recon[p] = flip_sh(rk) if col == "H" else rk
        for (rx, ry, rz), sk, _ in seam_cands:
            p = (a[0]+rx, a[1]+ry, a[2]+rz)
            if p not in recon:
                recon[p] = sk
    hits = sum(1 for p, k in bmap.items() if recon.get(p) == k)
    print(f"NEW {name:20s} dy={dy:+d} dzs={dzs} body={len(body_rel)} seam={len(seam_cands)} recon={hits}/{len(bmap)} extra={len(recon)-hits}")
    for p in sorted(bmap.keys()):
        if recon.get(p) != bmap[p]:
            print(f"  DIFF orig has {p} {bmap[p]}, recon has {recon.get(p)}")
    # Print seam and kick info
    print(f"  seam: {seam_cands}")
    print(f"  kicks rel: {dict(kcnt)}")
    # Build a 5-layer tile starting at layer 0 (rest_phase = index of dz==-1 step!)
    # Determine exact rest_phase so dz==-1 occurs once per 5 layers
    dz1_idx = [i for i, dz in enumerate(dzs) if dz == -1]
    print(f"  dz==-1 at indices: {dz1_idx}")
    # Also remember: for seam pistons that bridge layer i and i+1, if dz[i] == -1, the pistons belonging to layer i+1
    # or layer i might shift by 1 in z! We'll check exact reconstruction of 20 layers in Rust!
    return {
        "name": name,
        "dy": dy,
        "is31": False,
        "body_rel": [list(x) for x in body_rel],
        "seam_rel": [[r[0], r[1], r[2], k] for r, k, _ in seam_cands],
        "dz1_mod5": dz1_idx[0] % 5 if dz1_idx else 0,
        "anchor0": list(ancs[0][1]),
        "col0": ancs[0][0],
        "orig_deltas": deltas,
    }

out = {"exact6": [], "new4": []}
for name, path, dy, is31 in [
    ("chain_0", "From_Pingu/Chains_work/chains_started/chain_0", 0, False),
    ("chain_1", "From_Pingu/Chains_work/chains_started/chain_1", -1, False),
    ("chain_2", "From_Pingu/Chains_work/chains_started/chain_2", -1, False),
    ("chain_4", "From_Pingu/Chains_work/chains_started/chain_4", 0, True),
    ("chain_7", "From_Pingu/Chains_work/chains_started/chain_7", 0, False),
    ("chain_9", "From_Pingu/Chains_work/chains_started/chain_9", 0, False),
]:
    out["exact6"].append(extract_exact_6(name, path, dy, is31))

for name, path, dy in [
    ("new_3_diagonal_down", "From_Pingu/Chains_work/chains_joined/new_chains/new_3_diagonal_down", -1),
    ("new_11_diagonal_down", "From_Pingu/Chains_work/chains_joined/new_chains/new_11_diagonal_down", -1),
    ("new_13_straight", "From_Pingu/Chains_work/chains_joined/new_chains/new_13_straight", 0),
    ("new_15_diagonal_up", "From_Pingu/Chains_work/chains_joined/new_chains/new_15_diagonal_up", 1),
]:
    out["new4"].append(extract_new_chain(name, path, dy))

json.dump(out, open("From_Pingu/chain_starting_engines/code/adapt/specs.json", "w"), indent=2)
print("Saved specs.json!")
