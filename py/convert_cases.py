"""Known java machines -> text the engine reads: cases/<name>/start.txt + trigger.txt. Reads the Lean repo, writes only here."""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import decode, litematic
SRC = sys.argv[1] if len(sys.argv) > 1 else '../Lean-MineCraft-Model/ai/testing/cases'
OUT = 'cases'
bad = []
for name in sorted(os.listdir(SRC)):
    d = os.path.join(SRC, name)
    try:
        sc = json.load(open(os.path.join(d, 'scenario.json'))); b = litematic.read(os.path.join(d, 'start.litematic'))
        lo = [min(q[i] for q in b) for i in range(3)]
        o = sc.get('origin'); sh = [o[i] - lo[i] for i in range(3)] if o else [0, 0, 0]
        mv = lambda t: dict(t, x=t['x'] + sh[0], y=t['y'] + sh[1], z=t['z'] + sh[2])
        lines = [decode.line(q[0] + sh[0], q[1] + sh[1], q[2] + sh[2], *q[3:]) for q in b]
        trig = [decode.parse_trigger(mv(t)) for t in sc.get('triggers', [])] + ['noauto']
    except Exception as e:
        bad.append((name, repr(e))); continue
    if len(trig) < 2: bad.append((name, 'no trigger')); continue
    to = os.path.join(OUT, name.replace(' ', '_')); os.makedirs(to, exist_ok=True)
    open(to + '/start.txt', 'w').write('\n'.join(lines) + '\n'); open(to + '/trigger.txt', 'w').write('\n'.join(trig) + '\n')
    open(to + '/notes.txt', 'w').write(sc.get('notes', '') + '\n')
print(len(os.listdir(OUT)), 'cases;', len(bad), 'left out'); [print(' ', *b) for b in bad]
