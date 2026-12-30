// Multi-version client-side Litematica (.litematic) schematic exporter for Slimestone machines.
// Supports Minecraft Java 1.12.2 (v4) through 1.13.2-1.17.1 (v5), 1.18.2-1.20.4 (v6), and 1.20.6-26.3 (v7).
// Zero dependencies: encodes Java Edition NBT + LitematicaBitArray + browser gzip CompressionStream.

const DIR_NAMES = ['east', 'west', 'up', 'down', 'south', 'north'];

export const LITEMATIC_VERSIONS = [
  { id: '26.3',   label: 'MC 26.3 (v7)',   dataVersion: 5136, litematicVersion: 7, subVersion: 1,    minHoney: true },
  { id: '1.21.4', label: 'MC 1.21.4 (v7)', dataVersion: 4189, litematicVersion: 7, subVersion: 1,    minHoney: true },
  { id: '1.21.1', label: 'MC 1.21.1 (v7)', dataVersion: 3955, litematicVersion: 7, subVersion: 1,    minHoney: true },
  { id: '1.20.6', label: 'MC 1.20.6 (v7)', dataVersion: 3839, litematicVersion: 7, subVersion: 1,    minHoney: true },
  { id: '1.20.4', label: 'MC 1.20.4 (v6)', dataVersion: 3700, litematicVersion: 6, subVersion: 1,    minHoney: true },
  { id: '1.19.4', label: 'MC 1.19.4 (v6)', dataVersion: 3337, litematicVersion: 6, subVersion: 1,    minHoney: true },
  { id: '1.18.2', label: 'MC 1.18.2 (v6)', dataVersion: 2975, litematicVersion: 6, subVersion: 1,    minHoney: true },
  { id: '1.17.1', label: 'MC 1.17.1 (v5)', dataVersion: 2730, litematicVersion: 5, subVersion: null, minHoney: true },
  { id: '1.16.5', label: 'MC 1.16.5 (v5)', dataVersion: 2586, litematicVersion: 5, subVersion: null, minHoney: true },
  { id: '1.15.2', label: 'MC 1.15.2 (v5)', dataVersion: 2230, litematicVersion: 5, subVersion: null, minHoney: true },
  { id: '1.14.4', label: 'MC 1.14.4 (v5)', dataVersion: 1976, litematicVersion: 5, subVersion: null, minHoney: false },
  { id: '1.13.2', label: 'MC 1.13.2 (v5)', dataVersion: 1631, litematicVersion: 5, subVersion: null, minHoney: false },
  { id: '1.12.2', label: 'MC 1.12.2 (v4)', dataVersion: 1343, litematicVersion: 4, subVersion: null, minHoney: false },
];

export const DEFAULT_LITEMATIC_VERSION = '1.21.4';

export function getVersionSpec(versionId) {
  return LITEMATIC_VERSIONS.find(v => v.id === versionId) || LITEMATIC_VERSIONS.find(v => v.id === DEFAULT_LITEMATIC_VERSION);
}

export function machineUsesHoney(machine) {
  return machine.cells.some(c => c[0] === 'honey');
}

export function versionCompatibility(machine, versionId) {
  const spec = getVersionSpec(versionId);
  if (!spec.minHoney && machineUsesHoney(machine)) {
    return { ok: false, reason: `Uses honey blocks (requires MC ≥ 1.15.2)` };
  }
  return { ok: true, reason: '' };
}

