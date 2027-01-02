import gzip,struct,sys,glob,os
def rd(b,i,t):
    if t==1: return b[i],i+1
    if t in(2,3,4,5,6):
        f={2:'>h',3:'>i',4:'>q',5:'>f',6:'>d'}[t];n=struct.calcsize(f);return struct.unpack(f,b[i:i+n])[0],i+n
    if t==7: n=struct.unpack('>i',b[i:i+4])[0];return b[i+4:i+4+n],i+4+n
    if t==8: n=struct.unpack('>H',b[i:i+2])[0];return b[i+2:i+2+n].decode(),i+2+n
    if t==9:
        et=b[i];n=struct.unpack('>i',b[i+1:i+5])[0];i+=5;l=[]
        for _ in range(n):v,i=rd(b,i,et);l.append(v)
        return l,i
    if t==10:
        d={}
        while b[i]:
            tt=b[i];k,i=rd(b,i+1,8);d[k],i=rd(b,i,tt)
        return d,i+1
    if t==11: n=struct.unpack('>i',b[i:i+4])[0];return list(struct.unpack('>%di'%n,b[i+4:i+4+4*n])),i+4+4*n
    raise ValueError(t)
def load(data):
    k,i=rd(data,1,8);return rd(data,i,10)[0]
if __name__=="__main__":
    for f in sorted(glob.glob(sys.argv[1]+"/*.schematic")):
        d=load(gzip.open(f).read())
        W,H,L=d['Width'],d['Height'],d['Length']
        print("\n==",os.path.basename(f),"W",W,"H",H,"L",L,d.get('Materials'),sorted(d.keys()))
        for y in range(H):
          for z in range(L):
            for x in range(W):
                i=(y*L+z)*W+x;b=d['Blocks'][i]
                if b: print(f"  x{x} y{y} z{z} id{b} d{d['Data'][i]}")
        for k in('TileEntities','Entities','TileTicks'):
            if d.get(k): print(k,d[k])
