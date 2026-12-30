# every block has to move 4 of every 5 slots, 15 gt after 15 gt, in the same pattern for the whole flight
import sys,collections
from tr1 import go
def whole(f,l,n=900,why=False):
    r,tg,k=go(f,l,n); n=r['end']; mv=collections.defaultdict(list); big=max([len(s[4]) for s in r['strokes']] or [0]); bad=(n,None); heavy=collections.Counter()
    for t,p,e,w,ids in r['strokes']:
        if len(ids)>=big-1 and t<n-3: heavy[len(ids),t%15]+=1
        for i in ids: mv[i].append(t if w==3 else -1-t)
    for i in range(len(tg)):
        m=mv[i]; s=set(m); f0={t for t in range(0,15,3) if t in s}
        if len(f0)!=4: bad=min(bad,(0,i)); continue
        for t in range(0,n-3,3):
            if (t in s)!=(t%15 in f0): bad=min(bad,(t,i)); break
        x=[abs(t) for t in m if t<0 or t%3]
        if x and min(x)<n-3: bad=min(bad,(min(x),i))
    return n,bad[0]>=n-3 and n>100,bad[0],big,len(tg)
if __name__=='__main__':
    for f in sys.argv[2:]:
        print(f,' '.join('%d:%s'%(l,(lambda w:('ok/%d gt/biggest %d'%(w[0],w[3])) if w[1] else 'breaks at %d (biggest %d)'%(w[2],w[3]))(whole(f,l))) for l in map(int,sys.argv[1].split(','))),'blocks',whole(f,20)[4])
