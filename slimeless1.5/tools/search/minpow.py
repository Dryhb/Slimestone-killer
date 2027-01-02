#!/usr/bin/env python3
# minpow.py drop candidate...: the fewest strokes (periods 2..4) that must lack the right power, over ALL colourings of the blocks in reach, for the candidate's motion
import subprocess, sys, os, collections
here = os.path.dirname(os.path.abspath(__file__)); os.chdir(here)
D = '../../source_understood/V1_5_18gtEngineStartTimings'; drop = sys.argv[1]
for cand in sys.argv[2:]:
    out = subprocess.run(['../out/hsearch', D+'/start.txt', D+'/push.txt', '../out/model.txt', drop, '1', '0', '/dev/null', cand],
                         env=dict(os.environ, FEAS='1', DUMP='1'), capture_output=True, text=True).stdout
    P, R = [], []
    for l in out.splitlines():
        w = l.split()
        if w and w[0] == 'c': (P if w[1] == 'P' else R).append(frozenset(map(int, w[4:])))
    P = collections.Counter(P); R = collections.Counter(R)
    has = collections.defaultdict(list)
    for s in R:
        for b in s: has[b].append(s)
    def solve(limit):
        def rec(red, no, dropped, broken, cost):
            open_ = [s for s in P if s not in dropped and not s & red]
            if not open_: return (red, cost)
            s = min(open_, key=lambda s: len(s - no))
            tried = set()
            for b in s - no:
                new = [r for r in has[b] if r not in broken]
                c = cost + sum(R[r] for r in new)
                if c <= limit:
                    x = rec(red | {b}, no | tried, dropped, broken | set(new), c)
                    if x: return x
                tried.add(b)
            if cost + P[s] <= limit: return rec(red, no | s, dropped | {s}, broken, cost + P[s])
        return rec(frozenset(), frozenset(), frozenset(), frozenset(), 0)
    for limit in range(0, 61):
        x = solve(limit)
        if x: print(f'{cand}: at least {limit} strokes in 3 periods lack the right power (any colouring); seen {sum(P.values())} pushes, {sum(R.values())} retractions'); break
    else: print(cand, 'more than 60')
    sys.stdout.flush()
