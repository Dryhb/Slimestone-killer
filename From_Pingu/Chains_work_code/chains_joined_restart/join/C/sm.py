import json,sys,subprocess
from collections import Counter
def tr(f,k='-',lim=12,n=300):
    return json.loads(subprocess.run(['taskset','-c','6-11','target/release/tr',f,k,str(lim),str(n)],capture_output=True,text=True,timeout=60,check=True).stdout)
def summ(r):
    c=Counter(len(s[4]) for s in r['strokes']); last=max([s[0] for s in r['strokes'] if s[4]] or [0])
    return sum(len(s[4]) for s in r['strokes']),last,sorted(c.items())
if __name__=='__main__':
    for lim in map(int,sys.argv[3].split(',')): print(sys.argv[1],lim,*summ(tr(sys.argv[1],sys.argv[2],lim)))
