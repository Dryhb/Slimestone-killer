// A .litematic, .layout or machine .txt file to a machine of the page. All of it runs in the browser: the file goes nowhere.
import { read } from './vendor/nbtify/index.js';

const MOST_FILE = 1 << 20, MOST_BLOCKS = 500, MOST_VOLUME = 1 << 20, SECONDS = 120;
const PLAIN = { true: '1', false: '0' };

// A block of a litematic as a machine file has it (see jsim/src/lib.rs).
function line(name, props) {
  if (name === 'piston' || name === 'sticky_piston') return `piston sticky=${+(name === 'sticky_piston')} facing=${props.facing} extended=${+(props.extended === 'true')}`;
  if (name === 'piston_head') return `piston_head sticky=${+(props.type === 'sticky')} facing=${props.facing} short=0`;
  if (name.endsWith('_glazed_terracotta')) name = 'cyan_glazed_terracotta';
  const more = Object.entries(props).map(([k, v]) => `${k}=${PLAIN[v] ?? v}`).filter(p => /^\w+=\w+$/.test(p));
  return [name.replace(/\W/g, ''), ...more].join(' ');
}

// The blocks of a litematic as a machine file, and what the file says it is. NBT is read by nbtify.
export async function litematic(bytes) {
  const root = (await read(bytes, { endian: 'big', compression: 'gzip' })).data;
  const lines = [];
  let volume = 0;
  for (const region of Object.values(root.Regions)) {
    const size = ['x', 'y', 'z'].map(a => +region.Size[a]);
    // A negative size counts from the other corner.
    const corner = ['x', 'y', 'z'].map((a, i) => +region.Position[a] + Math.min(size[i] + 1, 0));
    const [w, h, d] = size.map(Math.abs);
    const palette = region.BlockStatePalette, longs = region.BlockStates;
    const bits = Math.max(2, 32 - Math.clz32(palette.length - 1));
    volume += w * h * d;
    if (volume > MOST_VOLUME) throw new Error('the schematic is too large');
    if (w * h * d * bits > longs.length * 64) throw new Error('the block list is too short');
    for (let i = 0; i < w * h * d; i++) {
      const word = Math.floor(i * bits / 64), shift = i * bits % 64;
      let value = BigInt.asUintN(64, longs[word]) >> BigInt(shift);
      if (shift + bits > 64) value |= BigInt.asUintN(64, longs[word + 1]) << BigInt(64 - shift);
      const state = palette[Number(BigInt.asUintN(bits, value))];
      const name = String(state.Name).replace('minecraft:', '');
      if (name === 'air' || name === 'cave_air' || name === 'void_air') continue;
      const at = [i % w, Math.floor(i / (w * d)), Math.floor(i / w) % d].map((v, a) => v + corner[a]);
      const props = Object.fromEntries(Object.entries(state.Properties ?? {}).map(([k, v]) => [k, String(v)]));
      lines.push(`${at.join(' ')} ${line(name, props)}`);
      if (lines.length > MOST_BLOCKS) throw new Error(`more than ${MOST_BLOCKS} blocks`);
    }
  }
  const about = root.Metadata ?? {};
  return { text: lines.join('\n') + '\n', note: ['Name', 'Author'].map(k => String(about[k] ?? '')).filter(Boolean).join(', by ') };
}

// Other people's words end up in the page: only harmless characters stay.
const clean = (text, most) => text.replace(/[^A-Za-z0-9 _.,()+-]/g, '').slice(0, most).trim();

const REPOSITORY = 'https://github.com/Dryhb/Slimestone-killer';
// A longer address is refused by GitHub.
const MOST_ADDRESS = 6000;

// What proposing machines needs: GitHub's page for a new file, filled in if it is small enough for an address. Whoever saves it there makes a
// pull request from their own account. Several machines go into one `.bundle`, each under a line "=== NAME.txt".
export function proposal(list) {
  const [x] = list, one = list.length === 1;
  const file = `search/imported/${x.name}${one ? `.${x.source.ending}` : `_and_${list.length - 1}_more.bundle`}`;
  const text = one ? x.source.text : list.map(y => `=== ${y.name}.${y.source.ending}\n${y.source.text}`).join('');
  const address = `${REPOSITORY}/new/main?filename=${encodeURIComponent(file)}`;
  const full = `${address}&value=${encodeURIComponent(text)}`;
  const fits = full.length <= MOST_ADDRESS;
  return { file, text, lines: text.split('\n').length - 1, fits, address: fits ? full : address };
}

export async function importMachine(file) {
  if (file.size > MOST_FILE) throw new Error('the file is larger than 1 MB');
  const dot = file.name.lastIndexOf('.'), ending = file.name.slice(dot + 1).toLowerCase();
  if (!['litematic', 'layout', 'txt'].includes(ending)) throw new Error('choose a .litematic, .layout or machine .txt file');
  let text, note = '';
  if (ending === 'litematic') {
    ({ text, note } = await litematic(new Uint8Array(await file.arrayBuffer())).catch(e => { throw new Error(`not a litematic that can be read (${e.message})`); }));
  } else text = await file.text();
  const name = file.name.slice(0, dot).replace(/[^A-Za-z0-9_.-]+/g, '_').slice(0, 60).replace(/^[_.]+|[_.]+$/g, '') || 'imported';
  note = clean(note || `imported from ${file.name}`, 120);

  // What would be added to the database: the machine without any comment, under one line that says what it is.
  const ext = ending === 'layout' ? 'layout' : 'txt';
  const source = { ending: ext, text: `# ${note}\n${text.split('\n').filter(l => l.trim() && !l.trim().startsWith('#')).join('\n')}\n` };

  // The engine gets its own thread, so that the page stays alive and a search that does not end can be stopped.
  const worker = new Worker(new URL('./import-worker.js', import.meta.url), { type: 'module' });
  let timer;
  try {
    const machine = await new Promise((done, fail) => {
      timer = setTimeout(() => fail(new Error('the engine needed more than 2 minutes')), SECONDS * 1000);
      worker.onmessage = ({ data }) => data.error ? fail(new Error(data.error)) : done(data.machine);
      worker.onerror = () => fail(new Error('the engine did not start in this browser'));
      worker.postMessage({ file: `machine.${ext}`, text, name, note });
    });
    return { ...machine, source };
  } finally {
    clearTimeout(timer);
    worker.terminate();
  }
}
