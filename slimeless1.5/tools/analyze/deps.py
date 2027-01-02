"""deps.py events.jsonl deps.json: follow every block through the trace and note what each stroke had to wait for."""
import json,sys,collections
D="../source_understood/V1_5_18gtEngineStartTimings"
ev=[json.loads(l) for l in open(sys.argv[1])]
DIR=[(0,-1,0),(0,1,0),(0,0,-1),(0,0,1),(-1,0,0),(1,0,0)]
pos={}  # position -> block identity
info=[]
for l in open(D+"/start.txt"):
    w=l.split()
    if not w or w[0][0]=="#": continue
    p=tuple(map(int,w[:3])); pos[p]=len(info); info.append((w[3],p," ".join(w[4:])))
p=(4,11,4); pos[p]=len(info); info.append(("redstone_block",p,""))
add=lambda a,d,k=1: tuple(a[i]+k*DIR[d][i] for i in range(3))
last={}; strokes=[]; moves=collections.defaultdict(list); queued={}; vac={}; lastmv={}; own={}; ownpw={}; inst={}; powers=collections.defaultdict(list)
for e in ev:
    at=tuple(e["at"])
    if e["ev"]=="queue":
        c=e["cause"]
        if c["kind"]=="land": pr=last.get(tuple(c["at"]))
        elif c["kind"]=="stroke": pr=queued.get(("fired",tuple(c["at"]),c["id"]))
        else: pr=None
        queued.setdefault((at,e["id"],e["t"]),(pr,c)); continue
    f=e["dir"]
    if e["id"]==0:
        ok=bool(e["power"]) and len(e["line"])<=12 and not any(w in("moving","head","piston+","sticky+") for _,w in e["line"])
    else: ok=not e["power"]
    if not ok: continue
    q=queued.get((at,e["id"],e["t"])) or queued.get((at,e["id"],e["t"]-1))
    i=len(strokes)
    me=pos.get(at)
    strokes.append(dict(t=e["t"],at=at,id=e["id"],dir=f,sticky=e["sticky"],pred=q[0] if q else None,cause=q[1] if q else None,who=me,carried=[]))
    queued[("fired",at,e["id"])]=i
    deps=[]   # physical needs: [earlier stroke, delay, reason]
    def landed(b,why):
        if b in lastmv: deps.append((lastmv[b],0 if inst.get(b)==lastmv[b] else 3,why+(" (forced)" if inst.get(b)==lastmv[b] else "")))
    landed(me,"own body landed")
    pw=[pos[tuple(x)] for x,_ in e["power"] if tuple(x) in pos]
    if me in own:
        j=own[me]; deps.append((j,3 if e["id"]==0 else 0,"own previous stroke"))
    own[me]=i
    if e["id"]==0:
        for b in pw[:1] if len(pw)==1 else []: landed(b,"power arrived")
        if len(pw)>1:   # any one of them is enough: take the one that arrived first
            landed(min(pw,key=lambda b: strokes[lastmv[b]]["t"] if b in lastmv else -99),"power arrived")
        ownpw[me]=pw
        if len(pw)==1: powers[pw[0]].append(i)   # the source may not leave before this stroke has fired
        cells=[tuple(x) for x,_ in e["line"]]
        for c in cells: landed(pos[c],"line block landed")
        end=add(cells[-1] if cells else at,f)
        if end in vac: deps.append((vac[end],0,"destination emptied"))
    else:
        for b in ownpw.get(me,[]):
            if b in lastmv and lastmv[b]>=strokes[deps[-1][0] if False else 0]["t"]*0: deps.append((lastmv[b],0,"power left"))
        if e["sticky"]:
            q2=add(at,f,2)
            if q2 in pos and e["pulled"][1] in ("glass","rsb","piston","sticky"): landed(pos[q2],"pulled block landed")
    strokes[i]["deps"]=deps
    if e["id"]==1 and e["sticky"] and e["pulled"][1]=="moving" and add(at,f,2) in pos:
        b=pos[add(at,f,2)]
        j=lastmv.get(b)
        if j is not None and strokes[j]["at"]==at and strokes[j]["id"]==0 and strokes[j]["t"]>e["t"]-2:
            inst[b]=i; lastmv[b]=i; strokes[i]["forced"]=b
    if e["id"]==0:
        cells=[tuple(x) for x,_ in e["line"]]
        for c in reversed(cells):
            b=pos.pop(c); n=add(c,f); pos[n]=b; last[n]=i; lastmv[b]=i; moves[b].append((e["t"],f,i)); strokes[i]["carried"].append(b)
        if cells: vac[cells[0]]=i
        for b in strokes[i]["carried"]:
            for u in powers.pop(b,[]):
                if u!=i: deps.append((u,0,"power used"))
        last[add(at,f)]=i   # head
    else:
        last[at]=i; lastmv[me]=i; vac[add(at,f)]=i
        if e["sticky"]:
            q2=add(at,f,2); w=e["pulled"][1]
            if w in("glass","rsb","piston","sticky") and q2 in pos:
                b=pos.pop(q2); n=add(at,f); pos[n]=b; last[n]=i; lastmv[b]=i; moves[b].append((e["t"],f^1,i)); strokes[i]["carried"].append(b); vac[q2]=i
                for u in powers.pop(b,[]):
                    if u!=i: deps.append((u,0,"power used"))
json.dump(dict(strokes=strokes,info=info,moves=moves,pos=[[list(k),v] for k,v in pos.items()]),open(sys.argv[2],"w"))
