from h18 import *
import time
def cands(MB,MF,rng=5):
    for s in ('same','mz'):
        b0=armB3(tf(s,0,0,0)); s0=[p for p,v in b0.items() if v[2:]==(18,'s')][0]
        for dx in range(-rng+1,rng):
            for y in range(F-7,F+9):
                for z in range(18-F-8,18-F+9):
                    o=(dx,y-s0[1],z-s0[2]); b={add(p,o):v for p,v in b0.items()}
                    if set(b)&set(trunkful): continue
                    sl=add(s0,o); S19=[p for p,v in b.items() if v[1:]==('B',19,'body') and v[0]=='H']
                    tc=[(35,22,-1),(35,21,0)]; dB=min(sum(abs(a-c) for a,c in zip(p,t)) for p in S19 for t in tc)
                    if dB>MB: continue
                    sc=(sl[0]+1,sl[1],sl[2]); up=add(sc,(0,1,0)); g1=[add(sc,t) for t in SIDE]
                    if min(sum(abs(a-c) for a,c in zip(p,t)) for p in FS for t in g1)>MF: continue
                    yield s,o,b,S19,tc,g1,{add(sc,t) for t in SIDE}|{add(up,t) for t in SIDE if t!=(0,-1,0)}
def designs(MB,MF):
    for s,o,b,S19,tc,g1,rr in cands(MB,MF):
        s18=[p for p,v in b.items() if v[2:]==(18,'s')][0]; occ=set(b)|set(trunkful)|{(s18[0]+i,s18[1],s18[2]) for i in range(1,5)}; fx=set(); bx=set()
        if any(t in S19 for t in tc): bx.add(())
        for t in tc:
            if t not in occ: bx|={tuple(sorted(set(e)|{t})) for e in connect([(t,True)],S19,occ,MB-1)}
        for c1 in ([None] if any(c in FS for c in g1) else [c for c in g1 if c not in occ]):
            for r in ([None] if any(c in FR for c in rr) else [c for c in sorted(rr) if c not in occ and c!=c1]):
                need=[(c,g) for c,g in ((c1,True),(r,False)) if c]
                for e in connect(need,FS,occ,MF-len(need)): fx.add((tuple(sorted(set(e)|({c1} if c1 else set()))),r))
        for e in bx:
            for g,r in fx:
                if set(e)&(set(g)|{r}): continue
                yield (s,o,e,g,r),b
def build2(j,b=None):
    s,o,e,g,r=j
    if b is None: b={add(p,o):v for p,v in armB3(tf(s,0,0,0)).items()}
    d={**trunkful,**b}
    for p in e: d[p]=('H','B',19,'x')
    for p in g: d[p]=('S','A',F,'br')
    if r: d[r]=('R','A',F,'br')
    return d
if __name__=='__main__':
    LIM,MB,MF=int(sys.argv[1]),int(sys.argv[2]),int(sys.argv[3]); t0=time.time(); R=[]; ch=[]; n=0
    def flush():
        global ch,R
        R+=[(q,j) for q,j in zip(batch([line(build2(j,b),LIM,pure,F,N) for j,b in ch],75),[c[0] for c in ch]) if q]; R.sort(key=lambda r:r[0][0]); R=R[:3000]; ch=[]
    for c in designs(MB,MF):
        ch.append(c); n+=1
        if len(ch)==6000: flush()
        if time.time()-t0>float(sys.argv[5]): print('time'); break
    flush(); print(n,'designs',int(time.time()-t0),'s'); pickle.dump(R,open(sys.argv[4],'wb'))
    for r in R[:12]: print(*r)
    print('by B'); 
    for r in sorted(R,key=lambda r:r[0][3])[:6]: print(*r)
