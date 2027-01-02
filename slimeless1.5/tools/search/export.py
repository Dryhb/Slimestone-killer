#!/usr/bin/env python3
"""export.py OUTDIR: model.txt for opt.c.  Nodes = the strokes of one 18gt period in running order; edges = physical waits;
cargo = every glass / redstone block of the machine, where it is at the end of tick 324 (all blocks landed)."""
import json,sys
out=sys.argv[1]; d=json.load(open(out+"/deps.json")); st=d["strokes"]; F=361; SNAP=324
DIR=[(0,-1,0),(0,1,0),(0,0,-1),(0,0,1),(-1,0,0),(1,0,0)]
def key(s):
    x,y,z=s["at"]; k=(s["t"]-F)//18
    return (x,y,z-k,s["id"],(s["t"]-F)%18),k
nodes={}
for i,s in enumerate(st):
    if F<=s["t"]<F+18: nodes[key(s)[0]]=i
seq=sorted(nodes,key=lambda v:(st[nodes[v]]["t"],nodes[v])); ix={v:n for n,v in enumerate(seq)}
L=[f"{len(seq)}"]+[f"{v[0]} {v[1]} {v[2]} {v[3]} {v[4]}" for v in seq]
E=[]
G=((2,11,24,1),(1,12,24,0)); B=((2,12,22,0),(2,12,25,0))
for v in seq:
    for j,w,why in st[nodes[v]]["deps"]:
        u,k=key(st[j]); cut=1 if (u[:4],v[:4])==G and w==3 else 2 if (u[:4],v[:4])==B and w==3 else 0
        E.append(f"{ix[u]} {ix[v]} {w} {k} {cut} {int(why.startswith('power'))}")
L+= [f"{len(E)}"]+E
C=[]
for b,(name,p,props) in enumerate(d["info"]):
    if name not in("glass","redstone_block") or str(b) not in d["moves"]: continue
    if not any(F-36<=t<F for t,f,i in d["moves"][str(b)]): continue   # left behind by the starter
    p=list(p)
    for t,f,i in d["moves"][str(b)]:
        if t<=SNAP: p=[p[a]+DIR[f][a] for a in range(3)]
    q=d["info"][b][1]
    C.append(f"{p[0]} {p[1]} {p[2]} {int(name=='redstone_block')} {q[0]} {q[1]} {q[2]}")
L+=[f"{len(C)}"]+C
M=[]
for v in seq:
    i=nodes[v]; b=str(st[i]["who"])
    for t,f,j in d["moves"].get(b,[]):
        if F<=t<F+18: M.append(f"{ix[v]} {ix[key(st[j])[0]]} {f}")
L+=[f"{len(M)}"]+M
open(out+"/model.txt","w").write("\n".join(L)+"\n")
print(len(seq),"strokes",len(E),"edges",len(C),"cargo blocks")
