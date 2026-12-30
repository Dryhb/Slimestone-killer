# open chain of L bodies: body i moves in its slots 1..4, each by a push (piston behind it, in seam i) or a pull (piston ahead, in seam i-1)
# pistons carried by body i in its slot s
import itertools
S=(1,2,3,4); al=frozenset(S); sets=[frozenset(c) for n in range(5) for c in itertools.combinations(S,n)]
def load(Uprev,P,U,Pn): return max(sum(k>=s for k in Pn)+sum(j>s for j in U)+sum(k<s for k in P)+sum(j<=s for j in Uprev) for s in S)
for L in range(2,9):
    # state: (pushes of the body in front, pulls of this body)
    st={(frozenset(),frozenset()):(0,0,((),))}
    for i in range(L):
        ns={}
        for (Up,P),(m,q,path) in st.items():
            U=al-P
            if i==L-1:
                if U: continue
                opts=[frozenset()]
            else: opts=[al] if i==L-2 else sets
            for Pn in opts:
                v=(max(m,load(Up,P,U,Pn)),max(q,len(U)+len(Pn)),path+(tuple(sorted(Pn)),)); k=(U,Pn)
                if k not in ns or v[:2]<ns[k][:2]: ns[k]=v
        st=ns
    b=min(st.values(),key=lambda v:v[:2]); print(L,'bodies: most pistons carried',b[0],'| most pistons in a seam',b[1],'| pull slots by body',b[2][:-1])