// Minimal big-endian binary NBT writer
class NbtWriter {
  constructor() {
    this.buf = new Uint8Array(4096);
    this.view = new DataView(this.buf.buffer);
    this.len = 0;
    this.enc = new TextEncoder();
  }
  grow(n) {
    if (this.len + n <= this.buf.length) return;
    let cap = this.buf.length;
    while (cap < this.len + n) cap *= 2;
    const next = new Uint8Array(cap);
    next.set(this.buf.subarray(0, this.len));
    this.buf = next;
    this.view = new DataView(this.buf.buffer);
  }
  u8(v) { this.grow(1); this.buf[this.len++] = v & 0xff; }
  i16(v) { this.grow(2); this.view.setInt16(this.len, v, false); this.len += 2; }
  i32(v) { this.grow(4); this.view.setInt32(this.len, v, false); this.len += 4; }
  i64(v) { this.grow(8); this.view.setBigInt64(this.len, BigInt(v), false); this.len += 8; }
  u64(v) { this.grow(8); this.view.setBigUint64(this.len, BigInt(v), false); this.len += 8; }
  str(s) {
    const b = this.enc.encode(s);
    this.i16(b.length);
    this.grow(b.length);
    this.buf.set(b, this.len);
    this.len += b.length;
  }
  tag(type, name) { this.u8(type); this.str(name); }
  end() { this.u8(0); }
  tInt(name, v) { this.tag(3, name); this.i32(v); }
  tLong(name, v) { this.tag(4, name); this.i64(v); }
  tString(name, v) { this.tag(8, name); this.str(v); }
  tCompound(name, fn) { this.tag(10, name); fn(); this.end(); }
  tEmptyList(name, elemType = 10) { this.tag(9, name); this.u8(elemType); this.i32(0); }
  tLongArray(name, arr) {
    this.tag(12, name);
    this.i32(arr.length);
    for (const v of arr) this.u64(v);
  }
  bytes() { return this.buf.slice(0, this.len); }
}

function wordOffset(word, gt) {
  let d = 0;
  for (let i = 0; i < gt; i++) {
    if (word[i] === '1') d += 1;
    else if (word[i] === '-') d -= 1;
  }
  return d;
}

function pistonOffset(p, gt) {
  const back = p.back && p.back.length ? new Set(p.back) : null;
  let d = 0;
  for (const g of p.moves) {
    if (g < gt) d += back && back.has(g) ? -1 : 1;
  }
  return d;
}

function cellState(kind, face, spec) {
  const preFlattening = spec.dataVersion < 1631; // MC 1.12.2
  switch (kind) {
    case 'slime':
      return { Name: preFlattening ? 'minecraft:slime' : 'minecraft:slime_block' };
    case 'honey':
      if (!spec.minHoney) throw new Error(`Honey blocks are not supported in MC ${spec.id} (requires ≥ 1.15.2)`);
      return { Name: 'minecraft:honey_block' };
    case 'redstone':
      return { Name: 'minecraft:redstone_block' };
    case 'sandstone':
      return preFlattening
        ? { Name: 'minecraft:sandstone', Properties: { type: 'sandstone' } }
        : { Name: 'minecraft:sandstone' };
    case 'glass':
      return { Name: 'minecraft:glass' };
    case 'redstone_lamp':
      return preFlattening
        ? { Name: 'minecraft:redstone_lamp' }
        : { Name: 'minecraft:redstone_lamp', Properties: { lit: 'false' } };
    case 'note_block':
      return preFlattening
        ? { Name: 'minecraft:noteblock' }
        : { Name: 'minecraft:note_block', Properties: { instrument: 'harp', note: '0', powered: 'false' } };
    case 'iron_trapdoor':
      return preFlattening
        ? { Name: 'minecraft:iron_trapdoor', Properties: { facing: 'north', half: 'bottom', open: 'false' } }
        : { Name: 'minecraft:iron_trapdoor', Properties: { facing: 'north', half: 'bottom', open: 'false', powered: 'false', waterlogged: 'false' } };
    case 'terracotta':
      return { Name: 'minecraft:cyan_glazed_terracotta', Properties: { facing: 'north' } };
    case 'observer':
      // In data.js `face` is the observer's output direction; Minecraft `facing` is the opposite (observed) face.
      return { Name: 'minecraft:observer', Properties: { facing: DIR_NAMES[(face & 7) ^ 1], powered: 'false' } };
    case 'idle': {
      const sticky = face >= 6;
      const dir = face % 6;
      return { Name: sticky ? 'minecraft:sticky_piston' : 'minecraft:piston', Properties: { extended: 'false', facing: DIR_NAMES[dir] } };
    }
    default:
      return { Name: 'minecraft:stone' };
  }
}

