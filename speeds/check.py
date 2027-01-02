"""python3 speeds/check.py [DIR [B]]: flies every target's engine with the plain `fly` at push limit 12 and counts those at exactly B blocks in T gt."""
import os, re, subprocess, sys
d = sys.argv[1] if len(sys.argv) > 1 else 'speeds/found'
B = int(sys.argv[2]) if len(sys.argv) > 2 else 1
targets = [int(x) for x in open('speeds/targets%s.txt' % ('' if B == 1 else B)).read().split()]
good, bad = [], []
for t in targets:
    f = '%s/%din%d.txt' % (d, B, t)
    if not os.path.exists(f): bad.append((t, 'no file')); continue
    out = subprocess.run(['target/release/fly', '--limit', '12', '--ticks', str(20 * t + 1000), f], capture_output=True, text=True).stdout
    m = re.search(r'Flies \{ period: (\d+), by: \[(-?\d+), (-?\d+), (-?\d+)\]', out)
    ok = m and int(m[3]) == 0 and abs(int(m[2])) + abs(int(m[4])) > 0 and int(m[1]) * B == t * (abs(int(m[2])) + abs(int(m[4])))
    (good if ok else bad).append(t if ok else (t, out.strip()))
print('%d/%d confirmed by fly at PL12' % (len(good), len(targets)))
for b in bad: print('  ', *b)
