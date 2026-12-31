import json,sys
for n in ('e48','fm987','pat7','v2'):
    j=json.loads(open('imp_%s.txt'%n).read().strip().split('\n')[-1]); W=j['words']; print('==',n,'loads',j['loads'],'blocks',len(j['cells'])+len(j['pistons']),'slime',j['slime'])
    for s,w in enumerate(W):
        base=sum(c[1]==s for c in j['cells']); rest=[t for t in (2,5,8,11,14) if w[t]=='0'] ; L={}
        for t in (2,5,8,11,14):
            if w[t]!='1': continue
            # a piston rides with a segment if it is stuck to it or in the way: unknown, use tr later
        print('  seg',s,w,'cells',base,'glue',sum(c[1]==s and c[0] in('slime','honey') for c in j['cells']),'rests at',rest)
    print('  pistons',[(p['victim'],'pull' if p['pull'] else 'push',p['shots'],p['by']) for p in j['pistons']])
