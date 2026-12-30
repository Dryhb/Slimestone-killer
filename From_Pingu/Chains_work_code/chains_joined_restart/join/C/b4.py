from sm import tr
from collections import defaultdict
N4={'S':'slime_block','R':'redstone_block','T':'cyan_glazed_terracotta facing=west','H':'honey_block','G':'glass','P':'piston sticky=0 facing=east extended=0','Q':'piston sticky=1 facing=west extended=0','O':'obsidian'}
def X(k): return 3+2*(k-1)-(k-1)//5
BODY=[('S',0,0,0),('S',-2,1,0),('S',-1,1,0),('S',0,1,0),('S',0,1,1),('R',-2,1,-1),('R',0,2,1)]
PIS={'b':('P',-3,0,2),'n':('P',3,3,-3),'s':('Q',3,2,-1),'a':('P',1,3,-1)}
def chain(ks,pis=None,arm='A',f=lambda p:p):
    """dict pos->(kind,arm,k,part). pis: k->string of pistons (default all)"""
    d={}
    for k in ks:
        for c,x,y,z in BODY: d[f((X(k)+x,k+y,18-k+z))]=(c,arm,k,'body')
    for k in (ks if pis is None else pis):
        for q in ('bnsa' if pis is None else pis[k]):
            c,x,y,z=PIS[q]; p=f((X(k)+x,k+y,18-k+z)); assert p not in d,(p,d[p]); d[p]=(c,arm,k,q)
    return d
def write(nm,d,order=None):
    open(nm+'.txt','w').write(''.join('%d %d %d %s\n'%(*p,N4[v[0]]) for p,v in d.items()))
    ks=order or [p for q in 'bnsa' for p,v in sorted(d.items(),key=lambda e:(e[1][1],-e[1][2])) if v[3]==q and v[2]%5==0]
    open(nm+'.kicks','w').write(''.join('%d,%d,%d\n'%p for p in ks))
def run(nm,d,lim=12,n=300,order=None):
    write(nm,d,order); r=tr(nm+'.txt',nm+'.kicks',lim,n); tg=[d[tuple(b[:3])] for b in r['blocks']]
    size=defaultdict(int); hit=defaultdict(lambda:defaultdict(int)); mixed=big=0
    for t in tg:
        if t[3]=='body': size[t[1:3]]+=1
    for t,f,e,w,ids in r['strokes']:
        big=max(big,len(ids)); mixed+=len({tg[i][1] for i in ids if tg[i][3]=='body'})>1
        for i in ids:
            if tg[i][3]=='body': hit[tg[i][1:3]][t]+=1 if w==5 else 100
    mv=defaultdict(list,{key:sorted(t if c==size[key] else -t-1 for t,c in h.items()) for key,h in hit.items()})
    return mv,big,mixed,r,tg
def show(r,tg,t1,t2,ks,arm=None):
    nm=lambda i:'%s%d%s'%(tg[i][1],tg[i][2],{'body':tg[i][0]}.get(tg[i][3],tg[i][3])) if i>=0 else '??'
    for t,f,e,w,ids in r['strokes']:
        if t1<=t<=t2 and (any(tg[i][2] in ks for i in ids) or (f>=0 and tg[f][2] in ks)): print('  ',t,'out' if e else 'in ',nm(f),len(ids),' '.join(nm(i) for i in ids))
T=('T',-3,-1,1)
_c=chain
def chain(ks,pis=None,arm='A',f=lambda p:p,ts=None):
    d=_c(ks,pis,arm,f)
    for k in (ks if ts is None else ts):
        c,x,y,z=T; d[f((X(k)+x,k+y,18-k+z))]=(c,arm,k,'T')
    return d
def nm(t): return '%s%d%s'%(t[1],t[2],t[0] if t[3]=='body' else t[3])
def movers(r,tg):
    """for every block: list of (t, mover, extends)"""
    o=defaultdict(list)
    for t,f,e,w,ids in r['strokes']:
        for i in ids: o[tg[i][1:4]+(i,)].append((t,(nm(tg[f]) if f>=0 else '?')))
    return o
