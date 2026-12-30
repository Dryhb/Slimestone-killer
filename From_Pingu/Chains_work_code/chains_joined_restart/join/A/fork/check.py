# reads the saved files only
import json,subprocess,collections,re
TR='/tmp/claude-1000/s/475192854966/scratchpad/join/C/huge/target/release/tr'
def go(n,l):
    tag={}
    for q in open('out/%s.layers'%n): f=q.split(); tag[tuple(map(int,f[:3]))]=(f[4],int(f[5]),f[6])
    r=json.loads(subprocess.run(['taskset','-c','0-4',TR,'out/%s.txt'%n,'out/%s.kicks'%n,str(l),'300'],capture_output=True,text=True,check=True).stdout)
    pos=collections.defaultdict(list)
    for t,f,e,w,ids in r['strokes']:
        for i in ids: pos[i].append((t,w))
    o=collections.defaultdict(list); y=collections.defaultdict(list)
    for i,b in enumerate(r['blocks']):
        a,k,g=tag[tuple(b[:3])]
        if g=='body': o[a,k].append(pos[i]); y[a,k].append(b[1])
    return {k:sorted(v) for k,v in o.items()},max([len(s[4]) for s in r['strokes']]),y,len(tag)
for s,lo,hi in (('85',-30,55),('short',8,30)):
    for w in ('18','16'):
        for l in (12,16,17,18,19,20):
            P=go('pure_'+s,l)[0]; R=go('plain_turn%s_%s'%(w,s),l)[0]
            for v in ('','_cutA','_cutB') if s=='85' and l in (17,18) else ('',):
                o,m,y,N=go('fork_turn%s_%s%s'%(w,s,v),l); print(s,w,'PL',l,v or 'whole',N,'max',m,'trunk %d/%d A %d/%d B %d/%d'%(sum(o['A',k]==P['A',k] for k in range(20,hi)),hi-20,sum(o.get(('A',k))==P['A',k] for k in range(lo,20)),20-lo,sum(o.get(('B',k))==P['A',k] for k in (18,19))+sum(o.get(('Bx',k))==R['Ax',k] for k in range(lo,18)),20-lo))
y=go('fork_turn18_85',17)[2]; print('lowest y of B minus highest of A by layer',{k:min(y['Bx',k])-max(y['A',k]) for k in (17,16,15,10,5,0,-20)})
