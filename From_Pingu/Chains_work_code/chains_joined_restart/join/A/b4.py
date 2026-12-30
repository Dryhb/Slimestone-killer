# backward4 in the frame of the other chains: flight +z, later layers at x+1 (and y-1). Exact cover as cls.py does.
W='/home/dryhb/Documents/MC/AI/Slimestone-killer/search/wave/wave_back_pull1_push3_pl12'
K={}
for l in open(W+'.txt'):
    f=l.split()
    if len(f)<4 or not f[0].lstrip('-').isdigit(): continue
    x,y,z=map(int,f[:3]); n=f[3]; fc=dict(a.split('=') for a in f[4:] if '=' in a)
    k={'slime_block':'G','redstone_block':'R','cyan_glazed_terracotta':'T'}.get(n) or ('S' if fc['sticky']=='1' else 'P')
    K[(z,y,x)]=k+({'east':'f','west':'b'}[fc['facing']] if n=='piston' else '')
lo=[min(p[i] for p in K) for i in range(3)]; g={tuple(p[i]-lo[i] for i in range(3)):v for p,v in K.items()}
kk=[tuple(map(int,p.split(','))) for p in open(W+'.kicks.txt').read().split()]; print('raw kicks',kk)
n=len(g); N=15; seqs=[]
for a,v in g.items():
    for rot in range(5):
        z=a[2]; c=[a]
        for i in range(1,N):
            z+=-1 if (i-1+rot)%5==4 else -2
            q=(a[0]+i,a[1]-i,z)
            if g.get(q)!=v: break
            c.append(q)
        if len(c)==N: seqs.append((a,rot,frozenset(c),v))
print(n,'blocks',len(seqs),'rows')
by={}
for s in seqs:
    for c in s[2]: by.setdefault(c,[]).append(s)
sol=[]
def solve(cov):
    if len(cov)==n: return True
    c=min((c for c in g if c not in cov),key=lambda c:len([s for s in by.get(c,[]) if not cov&s[2]]))
    for s in by.get(c,[]):
        if cov&s[2]: continue
        sol.append(s)
        if solve(cov|s[2]): return True
        sol.pop()
    return False
print(solve(frozenset()))
rows=[(v,)+a+((4-r)%5,) for a,r,c,v in sol]; rows.sort()
out=['side -1']
for r in rows: print(r); out.append(' '.join([{'G':'G','R':'R'}.get(r[0],r[0]),str(r[1]),str(r[2]),str(r[3]),str(r[4]),'s' if r[0]=='G' else '-']))
open('mP.txt','w').write('\n'.join(out)+'\n')
kicks=[]
for x,y,z,*_ in kk: kicks.append((z-lo[0],y-lo[1],x-lo[2]))
print([ (k,g.get(k)) for k in kicks]); open('mP.kicks','w').write(''.join('%d,%d,%d\n'%k for k in kicks))
