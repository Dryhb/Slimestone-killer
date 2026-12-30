import sys,re,json,subprocess
from collections import defaultdict
import os; H=os.path.dirname(os.path.abspath(__file__))+'/'
ENG=os.environ.get('TR',H+'tracer/target/release/tr')
def rd(f):
    o=[]
    for l in open(f+'.txt'):
        if l[0]=='#' or not l.strip(): continue
        w=l.split(); s=l; k={'honey_block':'H','slime_block':'S','redstone_block':'R'}.get(w[3])
        if not k: k=('Q' if 'sticky=1' in s else 'P')+('n' if 'facing=north' in s else 's')
        o.append((tuple(map(int,w[:3])),k))
    K=[tuple(map(int,l.split(','))) for l in open(f+'.kicks')]
    return o,K
def tr(f,lim=12,n=60): return json.loads(subprocess.run(['taskset','-c','5-9',ENG,f+'.txt',f+'.kicks',str(lim),str(n)],capture_output=True,text=True,check=True,timeout=100).stdout)
def bodies(o):
    """connected glue comps of one kind + attached redstone -> layer id, by x order"""
    at=dict(o); seen={}; n=0
    for p,k in o:
        if k in 'HS' and p not in seen:
            st=[p]; seen[p]=n
            while st:
                q=st.pop()
                for d in ((1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)):
                    r=tuple(a+b for a,b in zip(q,d))
                    if at.get(r)==k and r not in seen: seen[r]=n; st.append(r)
            n+=1
    return seen,n
if __name__=='__main__':
    for x in sys.argv[1:]:
        f=x; o,K=rd(f); s,n=bodies(o); 
        cur=-1; lab=[]
        for p,k in o:
            if p in s: cur=s[p]
            lab.append((cur,k))
        print('=====',x,len(o),'blocks',n,'bodies')
        t0=[(p,k) for (p,k),l in zip(o,lab) if l[0]==7]; t1=[(p,k) for (p,k),l in zip(o,lab) if l[0]==8]; b=min(p for p,k in t0)
        print(' layer7',[(tuple(a-c for a,c in zip(p,b)),k) for p,k in t0]); print(' layer8',[(tuple(a-c for a,c in zip(p,b)),k) for p,k in t1])
        r=tr(f)
        for t,g,e,w,ids in r['strokes']:
            if ids and g>=0 and any(lab[i][0]==10 and lab[i][1] in 'HS' for i in ids): print('  t%d slot%d %s by L%+d%s(#%d) w%d: %s'%(t,t//3%5,'out' if e else 'in',lab[g][0]-10,lab[g][1],g,len(ids),' '.join(sorted('%+d%s'%(lab[i][0]-10,lab[i][1]) for i in ids if lab[i][1] not in 'HS' or lab[i][0]!=10))))
