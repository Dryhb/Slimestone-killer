# long flight: engine unharmed? how long does each chain layer keep its times? chain cut to N layers
import sys,collections
from tr1 import *
def cutn(f,N,out,noeng=False):
    L=[l.split() for l in open(f+'.layers')]; T=open(f+'.txt').read().split('\n'); l0=min(int(w[4]) for w in L if w[3]=='chain' and int(w[5])<300); keep=[i for i,w in enumerate(L) if (w[3]!='chain' and not noeng) or (w[3]=='chain' and int(w[4])<l0+N)]
    pos={tuple(L[i][:3]) for i in keep}; open(out+'.txt','w').write('\n'.join(T[i] for i in keep)+'\n'); open(out+'.layers','w').write('\n'.join(' '.join(L[i]) for i in keep)+'\n'); open(out+'.kicks','w').write(''.join(k for k in open(f+'.kicks') if tuple(k.strip().split(',')) in pos))
def judge(f,l,n):
    r,tg,k=go(f,l,n); n=r['end']; mv=collections.defaultdict(list)
    for t,p,e,w,ids in r['strokes']:
        for i in ids: mv[i].append(t if w==3 else -1-t)
    l0=min([t[1] for t in tg if t[0]=='chain' and t[2]<300] or [0]); eng=[i for i,t in enumerate(tg) if t[0]!='chain']
    # engine: periodic with 15 gt, 4 moves: first time that fails
    bad=n
    for i in eng:
        m=mv[i]; s=set(m); f0={t%15 for t in m if 0<=t<15}
        for t in range(0,n-3,3):
            if (t in s)!=(t%15 in f0): bad=min(bad,t); break
        x=[t for t in m if t<0 or t%3]; 
        if x: bad=min(bad,min(abs(t) for t in x))
    lay={}
    for i,t in enumerate(tg):
        if t[0]=='chain' and t[2]==0:
            s=set(mv[i]); q=0
            while q<n-3 and (q in s)==((q//3-t[1]-4)%5!=0): q+=3
            lay[t[1]-l0+1]=q
    return n,bad,lay,max(len(s[4]) for s in r['strokes'])
if __name__=='__main__':
    for w in sys.argv[2].split(','):
        for N in (3,8,16,24):
            f='weak/%s_%d'%(w,N); cutn('weak/'+w,N,f)
            for l in ([16,15] if N==24 else [16]): n,b,lay,big=judge(f,l,600); print(w,'layers',N,'PL',l,'flown',n,'engine fine until',b,'biggest',big,'| layer keeps time until',list(lay.values()))
        cutn('weak/'+w,24,'weak/ctl',True); print('  control without engine:',list(judge('weak/ctl',16,300)[2].values()))
