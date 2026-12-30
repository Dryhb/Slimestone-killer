# check.py : reads the saved files only, flies them, compares each layer with the pure chain
import json,subprocess,os
from collections import defaultdict
D=os.path.dirname(os.path.abspath(__file__)); TR=D+'/../huge/target/release/tr'
def go(n,lim):
    tag={tuple(map(int,l.split()[:3])):(l.split()[4],int(l.split()[5]),l.split()[6]) for l in open(f'{D}/{n}.layers')}
    r=json.loads(subprocess.run(['taskset','-c','6-11',TR,f'{D}/{n}.txt',f'{D}/{n}.kicks',str(lim),'300'],capture_output=True,text=True,check=True,timeout=120).stdout)
    tg=[tag[tuple(b[:3])] for b in r['blocks']]; pos=defaultdict(list)
    for t,f,e,w,ids in r['strokes']:
        for i in ids: pos[i].append((t,w))
    o=defaultdict(lambda:defaultdict(list))
    for i,g in enumerate(tg): o[g[0],g[1]][g[2]].append(pos[i])
    return o,max(len(s[4]) for s in r['strokes'])
p,_=go('pure_85',12); same=lambda o,a,k:all(sorted(o[a,k][c])==sorted(p['A',k][c]) for c in ('body',))
if __name__=='__main__':
    for lim in (16,17,18,20,30):
        o,m=go('branch_85',lim); print('PL',lim,'max stroke',m,'layers equal to pure: trunk %d/35, arm A %d/50, arm B %d/50'%(sum(same(o,'A',k) for k in range(20,55)),sum(same(o,'A',k) for k in range(-30,20)),sum(same(o,'B',k) for k in range(-30,20))))
    for n in ('branch_85_trunk_cut','branch_85_armB_cut','branch_85_armA_cut','branch_85_uncoupled'):
        o,m=go(n,17); last=lambda a,k:max((x[-1][0] for x in o[a,k]['body'] if x),default=-1); print(n,'last move, layer 19: A',last('A',19),'B',last('B',19),'| layer 12: A',last('A',12),'B',last('B',12),'| trunk 25:',last('A',25))
