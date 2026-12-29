"""The catalog of known Java machines, out of a copy of fmdb: catalog/index.tsv and a machine (blocks and what starts them) per way in which it flies.
   python3 py/update_catalog.py [FMDB]     only reads there, writes only catalog/ here"""
import json, os, shutil, sqlite3, subprocess, sys, tempfile, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import decode, litematic
SRC = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else '../fmdb')
OUT, ENGINE, MOST = 'catalog', 'Java 26.3 (dryhb C)', 6000
# fmdb's names for blocks that do nothing. A wall (or glass pane) is pushed like glass, but changes when its neighbours do: the engine here does not know that.
SAME = {'cobblestone': 'sandstone', 'orange_glazed_terracotta': 'cyan_glazed_terracotta'}
FIELDS = ['id', 'mode', 'file', 'x', 'y', 'z', 'cycle', 'pl', 'pinhole', 'in26', 'pl26', 'blocks', 'size', 'since', 'date', 'by', 'kinds', 'note', 'name', 'source']

def step(s):
    p = '%d %d %d' % tuple(s['pos']); at = 'at %d ' % s['tick'] if s['tick'] else ''
    if s['action'] == 'power': return at + 'power %s %d' % (p, s['duration'])
    return at + ('extend ' if s.get('pulse') else 'update ') + p

def main():
    # immutable: sqlite writes nothing next to the file
    db = sqlite3.connect('file:%s/data/fmdb.sqlite3?mode=ro&immutable=1' % SRC, uri=True); db.row_factory = sqlite3.Row
    people = {r['id']: r['display_name'] or r['dc_name'] or r['mc_name'] or r['youtube_name'] or r['dc_username'] or '?' for r in db.execute('select * from designers')}
    rows, left = [], []
    shutil.rmtree(OUT + '/machines', ignore_errors=True); os.makedirs(OUT + '/machines')
    with tempfile.TemporaryDirectory() as tmp:
        for r in db.execute('select *, json(movement_modes) modes, json(designers) who, json(block_palette) palette from flying_machines order by id').fetchall():
            modes, starts = json.loads(r['modes']), json.loads(r['optimization_json'] or '{}').get('starting_sequence') or []
            real = (json.loads(r['engine_results'] or '{}').get(ENGINE) or {}).get('modes') or []
            kinds = {p['block'].split(':')[1] for p in json.loads(r['palette'])}
            lines, note = None, ''
            if r['block_count'] > MOST: note = 'too large'
            else:
                path = tmp + '/m.litematic'; open(path, 'wb').write(r['viewer'])
                blocks = litematic.read(path); assert len(blocks) == r['block_count'], r['id']
                try: lines = [decode.line(x, y, z, SAME.get(n, n), p) for x, y, z, n, p in blocks]
                except Exception as e: note = str(e)
            if 'cobblestone_wall' in kinds and 'cobblestone_wall' in SAME: note = (note + '; walls as glass').strip('; ')
            for k, mode in enumerate(modes):
                file, why = '-', note
                if lines:
                    file = 'FM-%d%s.txt' % (r['id'], '.%d' % (k + 1) if len(modes) > 1 else '')
                    trigger = [step(s) for s in starts[k]] if k < len(starts) else []
                    if not trigger: why = (why + '; no start given').strip('; ')
                    open('%s/machines/%s' % (OUT, file), 'w').write('\n'.join(lines + trigger) + '\n')
                same = [m for m in real if (m['x'], m['y'], m['z'], m['cycle_gt']) == (mode['x'], mode['y'], mode['z'], mode.get('cycle_gt'))]
                rows.append([r['id'], k + 1, file, mode['x'], mode['y'], mode['z'], mode.get('cycle_gt') or 0, mode.get('minimal_push_limit') or 0, mode.get('pinhole_size') or 0,
                    'yes' if same else 'no', same[0].get('minimal_push_limit') or 0 if same else 0, r['block_count'], '%dx%dx%d' % (r['size_x'], r['size_y'], r['size_z']),
                    r['assumed_mcje_version_support'] or '?', time.strftime('%Y-%m-%d', time.gmtime(r['creation_date'])) if r['creation_date'] is not None else '?',
                    ', '.join(people.get(i, '?') for i in json.loads(r['who'])) or '?', ' '.join(sorted(kinds)), why, r['name'], r['source_url'] or '-'])
    clean = lambda v: ' '.join(str(v).split()) or '-'
    open(OUT + '/index.tsv', 'w').write('\n'.join('\t'.join(map(clean, one)) for one in [FIELDS] + rows) + '\n')
    commit = subprocess.run(['git', '--no-optional-locks', '-C', SRC, 'rev-parse', 'HEAD'], capture_output=True, text=True).stdout.strip() or '?'
    open(OUT + '/README.md', 'w').write(README % commit)
    print(len({r[0] for r in rows}), 'machines,', len(rows), 'ways to fly,', sum(r[2] != '-' for r in rows), 'files')

README = """# Known Java machines

Out of [Flying Machine DB](https://github.com/KK-mp4/fmdb) (fmdb, AGPL-3.0; the machines are by the people named in `index.tsv`), commit `%s`.
Written by `py/update_catalog.py`; do not edit by hand.

- `index.tsv`: a line for each way (mode) in which a machine flies: how far (x y z) in a cycle of so many gt, `pl` the push limit that it needs, `in26` whether fmdb
  saw the same in its 26.3 engine and `pl26` the push limit there, and who made it.
- `machines/FM-ID.txt` (`FM-ID.MODE.txt` if there are several modes): the blocks, then what starts it (`jsim::Trigger`; "at 3 .." is 3 gt later).

`graph-construct catalog` lists them, `graph-construct catalog --check` flies them in the engine. Every command that takes a flyer also takes `FM-2` or `FM-407.2`.
"""
main()