function pistonState(sticky, face) {
  return {
    Name: sticky ? 'minecraft:sticky_piston' : 'minecraft:piston',
    Properties: { extended: 'false', facing: DIR_NAMES[face] },
  };
}

function blocksAtTick(machine, gt, spec) {
  const segDx = machine.words.map(w => wordOffset(w, gt));
  const pistDx = machine.pistons.map(p => pistonOffset(p, gt));
  const out = [];
  const seen = new Set();
  let overlap = false;
  const add = (x, y, z, state) => {
    const k = `${x},${y},${z}`;
    if (seen.has(k)) overlap = true;
    seen.add(k);
    out.push({ x, y, z, state });
  };
  for (const [kind, seg, face, x, y, z] of machine.cells) {
    add(x + segDx[seg], y, z, cellState(kind, face, spec));
  }
  for (let i = 0; i < machine.pistons.length; i++) {
    const p = machine.pistons[i];
    add(p.at[0] + pistDx[i], p.at[1], p.at[2], pistonState(p.sticky, p.face));
  }
  for (const u of machine.updaters || []) {
    const dx = pistDx[u.of] || 0;
    add(u.at[0] + dx, u.at[1], u.at[2], pistonState(u.sticky, u.face));
  }
  return { blocks: out, overlap };
}

function pickBestTick(machine, preferTick, spec) {
  if (Number.isInteger(preferTick)) {
    const gt = ((preferTick % machine.c) + machine.c) % machine.c;
    const res = blocksAtTick(machine, gt, spec);
    if (!res.overlap) return { gt, blocks: res.blocks };
  }
  for (let gt = 0; gt < machine.c; gt++) {
    const res = blocksAtTick(machine, gt, spec);
    if (!res.overlap) return { gt, blocks: res.blocks };
  }
  return { gt: 0, blocks: blocksAtTick(machine, 0, spec).blocks };
}

function stateKey(s) {
  if (!s.Properties) return s.Name;
  const props = Object.keys(s.Properties).sort().map(k => `${k}=${s.Properties[k]}`).join(',');
  return `${s.Name}[${props}]`;
}

