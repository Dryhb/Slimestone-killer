#!/usr/bin/env python3
"""timetable.py OUTDIR none|G|B|GB [periods]: write OUTDIR/tt_X.txt and run drive on it.  Periods before 0 keep the 18gt times;
from period 0 on, every stroke runs as soon as its physical waits (deps.json) allow, without the dropped wait(s)."""
import json,sys,subprocess,os
out=sys.argv[1]; drop=sys.argv[2]; K=int(sys.argv[3]) if len(sys.argv)>3 else 12
here=os.path.dirname(os.path.abspath(__file__)); D=here+"/../../source_understood/V1_5_18gtEngineStartTimings"
d=json.load(open(out+"/deps.json")); st=d["strokes"]; T0=360; F=361   # first tick of period 0
def key(s):
    x,y,z=s["at"]; k=(s["t"]-F)//18
    return (x,y,z-k,s["id"],(s["t"]-F)%18),k
nodes={}; order={}
for i,s in enumerate(st):
    k_,k=key(s)
    if 0==k: nodes[k_]=i; order[k_]=(s["t"],i)
G=((2,11,24,1),(1,12,24,0)); B=((2,12,22,0),(2,12,25,0))
cuts=[c for c,n in ((G,"G"),(B,"B")) if n in drop]
inc={v:[] for v in nodes}
for v,i in nodes.items():
    for j,w,why in st[i]["deps"]:
        ku,k=key(st[j])
        assert ku in nodes,why
        if (ku[:4],v[:4]) in cuts and w==3: w=0
        inc[v].append((ku,k,w))
seq=sorted(nodes,key=lambda v:order[v])
t={}
PRE=2
for k in range(-PRE,K):
    for v in seq:
        if k<0 or drop=="asis": t[v,k]=F+18*k+v[4]
        else:
            c=[(t[u,k+ko] if k+ko>=-PRE else F+18*(k+ko)+u[4])+w for u,ko,w in inc[v]]
            t[v,k]=max(c) if c else F+15*k+v[4]
ev=sorted((t[v,k],k,order[v],v) for v in nodes for k in range(-PRE,K))
open(out+f"/tt_{drop}.txt","w").write("".join(f"{tt} {v[0]} {v[1]} {v[2]+k} {v[3]}\n" for tt,k,_,v in ev))
ends=[max(t[v,k] for v in nodes) for k in range(K)]
print("period lengths:",*[b-a for a,b in zip(ends,ends[1:])])
start=F-18*PRE; stop=max(ends)+12
r=subprocess.run([out+"/drive",D+"/start.txt",D+"/push.txt",out+f"/tt_{drop}.txt",str(start),str(stop)],capture_output=True,text=True)
lines=r.stdout.splitlines(); print("\n".join(l for l in lines if l[0] not in "BL"))
open(out+f"/links_{drop}.txt","w").write("\n".join(l for l in lines if l[0]=="L"))
open(out+f"/final_{drop}.txt","w").write("\n".join(l for l in lines if l[0]=="B"))
