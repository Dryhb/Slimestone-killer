# engine json -> state at the slot boundary q (flight +z), segments, kicks; and the weight of each stroke
import json,subprocess,sys,collections
TR='/tmp/claude-1000/s/475192854966/scratchpad/join/C/huge/target/release/tr'
NAME={'slime':'slime_block','honey':'honey_block','redstone':'redstone_block','terracotta':'cyan_glazed_terracotta facing=north'}
def load(n):
    j=json.loads(open('imp_%s.txt'%n).read().strip().split('\n')[-1]); W=j['words']
    made=lambda mv,t:sum(1 for x in range(t) if x%15 in mv)
    mvs=[[t for t in range(15) if w[t]=='1'] for w in W]
    c=[(NAME[k[0]],'c%d'%k[1],mvs[k[1]],k[3:6]) for k in j['cells']]
    p=[('piston sticky=%d facing=%s extended=0'%(q['sticky'],'south' if q['face']==0 else 'north'),'p%d'%i,q['moves'],q['at'],q['shots'][0][0]) for i,q in enumerate(j['pistons'])]
    st=[]
    for q in range(5):
        T=2+3*q; blocks=[]; kicks=[]
        for b in c+p:
            x,y,z=b[3]; pos=(z,y,x+made(b[2],T)); blocks.append((pos,b[0],b[1]))
            if len(b)>4 and b[4]==T: kicks.append(pos)
        st.append((blocks,kicks))
    return j,mvs,st
def tr(blocks,kicks,lim,n,nm='tmp'):
    open(nm+'.txt','w').write(''.join('%d %d %d %s\n'%(*p,k) for p,k,_ in blocks)); open(nm+'.kicks','w').write(''.join('%d,%d,%d\n'%p for p in kicks))
    return json.loads(subprocess.run(['taskset','-c','0-4',TR,nm+'.txt',nm+'.kicks',str(lim),str(n)],capture_output=True,text=True,check=True).stdout)
if __name__=='__main__':
    for n in ('e48','fm987','pat7','v2'):
        j,mvs,st=load(n)
        for lim in (j['limit'],):
          for q in range(5):
            r=tr(*st[q],lim,150); w=collections.defaultdict(set); ok=True; seen=collections.defaultdict(list)
            for t,f,e,way,ids in r['strokes']:
                tags=[st[q][0][i][2] for i in ids]; segs={x for x in tags if x[0]=='c'}
                for s in segs: w[s,(t%15)//3].add((len(ids),len(segs)))
                for i in ids: seen[st[q][0][i][2],i].append(t)
            bad=[k for k,v in seen.items() if v!=[t for t in range(150) if t%3==0 and (t+2+3*q)%15 in (mvs[int(k[0][1:])] if k[0][0]=='c' else j['pistons'][int(k[0][1:])]['moves'])]]
            print(n,'PL',lim,'state',q,'kicks',len(st[q][1]),'moved',len(seen),'wrong',len(bad),end=' | ')
            if q==0:
                print()
                for s in sorted({k[0] for k in w}): print('   ',s,{(k[1]):sorted(v) for k,v in sorted(w.items()) if k[0]==s})
          print()
