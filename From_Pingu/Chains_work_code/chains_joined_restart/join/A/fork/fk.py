import sys,json,subprocess,collections
sys.dont_write_bytecode=True
C='/tmp/claude-1000/s/475192854966/scratchpad/join/C/'; A='/tmp/claude-1000/s/475192854966/scratchpad/join/A/'
sys.path.insert(0,C)
import sm,b4,v2
def tr(f,k='-',lim=12,n=300): return json.loads(subprocess.run(['taskset','-c','0-4',C+'huge/target/release/tr',f,k,str(lim),str(n)],capture_output=True,text=True,timeout=300,check=True).stdout)
sm.tr=b4.tr=v2.tr=tr
KIND={'Pf':'P','Pb':'O','Qf':'O','Qb':'Q','R':'R','T':'T','X':'G','H':'H','S':'S'}
def load(n):
    o=[]
    for l in open(A+'arm/'+n+'.cells'):
        f=l.split(); o.append(((int(f[2]),int(f[1]),int(f[0])),f[3],int(f[4]),int(f[5]),f[6]=='1'))
    return o
def turn(d,arm,J,which='18_1',colour='alt0',lo=None):
    """replace layers <=J of this arm (all 'yours' there) by link body + the other chain. returns dict and extra kicks"""
    k=next(k for k in range(20,25) if (k+J)%5==1); cc=k+J
    pure=load('pure_%s_1_%d'%(which.split('_')[0],k)); link=load('link_%s_%d'%(which,k))
    theirs={p for p,v in d.items() if v[1]==arm and v[3] not in ('br','x')}
    same=lambda a,b: (a in 'HS' and b in 'HS') or KIND[a]==b
    cnt=collections.Counter()
    ref=[(p,s) for p,s,l,i,_ in pure if l in (k-1,k-2) and i<100]
    for p,s in ref:
        for q in theirs:
            if same(s,d[q][0]): cnt[tuple(q[i]-p[i] for i in range(3))]+=1
    off=None
    P={}
    for off,c in cnt.most_common(900):
        P={tuple(p[i]+off[i] for i in range(3)):(s,l,i2) for p,s,l,i2,_ in pure}
        # every block of the arm must be there
        near=[q for q in theirs if abs(d[q][2]-J)<=3]
        if all(q in P and same(P[q][0],d[q][0]) and (d[q][3]!='body' or d[q][2]+P[q][1]==cc) for q in near): break
    else: raise SystemExit('no match %s'%cnt.most_common(3))
    out={p:v for p,v in d.items() if not (p in theirs and ((p in P and P[p][1]>=k) or (p not in P and v[2]<=J)))}
    lo=J-20 if lo is None else lo; ks=[]
    for p,s,l,i,st in link:
        if l<k or cc-l<lo: continue
        q=tuple(p[j]+off[j] for j in range(3)); s2={'Pf':'P','Pb':'?','Qf':'U','Qb':'Q'}.get(s,KIND.get(s))
        if s in 'HS': s2={'alt0':'HS'[(l-k)%2],'alt1':'SH'[(l-k)%2],'H':'H','S':'S'}[colour]
        assert q not in out,('clash',q,out[q],l-k); out[q]=(s2,arm+'x',cc-l,'body' if i<300 else 'pis')
        if st: ks.append(q)
    return out,ks
b4.N4['U']='piston sticky=1 facing=east extended=0'
def order(d,ks): 
    base=[p for q in 'bnsa' for p,v in sorted(d.items(),key=lambda e:(e[1][1],-e[1][2])) if v[3]==q and v[2]%5==0]; return base+ks
