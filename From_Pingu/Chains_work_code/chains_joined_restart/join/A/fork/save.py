from t5 import *
def dump(nm,x,ks):
    b4.write('out/'+nm,x,order(x,[k for k in ks if k in x])); open('out/'+nm+'.layers','w').write(''.join('%d %d %d %s %s %d %s\n'%(*p,*v) for p,v in x.items()))
for lo,hi,s in ((-30,55,'85'),(8,30,'short')):
    dump('pure_'+s,b4.chain(range(lo,hi)),[]); 
    for w in ('18_5','16_5'):
        e,ks=build(lo,hi,17,w); dump('fork_turn%s_%s'%(w[:2],s),e,ks)
        p,k2=turn(b4.chain(range(lo,hi)),'A',17,w,'alt0',lo=lo); dump('plain_turn%s_%s'%(w[:2],s),p,k2)
        if s=='85':
            for arm in 'AB': dump('fork_turn%s_85_cut%s'%(w[:2],arm),{q:v for q,v in e.items() if not (v[1][0]==arm and v[2]<=5)},ks)
