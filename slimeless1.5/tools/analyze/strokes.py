"""strokes.py OUTDIR: one line for every stroke of one period.  Fixed to the 18gt engine (start tick 360, period 18)."""
import json, sys, collections
S = sys.argv[1]
d = json.load(open(S + "/deps.json")); st = d["strokes"]
ev = [json.loads(l) for l in open(S + "/events.jsonl")]
T0, P = 360, 18
NAME = {"glass": "g", "redstone_block": "R", "piston": "P", "sticky_piston": "S"}
def key(s):
    x, y, z = s["at"]; k = (s["t"] - T0) // P
    return (x, y, z - k, s["id"], (s["t"] - T0) % P), k
nodes = {}
for i, s in enumerate(st):
    if T0 <= s["t"] < T0 + P: nodes[key(s)[0]] = i
N = list(nodes); ix = {k: i for i, k in enumerate(N)}; n = len(N); NEG = -10**9
# slack: how far the slowest loop of physical waits through the stroke stays below 18 gt
L = [[NEG] * n for _ in range(n)]
for v, i in nodes.items():
    for j, w, why in st[i]["deps"]:
        u, k = key(st[j]); a, b = ix[u], ix[v]
        L[a][b] = max(L[a][b], w + P * k)          # k <= 0: periods back
for m in range(n):
    Lm = L[m]
    for i in range(n):
        a = L[i][m]
        if a > NEG:
            Li = L[i]
            for j in range(n):
                if a + Lm[j] > Li[j]: Li[j] = a + Lm[j]
def rel(p): return "(%d,%d,%d)" % (p[0], p[1], p[2] - T0 // P)
fires = {}
for e in ev:
    if e["ev"] == "fire": fires.setdefault((e["t"], tuple(e["at"]), e["id"]), e)
total = sum(1 for e in ev if e["ev"] == "fire" and T0 <= e["t"] < T0 + P)
print("# Every stroke of one period of the 18gt engine, in the order it happens inside each beat.")
print("# beat = gt in the period | line = blocks pushed, nearest first (g glass, R redstone, P piston, S sticky)")
print("# power = redstone blocks that power it (side / qc) | set off by = the stroke or landing whose update fired it")
print("# slack = gt to spare below 18 (0 = on the clock, - = on no loop)")
print("# %d piston events fire in the period, %d do something" % (total, len(N)))
print("beat | piston | pos | way | action | line | pulls | power | set off by | slack")
for k, i in sorted(nodes.items(), key=lambda kv: (kv[0][4], kv[1])):
    s = st[i]; e = fires[(s["t"], tuple(s["at"]), s["id"])]; c = s["cause"]
    way = ["down", "up", "north", "south", "west", "east"][s["dir"]]
    moved = "".join(NAME.get(d["info"][b][0], "?") for b in reversed(s["carried"]))
    act = "push" if s["id"] == 0 else "retract"
    pw = " ".join(rel(p) + " " + kind for p, kind in e["power"]) if s["id"] == 0 else ""
    by = ("landing of %s at %s" % (c.get("what"), rel(c["at"]))) if c["kind"] == "land" else \
         ("%s of %s" % ("push" if c["id"] == 0 else "retraction", rel(c["at"])))
    sl = L[ix[k]][ix[k]]
    print(" | ".join([str(k[4]), "sticky" if s["sticky"] else "plain", rel(s["at"]), way, act,
                      moved if s["id"] == 0 else "", moved if s["id"] == 1 else "", pw, by, "-" if sl <= NEG else str(-sl)]))
