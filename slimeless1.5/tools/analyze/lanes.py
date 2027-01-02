"""lanes.py OUTDIR: lane picture and what passes between lanes."""
import json,sys,collections
S=sys.argv[1]; d=json.load(open(S+"/deps.json")); st=d["strokes"]
fr=[]
for l in open(S+"/frames.txt"):
    w=l.split()
    if w[0]=="T": fr.append({})
    elif w[0]=="B": fr[-1][tuple(map(int,w[1:4]))]=w[4]
def g(v):
    i,m=map(int,v.split(":")); a="dunswe"[m&7] if (m&7)<6 else "?"
    if i==20: return "g"
    if i==152: return "R"
    if i in(29,33): return ("S" if i==29 else "P")+a+("=" if m&8 else "")
    if i==34: return "h"+a
    if i==36: return "**"
    return str(i)
T=360; f=fr[T]
zs=sorted({p[2] for p in f if p[2]>=T//18})
print("frame",T,"z",zs[0],"..",zs[-1],"(relative = z-20)")
for y in (13,12,11,10):
    for x in range(4):
        cells=[(g(f[x,y,z]) if (x,y,z) in f else ".") for z in range(T//18, T//18+23)]
        print(f"lane x{x} y{y}: "+"".join(c.ljust(4) for c in cells))
# cross-lane links inside one period
L=lambda s:(s["at"][0],s["at"][1])
W=[s for s in st if T<=s["t"]<T+18]
trig=collections.Counter(); pw=collections.Counter()
for s in W:
    j=s["pred"]
    if j is not None and L(st[j])!=L(s): trig[L(st[j]),L(s),s["cause"]["kind"]]+=1
    for j,w,why in s["deps"]:
        if why.startswith("power") and L(st[j])!=L(s): pw[L(st[j]),L(s),why]+=1
def adj(a,b): return {(0,1):"side",(1,0):"side"}.get((abs(a[0]-b[0]),abs(a[1]-b[1])),f"dx{b[0]-a[0]} dy{b[1]-a[1]}")
print("trigger links across lanes:",sum(trig.values()),"of",len(W))
print("distance of trigger links:",collections.Counter(adj(a,b) for (a,b,_),n in trig.items() for _ in range(n)))
print("power links across lanes:")
for (a,b,why),n in sorted(pw.items()): print("  ",a,"->",b,why,n)
print("strokes per lane / directions:")
c=collections.Counter((L(s),"DUNSWE"[s["dir"]],"sticky" if s["sticky"] else "piston",s["id"]) for s in W)
for lane in sorted({k[0] for k in c}):
    print("  ",lane,{f"{k[2]} {k[1]} {'push' if k[3]==0 else 'retract'}":n for k,n in sorted(c.items()) if k[0]==lane})
print("non z-axis strokes (rel z = z-20):")
for s in W:
    if s["dir"] not in (2,3):
        print("   ph",s["t"]-T,"sticky" if s["sticky"] else "piston",(s["at"][0],s["at"][1],s["at"][2]-20),"DUNSWE"[s["dir"]],"push" if s["id"]==0 else "retract","moves",[d["info"][b][0] for b in s["carried"]])
