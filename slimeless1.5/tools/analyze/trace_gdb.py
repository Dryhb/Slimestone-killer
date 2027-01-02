# gdb script: log every piston event of a run, with the update that queued it.  Used by trace.py.
import gdb, json, os
BX, BY, BZ = 96, 96, 192
DIRS = [(0,-1,0),(0,1,0),(0,0,-1),(0,0,1),(-1,0,0),(1,0,0)]   # D U N S W E
T = {0:"air",1:"sandstone",2:"glass",3:"rsb",7:"piston",8:"sticky",9:"head",10:"moving"}
out = open(os.environ["TRACE_OUT"], "w")
gdb.execute("set pagination off"); gdb.execute("set print thread-events off")
def V(frame, name): return int(frame.read_var(name))
def xyz(s, p): return [p % BX + int(s["ox"]), p // (BX*BZ) + int(s["oy"]), (p // BX) % BZ + int(s["oz"])]
def cell(s, p): return int(s["cell"][p]["bs"])
def off(d): x,y,z = DIRS[d]; return x + z*BX + y*BX*BZ
def cause(fr, s):
    """innermost stroke / landing / trigger that the update comes from"""
    frm, f = None, fr
    while f:
        n = f.name()
        if n == "neighborChanged" and frm is None: frm = xyz(s, V(f, "from"))
        if n == "pistonTEUpdate":
            t = s["tes"][V(f, "id")]
            return {"kind":"land", "at":xyz(s, int(t["pos"])), "what":T.get(int(t["state"]) & 31), "from":frm}
        if n == "pistonEvent":
            return {"kind":"stroke", "at":xyz(s, V(f, "p")), "id":V(f, "id"), "from":frm}
        if n == "main": return {"kind":"trigger", "from":frm}
        f = f.older()
class Queue(gdb.Breakpoint):
    def stop(self):
        fr = gdb.newest_frame(); s = fr.read_var("s").dereference()
        p = V(fr, "p")
        out.write(json.dumps({"ev":"queue", "t":int(s["totalTime"]), "at":xyz(s,p), "id":V(fr,"id"), "cause":cause(fr.older(), s)}) + "\n")
        return False
class Fire(gdb.Breakpoint):
    def stop(self):
        fr = gdb.newest_frame(); s = fr.read_var("s").dereference()
        p, ident, f = V(fr,"p"), V(fr,"id"), V(fr,"param") & 7
        sticky = (V(fr,"st") & 31) == 8
        o = off(f); line = []; q = p + o
        while ident == 0 and len(line) < 14 and cell(s,q) & 31:
            line.append([xyz(s,q), T.get(cell(s,q) & 31) + ("+" if cell(s,q) & 31 in (7,8) and cell(s,q) & 256 else "")]); q += o
        pulled = None
        if ident == 1 and sticky: pulled = [xyz(s, p+2*o), T.get(cell(s, p+2*o) & 31)]
        # redstone blocks that power it now: direct side, or next to the cell above (QC)
        pw = []
        for d in range(6):
            if d != f and cell(s, p+off(d)) & 31 == 3: pw.append([xyz(s, p+off(d)), "side"])
        u = p + off(1)
        for d in range(1,6):
            if cell(s, u+off(d)) & 31 == 3: pw.append([xyz(s, u+off(d)), "qc"])
        out.write(json.dumps({"ev":"fire", "t":int(s["totalTime"]), "at":xyz(s,p), "id":ident, "dir":f, "sticky":sticky,
                              "line":line, "pulled":pulled, "power":pw}) + "\n")
        return False
Queue("addBlockEvent", internal=True); Fire("pistonEvent", internal=True)
gdb.execute("run " + os.environ["TRACE_ARGS"] + " > /dev/null"); out.close()
