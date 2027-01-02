"""loops.py OUTDIR: what sets the period.  Reads OUTDIR/deps.json."""
print("== 1. the loop of updates that really drives the engine")
import json,sys,collections
S=sys.argv[1]; d=json.load(open(S+"/deps.json")); st=d["strokes"]
T0=360
def key(s):
    x,y,z=s["at"]; k=(s["t"]-T0)//18
    return (x,y,z-k, s["id"], (s["t"]-T0)%18), k
nodes={}
for i,s in enumerate(st):
    if T0<=s["t"]<T0+18: nodes[key(s)[0]]=i
print(len(nodes),"stroke nodes per period")
pred={}; missing=0
for k,i in nodes.items():
    j=st[i]["pred"]
    if j is None: missing+=1; continue
    kj,p=key(st[j]); w=st[i]["t"]-st[j]["t"]
    if kj not in nodes: missing+=1; continue
    pred[k]=(kj,w)
print("missing",missing, collections.Counter(w for _,w in pred.values()))
# cycles of the predecessor graph
seen={}; cycles=[]
for k in nodes:
    path=[]; c=k
    while c in pred and c not in seen:
        seen[c]=k; path.append(c); c=pred[c][0]
    if c in seen and seen[c]==k: cycles.append(path[path.index(c):])
print("cycles",len(cycles))
def name(k):
    x,y,z,i,ph=k; s=st[nodes[k]]
    pn=("sticky" if s["sticky"] else "piston")
    return f'{ph:2} {pn} ({x},{y},{z-T0//18}) {"DUNSWE"[s["dir"]]} {"push" if i==0 else "retract"}'
for c in cycles:
    c=c[::-1]
    tot=sum(pred[k][1] for k in c)
    print("cycle: strokes",len(c),"delay",tot,"gt =",tot//18,"periods, landing edges",sum(pred[k][1]==3 for k in c))
    i=c.index(min(c,key=lambda k:k[4])); c=c[i:]+c[:i]
    for k in c: print("   ",name(k),f"  (+{pred[k][1]} gt, {st[nodes[k]]['cause']['kind']} {st[nodes[k]]['cause'].get('what','')})")
# how many strokes hang from each cycle
on={k:n for n,c in enumerate(cycles) for k in c}
cnt=collections.Counter()
for k in nodes:
    c=k
    while c in pred and c not in on: c=pred[c][0]
    cnt[on.get(c)]+=1
print("strokes driven by each cycle",dict(cnt))

print("\n== 2. physical waits only, wiring left free")
# max cycle ratio over the physical dependencies only (trigger wiring left free)
import json,sys,collections
S=sys.argv[1]; d=json.load(open(S+"/deps.json")); st=d["strokes"]; T0=360
def key(s):
    x,y,z=s["at"]; k=(s["t"]-T0)//18
    return (x,y,z-k,s["id"],(s["t"]-T0)%18),k
nodes={}
for i,s in enumerate(st):
    if T0<=s["t"]<T0+18: nodes[key(s)[0]]=i
E=[]
for v,i in nodes.items():
    for j,w,why in st[i]["deps"]:
        ku,k=key(st[j])
        if ku in nodes: E.append((ku,v,w,-k,why,st[i]["t"]-st[j]["t"]))
        else: print("missing dep",why)
bad=[e for e in E if e[5]<e[2]]
print(len(nodes),"nodes",len(E),"edges; violated in the real run:",len(bad),collections.Counter(e[4] for e in bad))
def positive(P,drop=()):
    dist={v:0 for v in nodes}; par={}
    for it in range(len(nodes)+1):
        ch=None
        for e in E:
            u,v,w,k=e[:4]
            if e[4] in drop: continue
            c=dist[u]+w-P*k
            if c>dist[v]+1e-9: dist[v]=c; par[v]=e; ch=v
        if ch is None: return None
    x=ch
    for _ in range(len(nodes)): x=par[x][0]
    cyc=[]; y=x
    while True:
        e=par[y]; cyc.append(e); y=e[0]
        if y==x: return cyc[::-1]
def name(k):
    x,y,z,i,ph=k; s=st[nodes[k]]
    return f'{ph:2} {"sticky" if s["sticky"] else "piston"} ({x},{y},{z-T0//18}) {"DUNSWE"[s["dir"]]} {"push" if i==0 else "retract"}'
def maxratio(drop=()):
    best=None
    for P in range(60,0,-1):
        c=positive(P-0.5,drop)
        if c: return c
def above(Es,T):
    global E
    keep=E; E=Es; r=positive(T+0.5); E=keep; return r
base=list(E)
print("any loop above 18:",bool(above(base,18)),"| any loop above 17:",bool(above(base,17)))
def show(c): return "  ".join(f'{name(e[0])} -[{e[4]} +{e[2]}]->' for e in c)
for n,e in enumerate(base):
    if e[2]==3:
        Es=base[:n]+[(e[0],e[1],0)+e[3:]]+base[n+1:]
        if not above(Es,17): print("ONE wait removed, worst loop <=",15 if not above(Es,15) else 17,":",name(e[0]),"--",e[4],"->",name(e[1]))
N=list(nodes); ix={k:i for i,k in enumerate(N)}; n=len(N); NEG=-10**9
def fw(P):
    L=[[NEG]*n for _ in range(n)]
    for u,v,w,k,*_ in E: L[ix[u]][ix[v]]=max(L[ix[u]][ix[v]],w-P*k)
    for m in range(n):
        Lm=L[m]
        for i in range(n):
            a=L[i][m]
            if a>NEG:
                Li=L[i]
                for j in range(n):
                    if a+Lm[j]>Li[j]: Li[j]=a+Lm[j]
    return [L[i][i] for i in range(n)]
sl=[-v if v>NEG else None for v in fw(18)]
print("slack below 18 gt of the slowest loop through each stroke:",sorted(collections.Counter(sl).items(),key=lambda x:(x[0] is None,x[0] or 0)))
print("strokes with no slack:")
for i,k in enumerate(N):
    if sl[i]==0: print("  ",name(k))
W=[st[nodes[k]] for k in N]
print("push line lengths:",sorted(collections.Counter(len(s["carried"]) for s in W if s["id"]==0).items()))
ex={(tuple(s["at"]),s["t"]) for s in W if s["id"]==0}
z=sum(1 for s in W if s["id"]==1 and (tuple(s["at"]),s["t"]) in ex)
print("pistons extending per period",sum(s["id"]==0 for s in W),"of them retract in the same tick",z)
print("sticky extends",sum(s["id"]==0 and s["sticky"] for s in W),"plain",sum(s["id"]==0 and not s["sticky"] for s in W))
print("forced landings",sum("forced" in s for s in W))

print("\nstrokes per beat (gt within the period):",sorted(collections.Counter(k[4] for k in nodes).items()))
print("triggered by a stroke starting (0 gt) / by a landing (3 gt):",
      sum(st[i]["cause"]["kind"]=="stroke" for i in nodes.values()), "/", sum(st[i]["cause"]["kind"]=="land" for i in nodes.values()))
