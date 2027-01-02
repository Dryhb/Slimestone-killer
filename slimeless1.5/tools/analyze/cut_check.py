"""cut_check.py OUTDIR (run from tools/): swap each clock power source for glass and see that its stroke is gone."""
import os,subprocess,json,sys
S=sys.argv[1]; D="../source_understood/V1_5_18gtEngineStartTimings"; P=D+"/push.txt"
tests=[(361,(3,12,26),[(2,12,26),(2,13,26)]),(364,(2,13,27),[(2,12,27)]),(367,(2,12,24),[(2,13,25)]),
 (370,(1,12,24),[(1,11,24)]),(373,(2,12,22),[(1,12,22)]),(376,(2,12,25),[(2,13,26)])]
def trace(extra):
    env=dict(os.environ,TRACE_OUT=S+"/cfev.jsonl",TRACE_ARGS=f"{D}/start.txt 400 {P} {extra}")
    subprocess.run(["gdb","-q","-batch","-x","analyze/trace_gdb.py",S+"/run_g"],env=env,capture_output=True,check=True)
    return [json.loads(l) for l in open(S+"/cfev.jsonl")]
def did(ev,t,at):
    for e in ev:
        if e["ev"]=="fire" and e["t"]==t and tuple(e["at"])==at and e["id"]==0:
            return bool(e["power"]) and len(e["line"])<=12
    return False
base=trace("")
for t,at,src in tests:
    open(S+"/cut.txt","w").write("".join(f"at {t-1} set {x} {y} {z} glass\n" for x,y,z in src))
    print("tick",t,"piston",at,"extends: real run",did(base,t,at),"| source cut",did(trace(S+"/cut.txt"),t,at))