export function buildLitematicNbt(machine, preferTick = 0, versionId = DEFAULT_LITEMATIC_VERSION) {
  const spec = getVersionSpec(versionId);
  const compat = versionCompatibility(machine, spec.id);
  if (!compat.ok) throw new Error(compat.reason);

  const { gt, blocks } = pickBestTick(machine, preferTick, spec);
  if (!blocks.length) throw new Error('Machine has no blocks');

  let minX = Infinity, minY = Infinity, minZ = Infinity;
  let maxX = -Infinity, maxY = -Infinity, maxZ = -Infinity;
  for (const b of blocks) {
    if (b.x < minX) minX = b.x;
    if (b.y < minY) minY = b.y;
    if (b.z < minZ) minZ = b.z;
    if (b.x > maxX) maxX = b.x;
    if (b.y > maxY) maxY = b.y;
    if (b.z > maxZ) maxZ = b.z;
  }
  const sizeX = maxX - minX + 1;
  const sizeY = maxY - minY + 1;
  const sizeZ = maxZ - minZ + 1;
  const volume = sizeX * sizeY * sizeZ;

  // Palette: index 0 is always minecraft:air
  const palette = [{ Name: 'minecraft:air' }];
  const palIdx = new Map([['minecraft:air', 0]]);
  const grid = new Uint32Array(volume);
  let nonAir = 0;
  for (const b of blocks) {
    const k = stateKey(b.state);
    let id = palIdx.get(k);
    if (id === undefined) {
      id = palette.length;
      palette.push(b.state);
      palIdx.set(k, id);
    }
    const lx = b.x - minX, ly = b.y - minY, lz = b.z - minZ;
    const idx = (ly * sizeZ + lz) * sizeX + lx;
    if (grid[idx] === 0) nonAir++;
    grid[idx] = id;
  }

  // LitematicaBitArray: tightly packed across 64-bit long boundaries, min 2 bits per block
  const bits = Math.max(2, Math.ceil(Math.log2(palette.length)));
  const bitsBig = BigInt(bits);
  const longCount = Math.ceil((volume * bits) / 64);
  const longs = new Array(longCount).fill(0n);
  const MASK64 = 0xffffffffffffffffn;
  for (let i = 0; i < volume; i++) {
    const v = BigInt(grid[i]);
    if (v === 0n) continue;
    const startBit = BigInt(i) * bitsBig;
    const startLong = Number(startBit >> 6n);
    const bitOffset = startBit & 63n;
    longs[startLong] |= (v << bitOffset) & MASK64;
    if (bitOffset + bitsBig > 64n) {
      longs[startLong + 1] |= v >> (64n - bitOffset);
    }
  }

  const now = BigInt(Date.now());
  const spd = (20 * machine.steps / machine.c).toFixed(2);
  const desc = `${machine.note} · ${spd} b/s (${machine.steps} in ${machine.c} gt) · ${machine.pl || `PL${machine.limit}?`} · flies +X (gt ${gt}, MC ${spec.id})`;

  const w = new NbtWriter();
  w.tCompound('', () => {
    w.tInt('MinecraftDataVersion', spec.dataVersion);
    w.tInt('Version', spec.litematicVersion);
    if (spec.subVersion !== null) {
      w.tInt('SubVersion', spec.subVersion);
    }
    w.tCompound('Metadata', () => {
      w.tString('Author', 'Slimestone');
      w.tString('Description', desc);
      w.tCompound('EnclosingSize', () => {
        w.tInt('x', sizeX);
        w.tInt('y', sizeY);
        w.tInt('z', sizeZ);
      });
      w.tString('Name', machine.name);
      w.tInt('RegionCount', 1);
      w.tLong('TimeCreated', now);
      w.tLong('TimeModified', now);
      w.tInt('TotalBlocks', nonAir);
      w.tInt('TotalVolume', volume);
    });
    w.tCompound('Regions', () => {
      w.tCompound(machine.name, () => {
        w.tCompound('Position', () => { w.tInt('x', 0); w.tInt('y', 0); w.tInt('z', 0); });
        w.tCompound('Size', () => { w.tInt('x', sizeX); w.tInt('y', sizeY); w.tInt('z', sizeZ); });
        w.tag(9, 'BlockStatePalette');
        w.u8(10);
        w.i32(palette.length);
        for (const entry of palette) {
          w.tString('Name', entry.Name);
          if (entry.Properties && Object.keys(entry.Properties).length) {
            w.tCompound('Properties', () => {
              for (const [k, val] of Object.entries(entry.Properties)) {
                w.tString(k, val);
              }
            });
          }
          w.end();
        }
        w.tLongArray('BlockStates', longs);
        w.tEmptyList('Entities', 10);
        w.tEmptyList('TileEntities', 10);
        w.tEmptyList('PendingBlockTicks', 10);
        if (spec.litematicVersion >= 5) {
          w.tEmptyList('PendingFluidTicks', 10);
        }
      });
    });
  });

  return { nbt: w.bytes(), gt, size: [sizeX, sizeY, sizeZ], blockCount: nonAir, spec };
}

export async function exportLitematic(machine, preferTick = 0, versionId = DEFAULT_LITEMATIC_VERSION) {
  const { nbt, gt, size, blockCount, spec } = buildLitematicNbt(machine, preferTick, versionId);
  if (typeof CompressionStream === 'undefined') {
    throw new Error('Browser does not support CompressionStream(gzip)');
  }
  const stream = new Blob([nbt]).stream().pipeThrough(new CompressionStream('gzip'));
  const blob = await new Response(stream, { headers: { 'Content-Type': 'application/octet-stream' } }).blob();
  const safeName = machine.name.replace(/[^a-zA-Z0-9._-]+/g, '_');
  const filename = `${safeName}_mc${spec.id}.litematic`;
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 4000);
  return { filename, gt, size, blockCount, bytes: blob.size, version: spec.id, litematicVersion: spec.litematicVersion };
}
