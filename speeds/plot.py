"""python3 speeds/plot.py [B]: the speeds of B blocks per cycle (B in T gt, no common divisor, 3B <= T <= 200B) and who has an engine,
into speeds/speed_sequence.png (B = 1) or speed_sequence_B.png."""
import json, os, sys
B = int(sys.argv[1]) if len(sys.argv) > 1 else 1
from math import gcd
import matplotlib; matplotlib.use('Agg')
import matplotlib.pyplot as plt
def one(blocks, c):
    g = gcd(blocks, c)
    return c // g if c and blocks and blocks // g == B else None
rows = [l.split('\t') for l in open('catalog/index.tsv').read().splitlines()]
rows = [dict(zip(rows[0], r)) for r in rows[1:]]
fmdb = {one(abs(int(r['x'])) + abs(int(r['z'])), int(r['cycle'])) for r in rows if int(r['y']) == 0} | ({194} if B == 1 else set())  # FM-1963 flies 1 in 194 here
repo = set()
for l in open('web/data.js'):
    if l.startswith('{"name"'):
        m = json.loads(l.rstrip().rstrip(','))
        if m['kind'] != 'catalog' and m['flies']: repo.add(one(m['steps'], m['c']))
new = {t for t in (int(x) for x in open('speeds/targets%s.txt' % ('' if B == 1 else B)).read().split()) if os.path.exists('speeds/found/%din%d.txt' % (B, t))}
T = [t for t in range(3 * B, 200 * B + 1) if gcd(B, t) == 1]; x = {t: i + 1 for i, t in enumerate(T)}; y = lambda t: 20 * B / t
N = len(T); ticks = [T[round(k * (N - 1) / 8)] for k in range(9)]
BG, PANEL, INK, DIM, GRID = '#201b17', '#28231d', '#f2e9e0', '#c9c0b2', '#453f36'
fig, ax = plt.subplots(figsize=(15, 8.5), dpi=120); fig.patch.set_facecolor(BG); ax.set_facecolor(PANEL)
def dots(ts, **kw): ax.scatter([x[t] for t in ts], [y(t) for t in ts], zorder=3, **kw)
have = [t for t in T if t in fmdb]; ours = [t for t in T if t in new]
none = [t for t in T if t not in fmdb and t not in new and t not in repo]
before = [t for t in T if t in repo]
dots(ours, s=20, color='#4ea8ff', label='this speed search (%d)' % len(ours))
dots(have, s=26, color='#c3d9a0', label='fmdb catalog (%d)' % len(have))
dots(before, s=110, facecolors='none', edgecolors='#ff6fae', linewidths=1.5, label='engines this repo had before (%d)' % len(before))
dots(none, s=26, color='#8a8378', marker='x', label='no engine (%d)' % len(none))
ax.axhline(5, color='#ffb07c', ls=(0, (6, 4)), lw=1.6); ax.text(N, 5.12, '5 blocks/s', color='#ffb07c', ha='right', fontsize=12)
ax.set_yticks([0.1, 1, 2, 3, 4, 5, 6, 20 / 3], ['0.1', '1', '2', '3', '4', '5', '6', '6⅔'])
ax.set_xticks([x[t] for t in ticks], ['%d' % t for t in ticks])
ax.set_xlim(-2, N + 3); ax.set_ylim(-0.1, 7)
ax.set_xlabel('T (gt per %d block%s)' % (B, 's' if B > 1 else ''), color=INK, fontsize=12); ax.set_ylabel('Speed (blocks/s)', color=INK, fontsize=12)
ax.tick_params(colors=DIM, labelsize=11, length=0); ax.grid(axis='y', color=GRID); [s.set_visible(False) for s in ax.spines.values()]
leg = ax.legend(loc='upper right', bbox_to_anchor=(1, 0.68), facecolor=BG, edgecolor=GRID, fontsize=12)
for t in leg.get_texts(): t.set_color(INK)
fig.text(0.06, 0.945, 'Flying machine speed sequence: %d block%s per cycle' % (B, 's' if B > 1 else ''), color=INK, fontsize=24, weight='bold')
fig.text(0.06, 0.905, '%d speeds, %d in %d gt to %d in %d gt, horizontal engines. Simulator results, not tested in game.' % (N, B, T[0], B, T[-1]), color=DIM, fontsize=13)
fig.subplots_adjust(left=0.06, right=0.98, top=0.87, bottom=0.09)
fig.savefig('speeds/speed_sequence%s.png' % ('' if B == 1 else '_%d' % B), facecolor=BG)
print(len(have), len(before), sorted(before), len(ours), none)
