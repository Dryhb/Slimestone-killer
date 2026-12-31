from eng import *
for n in ('e48','fm987','pat7','v2'):
    j,mvs,st=load(n); b,k=st[0]; o=open('eng_%s.txt'%n,'w'); mv=lambda tag:(mvs[int(tag[1:])] if tag[0]=='c' else j['pistons'][int(tag[1:])]['moves'])
    for pos,name,tag in b: o.write('%d %d %d %s %s %s %d\n'%(*pos,name.replace(' ','|'),''.join('1' if (2+3*q)%15 in mv(tag) else '0' for q in range(5)),tag,k.index(pos)+1 if pos in k else 0))
