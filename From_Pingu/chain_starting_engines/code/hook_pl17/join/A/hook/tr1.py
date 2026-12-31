import sys,json,subprocess,collections
TR='/home/dryhb/Documents/MC/AI/Slimestone-killer/From_Pingu/Chains_work_code/chains_joined_restart/join/C/huge/target/release/tr'
def go(f,l,n):
    tag={}
    for q in open(f+'.layers'): w=q.split(); tag[tuple(map(int,w[:3]))]=(w[3],int(w[4]),int(w[5]))
    r=json.loads(subprocess.run(['taskset','-c','6-11',TR,f+'.txt',f+'.kicks',str(l),str(n)],capture_output=True,text=True,check=True).stdout)
    return r,[tag[tuple(b[:3])] for b in r['blocks']],[b[3] for b in r['blocks']]
if __name__=='__main__':
    f,l,a,b=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]),int(sys.argv[4]); r,tg,k=go(f,l,b+1); l0=min(t[1] for t in tg if t[0]=='chain' and t[2]<300)
    lm=max(t[1] for t in tg if t[0]=='chain')-l0+1; near=range(lm-1,lm+1) if len(sys.argv)>5 else range(1,4)
    nm=lambda i:'?' if i<0 else {'engine':'E','added':'+','rear':'G'}.get(tg[i][0],'L%d'%(tg[i][1]-l0+1))+(k[i][0]+(str(tg[i][2]-299) if tg[i][2]>=300 else ''))
    for t,p,e,w,ids in r['strokes']:
        if a<=t<=b and (nm(p)[0]=='L' and int(nm(p)[1:].split('PQ'[0])[0].split('Q')[0]) in near or any(nm(i)[0]=='L' for i in ids) and any(nm(i)[0]!='L' for i in ids)): 
            c=collections.Counter(nm(i) for i in ids); print(t,'out' if e else 'in ',nm(p),'->' if w==3 else '<-',len(ids),' '.join('%s%s'%(x,'' if n==1 else 'x%d'%n) for x,n in sorted(c.items())))
