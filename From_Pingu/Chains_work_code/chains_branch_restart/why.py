import sys; sys.path.insert(0,__import__('os').path.dirname(__import__('os').path.abspath(__file__)))
from lay import tr,rd
from show import load,nm
from collections import Counter
def state(f,T):
    o,_=rd(f); pos=[list(p) for p,k in o]; r=tr(f,12,20)
    for t,g,e,w,ids in r['strokes']:
        if t>=T: break
        if g<0: continue
        k=o[g][1]; d=(-1 if k[1]=='n' else 1)*(1 if e else -1)
        for i in ids: pos[i][2]+=d
    return o,pos
D=((1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1))
def push(o,pos,g,skip=()):
    at={tuple(p):i for i,p in enumerate(pos) if i not in skip}; z=1 if o[g][1][1]=='s' else -1
    s=tuple(pos[g]); todo=[(s[0],s[1],s[2]+z)]; seen=[]
    while todo:
        q=todo.pop()
        if q not in at or at[q] in seen: continue
        if at[q]==g: return seen,True
        i=at[q]; seen.append(i); todo.append((q[0],q[1],q[2]+z)); k=o[i][1]
        if k in 'HS':
            for d in D:
                n=tuple(a+b for a,b in zip(q,d))
                if n in at and at[n]!=g and o[at[n]][1]!={'H':'S','S':'H'}[k]: todo.append(n)
    return seen,False
if __name__=='__main__':
    dr,n,T=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]); C=Counter()
    for i in range(n):
        f='%s/%d'%(dr,i); L=load(f); o,pos=state(f,T); a=[]
        for g,x in enumerate(L):
            if x[0]=='1' and x[1]==2 and x[2] in (302,303):
                lv=[j for j,y in enumerate(L) if y[0]=='1' and y[1]==1 and y[2]==304]
                s,w=push(o,pos,g,lv); c=Counter(('AT'[L[j][0]=='0']+str(L[j][1])+('' if L[j][2]<300 else 'p')) for j in s); a.append((nm(x),len(s),w,tuple(sorted(c.items()))))
        C[tuple(a)]+=1
    for k,v in C.most_common(6): print(v,*k,sep='\n   ')
