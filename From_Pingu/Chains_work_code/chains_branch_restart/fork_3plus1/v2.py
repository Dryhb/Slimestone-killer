# strict long test of the fork: longer trunk (N up) and longer arms (k below 0), bigger box
import sm,json,subprocess,sys
def tr(f,k='-',lim=12,n=300): return json.loads(subprocess.run(['taskset','-c','6-11','huge/target/release/tr',f,k,str(lim),str(n)],capture_output=True,text=True,timeout=300,check=True).stdout)
sm.tr=tr
import b4; b4.tr=tr
from b4 import *
F=20
W=dict(o=(-2,2,1),e=((34,22,-1),(35,22,-1)),g=((36,22,-2),(36,23,-2),(36,23,-1),(36,23,0)),r=(36,22,-1))
def fork(lo,hi,honey=True,armb=True):
    d=chain(range(lo,hi))
    if armb:
        P={k:'bnsa' for k in range(lo,F)}; P.update({19:'b',18:'bs',17:'bsa',20:'b'}); o=W['o']
        for p,v in chain(range(lo,F),P,'B',lambda p:(p[0]+o[0],p[1]+o[1],p[2]+o[2]),ts=range(lo,F+1)).items(): assert p not in d; d[p]=(('H',)+v[1:] if v[0]=='S' and honey else v)
        for p in W['e']: assert p not in d; d[p]=('H','B',19,'x')
        for p in W['g']: assert p not in d; d[p]=('S','A',F,'br')
        assert W['r'] not in d; d[W['r']]=('R','A',F,'br')
    return d
def cmp(mv,pu,arm,ks,skip=()):
    return {k:len(set(mv[arm,k])^set(pu['A',k])) for k in ks}
if __name__=='__main__':
    for lo,hi in ((0,32),(-15,47),(-30,55)):
        n=300; pu,b0,_,rp,_=run('out/v2p',chain(range(lo,hi)),12,n); 
        for lim in (17,20):
            mv,big,mix,r,tg=run('out/v2f',fork(lo,hi),lim,n)
            T=cmp(mv,pu,'A',range(F,hi)); A=cmp(mv,pu,'A',range(lo,F)); B=cmp(mv,pu,'B',range(lo,F))
            print('layers %d..%d PL %d: end tick %d, max stroke %d, mixed %d; differing moves trunk %s A %s B %s'%(lo,hi-1,lim,r['end'],big,mix,{k:v for k,v in T.items() if v},{k:v for k,v in A.items() if v},{k:v for k,v in B.items() if v}))
        print('  pure: moves of layer 19',len(pu['A',19]),'last',max(pu['A',19]),'| B19',len(mv['B',19]),'A19',len(mv['A',19]))
