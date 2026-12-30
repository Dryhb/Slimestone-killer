import sys,os; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from lay import tr
def load(f): return [(l.split()[3],int(l.split()[4]),int(l.split()[5])) for l in open(f+'.lab')]
R={300:'P1',301:'P2',302:'U1',303:'U2',304:'U3'}
def nm(x): return '%s%d%s'%('FAB'[int(x[0])] if x[1]!=0 or x[2]>=300 else 'F',x[1],R.get(x[2],'')) if x[2]<300 else '%s%d.%s'%('TAB'[int(x[0])],x[1],R[x[2]])
def show(f,t0,t1,K=17,lim=12,ls=range(-1,3)):
    L=load(f); r=tr(f,lim,60)
    size={}; 
    for x in L:
        if x[2]<300: size[(x[0],x[1])]=size.get((x[0],x[1]),0)+1
    for t,g,e,w,ids in r['strokes']:
        if not ids or not t0<=t<=t1: continue
        if not any(L[i][1] in ls for i in ids): continue
        from collections import Counter
        c=Counter((L[i][0],L[i][1]) for i in ids if L[i][2]<300); b=' '.join('%s%+d%s'%('TAB'[int(a)] if l else 'F',l,'' if n==size[(a,l)] else '(%d/%d!)'%(n,size[(a,l)])) for (a,l),n in c.items())
        exp=[(l) for (a,l) in c if (t//3-(l+K)-4)%5==0]
        print('t%d %s %s w%d: %s | %s%s'%(t,'out' if e else 'in',nm(L[g]) if g>=0 else '?',len(ids),b,' '.join(nm(L[i]) for i in ids if L[i][2]>=300),'   <<< RESTS' if exp else ''))
if __name__=='__main__': show(sys.argv[1],int(sys.argv[2]),int(sys.argv[3]),*(map(int,sys.argv[4:])))
