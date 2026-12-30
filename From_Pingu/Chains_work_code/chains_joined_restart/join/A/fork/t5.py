from fk import *
import fk as m
from t1 import fmt
from concurrent.futures import ThreadPoolExecutor
_l=m.load
def load(nm,ex=25):
    o=_l(nm); L=max(x[2] for x in o)
    full=[x for x in o if x[2]<=L-1]; L-=1   # last layer can miss pistons
    by=collections.defaultdict(list)
    for x in full: by[x[2]].append(x)
    s=lambda l:sorted((x[1],x[3],x[0]) for x in by[l])
    a,b=s(L),s(L-5); D=None
    A5=[x for x in by[L] if x[3]<300]; B5=[x for x in by[L-5] if x[3]<300]
    key=lambda x:(x[1] if x[1] not in 'HS' else 'G',x[3])
    da={key(x)+(i,):x for i,x in enumerate(sorted(A5,key=lambda x:(x[3],x[0])))}; db={key(x)+(i,):x for i,x in enumerate(sorted(B5,key=lambda x:(x[3],x[0])))}
    ds={tuple(da[q][0][j]-db[q][0][j] for j in range(3)) for q in da}; assert len(ds)==1,ds; D=ds.pop()
    # check with one more period
    for l in (L-1,L-2,L-3): assert {tuple(x[0][j]-D[j] for j in range(3)) for x in by[l]}=={x[0] for x in by[l-5]},l
    out=list(full)
    for l in range(L+1,L+1+ex):
        by[l]=[(tuple(p[j]+D[j] for j in range(3)),s,l,i,st) for p,s,_,i,st in by[l-5]]; out+=by[l]
    return out
m.load=load
F=20
def build(lo,hi,J,w,c='alt0'):
    f=v2.fork(lo,hi); return turn(f,'B',J,w,c,lo=lo)
def judge(name,e,ks,lim,n,pu,lo,hi,J,skip=lambda a,k:False):
    mv,big,mix,r,tg=b4.run(name,e,lim,n,order(e,ks)); ev=[]
    for x,ran in (('A',range(lo,hi)),('B',range(J+1,F)),('Bx',range(lo,J+1))):
        for k,(i,l,want,got) in fmt(mv,pu,x,ran).items():
            if not skip(x,k): ev.append((min(abs(q) for q in (want,got) if q is not None),x,k,want,got))
    ev.sort(); return big,mix,len(ev),ev[:3],mv
