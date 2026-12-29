"""Is our engine library (box that follows, push limit at run time) the same as the unchanged driver? All cases, every tick."""
import json, os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
D = ['down', 'up', 'north', 'south', 'west', 'east']
def name(c):
    t, f, a, b, o = c & 15, D[(c >> 4 & 7) % 6], c >> 7 & 1, c >> 8 & 1, c >> 9 & 1; tf = ['false', 'true']
    return {1: 'sandstone', 2: 'glass', 4: 'redstone_block', 5: 'slime_block', 6: 'honey_block'}.get(t) or {
        3: f'cyan_glazed_terracotta[facing={f}]', 7: f'observer[facing={f},powered={tf[a]}]',
        8: f"note_block[instrument={['harp','basedrum','hat','bass'][c>>10&3]},note={c>>12&31},powered={tf[a]}]", 9: f'redstone_lamp[lit={tf[a]}]',
        10: f"{'sticky_' * b}piston[extended={tf[a]},facing={f}]", 11: f"piston_head[facing={f},short={tf[a]},type={['normal','sticky'][b]}]",
        12: f"moving_piston[facing={f},type={['normal','sticky'][b]}]", 13: f"iron_trapdoor[facing={f},half={['bottom','top'][b]},open={tf[o]},powered={tf[a]}]"}[t]
def one(case, n=150):
    d = 'cases/' + case
    old = subprocess.run(['engine/c/umcases', d + '/start.txt', d + '/trigger.txt', str(n)], capture_output=True, text=True).stdout.splitlines()
    new = subprocess.run(['target/release/fly', '--trace', '--ticks', str(n), d], capture_output=True, text=True).stdout.splitlines()
    ticks, cur = [], None
    for l in new[1:]:
        if l.startswith('t '):
            if ':' in l: ticks.append(l); break
            cur = set(); ticks.append(cur)
        else: x, y, z, c = l.split(); cur.add((int(x), int(y), int(z), name(int(c))))
    for t, l in enumerate(old[1:]):
        l = json.loads(re.sub(r',"log":.*$', '}', l))
        if l['oos']: return case, f'old stops at {t}: {l["oos"]}, new: {ticks[t] if isinstance(ticks[t], str) else "goes on"}'
        if t >= len(ticks) or isinstance(ticks[t], str): return case, f'new stops at {t}'
        if {tuple(b) for b in l['blocks']} != ticks[t]: return case, f'DIFFERENT at tick {t}'
    return case, None
with ThreadPoolExecutor(8) as ex: res = list(ex.map(one, sorted(os.listdir('cases'))))
bad = [r for r in res if r[1]]
print(len(res) - len(bad), 'of', len(res), 'the same'); [print(' ', *b) for b in bad]
