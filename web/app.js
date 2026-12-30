// Slimestone Java Flyer & Carry Graph Viewer
// Combines the Bedrock inspector layout (split 3D + graph, sidebar, display popover, bank w/ chart)
// with the quick site's toggleable per-node (A/B/C/...) coloring and bottom gt timing table.

import { exportLitematic, LITEMATIC_VERSIONS, DEFAULT_LITEMATIC_VERSION, versionCompatibility } from './litematic.js';
import { importMachine, proposal } from './import.js';

const $ = id => document.getElementById(id);
const D = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];
const NODE_HUES = [135, 265, 195, 330, 82, 228, 295, 165, 38, 12];
const nodeColor = s => `hsl(${NODE_HUES[s % NODE_HUES.length]} 62% ${56 + (s >> 3) % 2 * 10}%)`;
const nodeName = s => String.fromCharCode(65 + (s % 26)) + (s >= 26 ? Math.floor(s / 26) : '');
const MC_COLORS = {
  slime: '#73c258',
  honey: '#d9982c',
  redstone: '#c62c22',
  observer: '#6d7072',
  sandstone: '#d8c893',
  redstone_lamp: '#8c5a32',
  note_block: '#7d4a36',
  iron_trapdoor: '#cfd4d8',
  glass: '#9fd0dc',
  terracotta: '#b8764a',
  idle: '#7a7568',
  piston: '#a98650',
  sticky: '#7fae62',
  updater: '#c474db',
};
const TAG_OPTIONS = [
  ['all', 'All'],
  ['own', 'Ours'],
  ['search', 'Search'],
  ['catalog', 'Catalog'],
  ['Pingu-compute', 'Pingu-compute'],
  ['imported', 'Imported'],
  ['updaters', 'Updaters'],
  ['0-tick', '0-tick'],
  ['sticky-push', 'Sticky push'],
  ['backward', 'Backward'],
  ['flies', 'Flies'],
  ['clean', '0 problems'],
];

const PREF_KEY = 'slimestone_viewer_prefs_v1';
const defaultPrefs = {
  colorPerNode: true,
  showTiming: true,
  showMoves: true,
  showHeaviest: true,
  showLength: false,
  showGrid: true,
  showUpdaters: true,
  showLabels: false,
  showArrow: true,
  settingsOpen: true,
  rate: 6,
  layout: 'circle',
  lock: false,
  showMode: 'both',
  litematicVersion: DEFAULT_LITEMATIC_VERSION,
};
let prefs = { ...defaultPrefs };
try { Object.assign(prefs, JSON.parse(localStorage.getItem(PREF_KEY) || '{}')); } catch {}
const savePrefs = () => { try { localStorage.setItem(PREF_KEY, JSON.stringify(prefs)); } catch {} };

const speed = x => 20 * x.steps / x.c;
const blockCount = x => x.cells.length + x.pistons.length + x.updaters.length;
// Machines that were imported in this browser stay in it.
const IMPORT_KEY = 'slimestone_imports_v1';
let imported = [];
try { imported = JSON.parse(localStorage.getItem(IMPORT_KEY) || '[]'); } catch {}
// Push limits as written (tools/src/pl.rs): PL12 is 12 or more, PL12# exactly 12, PL13-30 a range, dots make a list, 17+ ends a list that has no end.
// An import saved before this was written has no `pl`: only its lowest limit is known then.
const plOf = x => x.pl || `PL${x.limit}?`;
const runsAt = (x, n) => {
  const s = plOf(x);
  if (/^PL\d+\??$/.test(s)) return n >= x.limit;
  return s.slice(2).split('.').some(part => {
    const [a, b] = part.split('-').map(v => parseInt(v, 10));
    return part.endsWith('+') ? n >= a : b ? n >= a && n <= b : n === a;
  });
};
// A point of the chart holds machines with the same lowest limit, which need not work with the same higher ones.
const groupPl = g => new Set(g.items.map(plOf)).size === 1 ? plOf(g.rep) : `PL from ${g.pl}`;

MACHINES.push(...imported);
const PARETO_SET = new Set();
function computeGlobalPareto() {
  PARETO_SET.clear();
  const flying = MACHINES.filter(x => x.flies);
  for (const x of flying) {
    const sx = speed(x);
    const dominated = flying.some(o => o.limit <= x.limit && speed(o) >= sx - 1e-6 && (o.limit < x.limit || speed(o) > sx + 1e-6));
    if (!dominated) PARETO_SET.add(x);
  }
}
computeGlobalPareto();
const isPareto = x => PARETO_SET.has(x);
const hasTag = (x, tag) => {
  if (tag === 'all') return true;
  if (tag === 'flies') return x.flies;
  if (tag === 'clean') return x.problems === 0;
  return (x.tags || []).includes(tag);
};

// State
let m = null;
let t = 0;
let play = true;
let last = 0;
let yaw = 0.65;
let pitch = 0.48;
let zoom = 1;
let selectedSeg = null;
let hoverSeg = null;
let hoverArrow = null;
let bankTag = 'all';
let paretoSource = 'all';
let paretoSwap = false;
let paretoSelectedKey = null;
let customPos = {};
let graphPan = { x: 0, y: 0, scale: 1 };
let dragNode = null;
let panning = null;
let lastTickInt = -1;

// Precomputed signed cumulative displacement for a word with '1' (+1) and '-' (-1)
function wordMoves(w) {
  const out = [];
  for (let i = 0; i < w.length; i++) {
    if (w[i] === '1') out.push([i, 1]);
    else if (w[i] === '-') out.push([i, -1]);
  }
  return out;
}
function signedFar(moves, c, now) {
  let d = 0;
  for (const [g, dir] of moves) {
    d += dir * (Math.max(0, Math.min(1, (now - g) / 2)) + Math.min(1, (now - g + c) / 2) - 1);
  }
  return d;
}
function pistonMoves(p) {
  const back = new Set(p.back || []);
  return p.moves.map(g => [g, back.has(g) ? -1 : 1]);
}
function pistonOut(p, c, now) {
  let r = 0;
  for (const [f, l] of p.shots) {
    for (const k of [-1, 0, 1]) {
      const a = now - f - k * c;
      if (a >= 0 && a <= l + 2) {
        r = Math.max(r, l === 0 ? (a < 1 ? a : 2 - a) * 0.65 : a < l ? Math.min(1, a / 2) : Math.min(1, l / 2) * (1 - (a - l) / 2));
      }
    }
  }
  return r;
}

// UI synchronization for preferences
function syncPrefs() {
  const map = {
    'color-per-node': 'colorPerNode',
    'show-timing': 'showTiming',
    'show-moves': 'showMoves',
    'show-heaviest': 'showHeaviest',
    'show-length': 'showLength',
    'show-grid': 'showGrid',
    'show-updaters': 'showUpdaters',
    'show-labels': 'showLabels',
    'show-arrow': 'showArrow',
  };
  for (const [id, key] of Object.entries(map)) {
    $(id).checked = prefs[key];
    document.querySelectorAll(`[data-mirror="${id}"]`).forEach(el => { el.checked = prefs[key]; });
  }
  $('timing-dock').hidden = !prefs.showTiming;
  $('page').classList.toggle('no-settings', !prefs.settingsOpen);
  $('toggle-colors').classList.toggle('active', prefs.colorPerNode);
  $('toggle-colors').setAttribute('aria-pressed', prefs.colorPerNode);
  $('toggle-timing').classList.toggle('active', prefs.showTiming);
  $('toggle-timing').setAttribute('aria-pressed', prefs.showTiming);
  $('toggle-settings').classList.toggle('active', prefs.settingsOpen);
  $('rate').value = prefs.rate;
  $('rate-label').textContent = `${prefs.rate} gt/s`;
  $('layout').value = prefs.layout;
  $('hold').setAttribute('aria-pressed', prefs.lock);
  $('hold').classList.toggle('active', prefs.lock);
  const stage = $('stage');
  stage.classList.toggle('only-flyer', prefs.showMode === 'flyer');
  stage.classList.toggle('only-graph', prefs.showMode === 'graph');
  for (const mode of ['flyer', 'both', 'graph']) {
    const b = $(`shows-${mode}`);
    b.classList.toggle('active', prefs.showMode === mode);
    b.setAttribute('aria-pressed', prefs.showMode === mode);
  }
  savePrefs();
  if (m) {
    renderKey();
    renderGraph();
    renderTimingTable();
  }
}

function bindPref(id, key, after) {
  const apply = val => { prefs[key] = val; syncPrefs(); if (after) after(); };
  $(id).addEventListener('change', e => apply(e.target.checked));
  document.querySelectorAll(`[data-mirror="${id}"]`).forEach(el => {
    el.addEventListener('change', e => apply(e.target.checked));
  });
}

// Machine selection
function pick(x) {
  m = x;
  t = 0;
  lastTickInt = -1;
  selectedSeg = null;
  hoverSeg = null;
  hoverArrow = null;
  customPos = {};
  graphPan = { x: 0, y: 0, scale: 1 };
  $('scrub').max = m.c;
  $('scrub').value = 0;
  $('run-title').textContent = m.name;
  $('pl-fact').innerHTML = `<strong>${plOf(m)}</strong>`;
  $('speed-fact').innerHTML = `<strong>${speed(m).toFixed(2)}</strong> b/s`;
  const bestAtSpeed = Math.min(...MACHINES.filter(o => speed(o) >= speed(m) - 0.005).map(o => o.limit));
  const onPareto = isPareto(m);
  const bpl = $('bank-pl-fact');
  bpl.hidden = onPareto;
  bpl.innerHTML = bestAtSpeed < m.limit ? `best <strong>${plOf(MACHINES.find(o => speed(o) >= speed(m) - 0.005 && o.limit === bestAtSpeed))}</strong>` : `lightest`;
  const pbtn = $('open-pareto');
  pbtn.classList.toggle('pareto-gold', onPareto);
  pbtn.textContent = onPareto ? '★ Pareto' : 'Pareto';
  const st = $('status-fact');
  st.textContent = m.flies ? (m.problems === 0 ? 'flies · 0 problems' : `flies · ${m.problems} rule notes`) : `snapshot mismatch`;
  st.className = 'fact ' + (m.flies ? 'ok' : 'warn');
  $('machine-note').textContent = m.note;
  $('remove-import').hidden = !imported.includes(m);
  $('propose-import').hidden = !(imported.includes(m) && m.source);
  $('machine-meta').innerHTML = [
    ['Cycle', `${m.c} gt`],
    ['Steps', `${m.steps} block${m.steps === 1 ? '' : 's'}`],
    ['Speed', `${speed(m).toFixed(3)} b/s`],
    ['Push limit', plOf(m)],
    ['Segments', `${m.words.length}`],
    ['Blocks', `${blockCount(m)}`],
    ['Pistons', `${m.pistons.length}`],
    ['Updaters', `${m.updaters.length}`],
    ['Rule notes', `${m.problems}`],
  ].map(([k, v]) => `<div><span>${k}</span><span>${v}</span></div>`).join('');
  $('machine-tags').innerHTML = (onPareto ? `<span class="badge pareto">★ pareto</span>` : '') + (m.tags || []).map(tag => {
    const cls = tag === 'updaters' ? 'upd' : tag === 'backward' ? 'back' : tag === '0-tick' ? 'zero' : tag === 'sticky-push' ? 'leaf' : '';
    return `<span class="badge ${cls}">${tag}</span>`;
  }).join('');
  $('timing-summary').textContent = `${m.c} gt · ${m.words.length} segments · ${m.pistons.length} pistons`;
  $('graph-state').textContent = m.flies ? 'verified flying' : 'check rules';
  $('graph-state').className = m.flies ? 'ok' : 'warn';
  $('export-status').hidden = true;
  refreshVersionOptions();
  location.hash = encodeURIComponent(m.name);
  updateSegInfo();
  renderKey();
  renderGraph();
  renderTimingTable();
  if ($('bank-dialog').open) renderBankList();
}

function updateSegInfo() {
  if (selectedSeg == null || !m) {
    $('seg-info').textContent = 'Click a node in the graph to highlight its blocks and timing rows.';
    $('clear-seg').hidden = true;
    return;
  }
  const s = selectedSeg;
  const load = m.loads ? m.loads[s] : '?';
  const len = m.lengths ? m.lengths[s] : '?';
  const mat = m.slime ? (m.slime[s] ? 'slime' : 'honey') : 'glue';
  const cells = m.cells.filter(c => c[1] === s).length;
  $('seg-info').innerHTML = `<strong>Node ${nodeName(s)}</strong> (${mat})<br>Load: ${load} · Length: ${len} · Blocks: ${cells}<br>Word: <code>${m.words[s]}</code>`;
  $('clear-seg').hidden = false;
}

function renderKey() {
  const items = [
    [MC_COLORS.observer, 'observer (red: out)'],
    [MC_COLORS.redstone, 'redstone'],
    [MC_COLORS.piston, 'piston'],
    [MC_COLORS.sticky, 'sticky'],
    [MC_COLORS.updater, 'updater'],
  ];
  const tail = prefs.colorPerNode ? '<span>Glue colored per A/B/C…</span>' : '<span>Minecraft slime / honey colors</span>';
  $('key-float').innerHTML = items.map(([c, n]) => `<span><i style="background:${c}"></i>${n}</span>`).join('') + tail;
}

// Graph layout computation
function computeNodePositions() {
  const n = m.words.length;
  const W = 500, H = 400;
  const P = Array.from({ length: n }, (_, i) => [W / 2, H / 2]);
  if (n === 1) return P;
  if (prefs.layout === 'back' || prefs.layout === 'up') {
    const avgX = Array.from({ length: n }, (_, s) => {
      const xs = m.cells.filter(c => c[1] === s).map(c => c[3]);
      return xs.length ? xs.reduce((a, b) => a + b, 0) / xs.length : 0;
    });
    const avgY = Array.from({ length: n }, (_, s) => {
      const ys = m.cells.filter(c => c[1] === s).map(c => c[4]);
      return ys.length ? ys.reduce((a, b) => a + b, 0) / ys.length : 0;
    });
    const minX = Math.min(...avgX), maxX = Math.max(...avgX);
    const minY = Math.min(...avgY), maxY = Math.max(...avgY);
    const spanX = Math.max(1, maxX - minX), spanY = Math.max(1, maxY - minY);
    for (let i = 0; i < n; i++) {
      const fx = (avgX[i] - minX) / spanX - 0.5;
      const fy = (avgY[i] - minY) / spanY - 0.5;
      if (prefs.layout === 'back') P[i] = [W / 2 + fx * 300, H / 2 - fy * 220];
      else P[i] = [W / 2 + fy * 260, H / 2 - fx * 260];
    }
    return P;
  }
  if (prefs.layout === 'camera') {
    const avg = Array.from({ length: n }, (_, s) => {
      const cs = m.cells.filter(c => c[1] === s);
      if (!cs.length) return [0, 0, 0];
      return [0, 1, 2].map(a => cs.reduce((sum, c) => sum + c[3 + a], 0) / cs.length);
    });
    const mid = [0, 1, 2].map(a => (Math.min(...avg.map(p => p[a])) + Math.max(...avg.map(p => p[a]))) / 2);
    const cy = Math.cos(yaw), sy = Math.sin(yaw), cp = Math.cos(pitch), sp = Math.sin(pitch);
    const raw = avg.map(([x, y, z]) => {
      x -= mid[0]; y -= mid[1]; z -= mid[2];
      const a = x * cy + z * sy, b = -x * sy + z * cy;
      return [a, -(y * cp - b * sp)];
    });
    const span = Math.max(1, ...raw.map(([a, b]) => Math.max(Math.abs(a), Math.abs(b))));
    return raw.map(([a, b]) => [W / 2 + a / span * 155, H / 2 + b / span * 145]);
  }
  // Circle
  const r = Math.min(165, 70 + n * 24);
  for (let i = 0; i < n; i++) {
    const a = -Math.PI / 2 + 2 * Math.PI * i / n + (n === 2 ? Math.PI / 2 : 0);
    P[i] = [W / 2 + r * Math.cos(a), H / 2 + r * Math.sin(a)];
  }
  return P;
}

function getPositions() {
  const base = computeNodePositions();
  return base.map((p, i) => customPos[i] || p);
}

function graphEdges() {
  const map = new Map();
  for (const p of m.pistons) {
    const sources = p.by.length ? p.by : [p.victim];
    for (const s of sources) {
      const key = `${s}:${p.victim}:${p.pull ? 1 : 0}`;
      if (!map.has(key)) map.set(key, { s, v: p.victim, pull: p.pull, n: 0, shots: [] });
      const e = map.get(key);
      e.n += p.shots.length;
      e.shots.push(...p.shots);
    }
  }
  return [...map.values()];
}

function renderGraph() {
  if (!m) return;
  const svg = $('board');
  const W = 500, H = 400;
  const P = getPositions();
  const edges = graphEdges();
  const loads = m.loads || m.words.map(() => 0);
  const maxLoad = Math.max(0, ...loads);
  const focus = hoverSeg ?? selectedSeg;
  const activeArrow = hoverArrow;
  svg.classList.toggle('focused', focus != null || activeArrow != null);

  let o = `<defs>
    <marker id="hp" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="9" markerHeight="9" markerUnits="userSpaceOnUse" orient="auto-start-reverse"><path d="M0 0 8 4 0 8z" class="head push"/></marker>
    <marker id="hl" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="9" markerHeight="9" markerUnits="userSpaceOnUse" orient="auto-start-reverse"><path d="M0 0 8 4 0 8z" class="head pull"/></marker>
  </defs><g transform="translate(${graphPan.x} ${graphPan.y}) scale(${graphPan.scale})">`;

  const pairCount = {};
  const edgeOnSet = new Set();
  for (let i = 0; i < edges.length; i++) {
    const e = edges[i];
    if (e.s === e.v) continue;
    const isOn = activeArrow != null ? activeArrow === i : (focus == null || e.s === focus || e.v === focus);
    if (isOn) { edgeOnSet.add(e.s); edgeOnSet.add(e.v); }
    const a = P[e.s], b = P[e.v];
    const pk = e.s < e.v ? `${e.s},${e.v}` : `${e.v},${e.s}`;
    const idx = (pairCount[pk] = (pairCount[pk] ?? 0) + 1);
    const dx = b[0] - a[0], dy = b[1] - a[1], len = Math.hypot(dx, dy) || 1;
    const ux = dx / len, uy = dy / len, wx = -uy, wy = ux;
    const sign = e.s < e.v ? 1 : -1;
    const bend = sign * (22 * idx + (idx > 1 ? 14 : 0));
    const q = [(a[0] + b[0]) / 2 + wx * bend, (a[1] + b[1]) / 2 + wy * bend];
    const trim = (p, r) => {
      const vx = q[0] - p[0], vy = q[1] - p[1], d = Math.hypot(vx, vy) || 1;
      return [p[0] + vx / d * r, p[1] + vy / d * r];
    };
    const A = trim(a, 29), B = trim(b, 31);
    const cls = ['arrow', e.pull ? 'pull' : 'push', isOn ? 'on' : '', activeArrow === i ? 'hover' : ''].filter(Boolean).join(' ');
    const lx = (A[0] + 2 * q[0] + B[0]) / 4 + wx * sign * 11;
    const ly = (A[1] + 2 * q[1] + B[1]) / 4 + wy * sign * 11 + 4;
    o += `<path data-arrow="${i}" class="${cls}" d="M${A[0].toFixed(1)} ${A[1].toFixed(1)}Q${q[0].toFixed(1)} ${q[1].toFixed(1)} ${B[0].toFixed(1)} ${B[1].toFixed(1)}" stroke-width="2.6" marker-end="url(#${e.pull ? 'hl' : 'hp'})"/>`;
    o += `<path data-arrow-hit="${i}" d="M${A[0].toFixed(1)} ${A[1].toFixed(1)}Q${q[0].toFixed(1)} ${q[1].toFixed(1)} ${B[0].toFixed(1)} ${B[1].toFixed(1)}" fill="none" stroke="transparent" stroke-width="14" style="cursor:pointer"/>`;
    const label = `${e.pull ? 'pull' : 'push'}${e.n > 1 ? ' ×' + e.n : ''}`;
    o += `<text class="count ${e.pull ? 'pull' : 'push'} ${isOn ? 'on' : ''}" x="${lx.toFixed(1)}" y="${ly.toFixed(1)}">${label}</text>`;
  }

  for (let i = 0; i < m.words.length; i++) {
    const [px, py] = P[i];
    const isOn = activeArrow != null ? edgeOnSet.has(i) : (focus == null || i === focus || edgeOnSet.has(i));
    const isHeaviest = prefs.showHeaviest && loads[i] === maxLoad && maxLoad > 0;
    const cls = ['body', isOn ? 'on' : '', isHeaviest ? 'heaviest' : '', selectedSeg === i ? 'selected' : ''].filter(Boolean).join(' ');
    const fill = prefs.colorPerNode ? nodeColor(i) : (m.slime && !m.slime[i] ? MC_COLORS.honey : '#1b312a');
    const ink = prefs.colorPerNode || (m.slime && !m.slime[i]) ? '#0d1512' : '#eaf2f3';
    o += `<g class="${cls}" data-seg="${i}" transform="translate(${px.toFixed(1)} ${py.toFixed(1)})">`;
    o += `<circle class="node" r="28" style="fill:${fill}"/>`;
    o += `<text class="name" y="${prefs.showMoves ? -4 : 1}" style="fill:${ink}">${nodeName(i)}</text>`;
    o += `<text class="load" y="${prefs.showMoves ? 10 : 15}" style="fill:${ink};opacity:.85">PL${loads[i]}</text>`;
    if (prefs.showMoves) {
      const c = m.c, bw = 42, bh = 5, x0 = -bw / 2, y0 = 15, cw = bw / c;
      o += `<rect class="behind" x="${x0 - 1}" y="${y0 - 1}" width="${bw + 2}" height="${bh + 2}" rx="2"/>`;
      o += `<rect class="rest" x="${x0}" y="${y0}" width="${bw}" height="${bh}" rx="1"/>`;
      const w = m.words[i];
      for (let k = 0; k < c; k++) {
        if (w[k] === '1' || w[k] === '-') {
          o += `<rect class="move${w[k] === '-' ? ' back' : ''}" x="${(x0 + k * cw).toFixed(2)}" y="${y0}" width="${Math.max(1.5, cw - 0.6).toFixed(2)}" height="${bh}" rx="0.5"/>`;
        }
      }
      o += `<rect class="now-dot" id="now-bar-${i}" x="${x0}" y="${y0 - 1}" width="2" height="${bh + 2}"/>`;
    }
    if (prefs.showLength && m.lengths) {
      o += `<text class="len-badge" x="26" y="-22">len ${m.lengths[i]}</text>`;
    }
    o += `</g>`;
  }

  o += `</g>`;
  svg.setAttribute('viewBox', `0 0 ${W} ${H}`);
  svg.innerHTML = o;

  svg.querySelectorAll('.body').forEach(el => {
    const s = +el.dataset.seg;
    el.addEventListener('pointerdown', e => {
      e.stopPropagation();
      const pt = svgPoint(svg, e);
      dragNode = { s, start: pt, orig: P[s].slice(), moved: false };
      svg.setPointerCapture(e.pointerId);
    });
  });
}

function svgPoint(svg, e) {
  const r = svg.getBoundingClientRect();
  const sx = (e.clientX - r.left) / r.width * 500;
  const sy = (e.clientY - r.top) / r.height * 400;
  return [(sx - graphPan.x) / graphPan.scale, (sy - graphPan.y) / graphPan.scale];
}

// Timing table (bottom dock, toggleable)
function renderTimingTable() {
  if (!m || !prefs.showTiming) return;
  const T = Array.from({ length: m.c }, (_, i) => i);
  let o = '<thead><tr><th>gt</th>' + T.map(k => `<th data-t="${k}">${k}</th>`).join('') + '</tr></thead><tbody>';
  m.words.forEach((w, s) => {
    const bg = prefs.colorPerNode ? nodeColor(s) : (m.slime && !m.slime[s] ? MC_COLORS.honey : MC_COLORS.slime);
    const hl = selectedSeg === s ? ' class="hl"' : '';
    const mat = m.slime && !m.slime[s] ? 'honey' : 'slime';
    o += `<tr${hl} data-seg-row="${s}"><th>${mat} ${nodeName(s)}</th>`;
    o += T.map(k => {
      const ch = w[k];
      if (ch === '1') return `<td data-t="${k}" style="background:${bg};color:#0d1412;font-weight:700">▸</td>`;
      if (ch === '-') return `<td data-t="${k}" style="background:${bg};color:#0d1412;font-weight:700;opacity:.85">◂</td>`;
      return `<td data-t="${k}"></td>`;
    }).join('') + '</tr>';
  });
  m.pistons.forEach((p, idx) => {
    const u = m.updaters.filter(u => u.of === idx).length;
    const lbl = `${p.by.map(nodeName).join('/')} ${p.pull ? 'pulls' : 'pushes'} ${nodeName(p.victim)}${p.leaves ? ' (sticky)' : ''}${u ? ' +' + u + ' upd' : ''}`;
    const hl = selectedSeg === p.victim ? ' class="hl"' : '';
    o += `<tr${hl}><th>${lbl}</th>`;
    o += T.map(k => {
      const f = p.shots.some(s => s[0] === k);
      const b = p.shots.some(s => (s[0] + s[1]) % m.c === k);
      if (f && b) return `<td data-t="${k}" class="zero-cell">0t</td>`;
      if (f) return `<td data-t="${k}" class="push-cell">out</td>`;
      if (b) return `<td data-t="${k}" class="${p.pull ? 'pull-cell' : ''}">in</td>`;
      return `<td data-t="${k}"></td>`;
    }).join('') + '</tr>';
  });
  o += '</tbody>';
  $('timing-table').innerHTML = o;
  $('timing-table').querySelectorAll('thead th[data-t]').forEach(th => {
    th.onclick = () => {
      play = false;
      $('play').textContent = '▶';
      t = +th.dataset.t;
      lastTickInt = -1;
    };
  });
  $('timing-table').querySelectorAll('tr[data-seg-row]').forEach(tr => {
    tr.querySelector('th').onclick = () => {
      const s = +tr.dataset.segRow;
      selectedSeg = selectedSeg === s ? null : s;
      updateSegInfo();
      renderGraph();
      renderTimingTable();
    };
  });
}

// 3D Canvas rendering
function draw3D() {
  const cv = $('canvas');
  const r = devicePixelRatio || 1;
  const w = cv.clientWidth, h = cv.clientHeight;
  if (!w || !h) return;
  if (cv.width !== w * r || cv.height !== h * r) { cv.width = w * r; cv.height = h * r; }
  const g = cv.getContext('2d');
  g.setTransform(r, 0, 0, r, 0, 0);
  g.clearRect(0, 0, w, h);

  const go = m.words.map(wordMoves);
  const drift = t * m.steps / m.c;
  const boxes = [];
  const addBox = (x, y, z, s, c, e = {}) => boxes.push({ x: x - drift, y, z, s, c, e });

  for (const [k, seg, f, x, y, z] of m.cells) {
    const dim = selectedSeg != null && seg !== selectedSeg;
    const isGlue = k === 'slime' || k === 'honey';
    const col = isGlue ? (prefs.colorPerNode ? nodeColor(seg) : MC_COLORS[k]) : MC_COLORS[k];
    const face = k === 'observer' ? f : k === 'idle' ? (f % 6) : null;
    const sticky = k === 'idle' && f >= 6;
    addBox(x + signedFar(go[seg], m.c, t), y, z, [1, 1, 1], col, { f: face, k, sticky, seg, dim, alpha: k === 'glass' ? 0.45 : isGlue ? 0.92 : 1 });
  }
  const addPiston = (p, x, y, z, f, col, sticky, isUpd) => {
    const dim = selectedSeg != null && p.victim !== selectedSeg;
    addBox(x, y, z, [1, 1, 1], col, { f, k: isUpd ? 'updater' : 'piston', sticky, dim, alpha: 1 });
    const o = pistonOut(p, m.c, t);
    if (o > 0.02) {
      const d = D[f];
      addBox(x + d[0] * (0.5 + o / 2), y + d[1] * (0.5 + o / 2), z + d[2] * (0.5 + o / 2), d.map(v => v ? o : 0.28), sticky ? '#7fae62' : '#c9ab74', { dim, alpha: 1 });
    }
  };
  for (const p of m.pistons) {
    addPiston(p, p.at[0] + signedFar(pistonMoves(p), m.c, t), p.at[1], p.at[2], p.face, MC_COLORS.piston, p.sticky, false);
  }
  if (prefs.showUpdaters) {
    for (const u of m.updaters) {
      const p = m.pistons[u.of];
      addPiston(p, u.at[0] + signedFar(pistonMoves(p), m.c, t), u.at[1], u.at[2], u.face, MC_COLORS.updater, u.sticky, true);
    }
  }

  const allPts = m.cells.map(c => c.slice(3)).concat(m.pistons.map(p => p.at), m.updaters.map(u => u.at));
  const minC = [0, 1, 2].map(i => Math.min(...allPts.map(a => a[i])));
  const maxC = [0, 1, 2].map(i => Math.max(...allPts.map(a => a[i])));
  const mid = [0, 1, 2].map(i => (minC[i] + maxC[i]) / 2);
  const size = Math.max(4, ...[0, 1, 2].map(i => maxC[i] - minC[i] + 3));
  const S = Math.min(w, h) / size * 0.72 * zoom;
  const cy = Math.cos(yaw), sy = Math.sin(yaw), cp = Math.cos(pitch), sp = Math.sin(pitch);
  const pr = (x, y, z) => {
    x -= mid[0]; y -= mid[1]; z -= mid[2];
    const a = x * cy + z * sy, b = -x * sy + z * cy;
    return [w / 2 + a * S, h / 2 - (y * cp - b * sp) * S, b * cp + y * sp];
  };

  // Moving floor grid + directional +x runway chevrons (world scrolls -x so flight direction +x is unmistakable)
  if (prefs.showGrid) {
    const gy = minC[1] - 0.6;
    const xBase = minC[0] - 4, xEnd = maxC[0] + 4;
    const z0 = Math.floor(minC[2] - 2), z1 = Math.ceil(maxC[2] + 2);
    const zMid = (z0 + z1) / 2;
    const scroll = drift % 1;
    // Cross-lines scrolling backward along -x
    g.strokeStyle = 'rgba(111,230,212,0.11)';
    g.lineWidth = 1;
    g.beginPath();
    for (let x = Math.floor(xBase); x <= Math.ceil(xEnd); x++) {
      const rx = x - scroll;
      const a = pr(rx, gy, z0), b = pr(rx, gy, z1);
      g.moveTo(a[0], a[1]); g.lineTo(b[0], b[1]);
    }
    for (let z = z0; z <= z1; z++) {
      const a = pr(xBase, gy, z), b = pr(xEnd, gy, z);
      g.moveTo(a[0], a[1]); g.lineTo(b[0], b[1]);
    }
    g.stroke();
    // Center +x guide rail
    g.strokeStyle = 'rgba(111,230,212,0.28)';
    g.lineWidth = 1.6;
    g.beginPath();
    const r0 = pr(xBase, gy, zMid), r1 = pr(xEnd, gy, zMid);
    g.moveTo(r0[0], r0[1]); g.lineTo(r1[0], r1[1]);
    g.stroke();
    // Scrolling forward chevrons (> > >) pointing +x on the floor
    const span = Math.max(2, Math.min(3, (z1 - z0) * 0.28));
    const cScroll = drift % 1;
    g.strokeStyle = 'rgba(111,230,212,0.34)';
    g.lineWidth = 1.8;
    g.beginPath();
    for (let x = Math.floor(xBase); x <= Math.ceil(xEnd); x++) {
      const tipX = x - cScroll;
      if (tipX < xBase - 0.5 || tipX > xEnd + 0.5) continue;
      const tip = pr(tipX, gy, zMid);
      const l = pr(tipX - 0.45, gy, zMid - span * 0.42);
      const rr = pr(tipX - 0.45, gy, zMid + span * 0.42);
      g.moveTo(l[0], l[1]); g.lineTo(tip[0], tip[1]); g.lineTo(rr[0], rr[1]);
    }
    g.stroke();
    // Floating background parallax ticks drifting backward (-x)
    g.fillStyle = 'rgba(160,220,215,0.20)';
    for (let i = 0; i < 16; i++) {
      const spanX = xEnd - xBase;
      const px = xBase + (((i * 2.37) - drift) % spanX + spanX) % spanX;
      const py = minC[1] + ((i * 1.73) % Math.max(3, maxC[1] - minC[1] + 2));
      const pz = z0 + ((i * 1.41) % Math.max(2, z1 - z0));
      const p = pr(px, py, pz);
      g.fillRect(p[0] - 5, p[1] - 0.75, 10, 1.5);
    }
  }

  const isPist = b => b.e.k === 'piston' || b.e.k === 'updater' || b.e.k === 'idle';
  boxes.sort((a, b) => pr(a.x, a.y, a.z)[2] - pr(b.x, b.y, b.z)[2]);
  for (const b of boxes) {
    g.globalAlpha = b.e.dim ? 0.16 : (b.e.alpha ?? 1);
    const piston = isPist(b);
    const faceDir = b.e.f;
    for (const [f, ax] of [[0, 0], [1, 0], [2, 1], [3, 1], [4, 2], [5, 2]]) {
      const n = D[f], v = (-n[0] * sy + n[2] * cy) * cp + n[1] * sp;
      if (v <= 0) continue;
      const q = [0, 1, 2].filter(i => i !== ax);
      const pt = (i, j, k = 0.48) => {
        const c = [b.x, b.y, b.z];
        c[ax] += n[ax] * 0.48 * b.s[ax];
        c[q[0]] += i * k * b.s[q[0]];
        c[q[1]] += j * k * b.s[q[1]];
        return pr(...c);
      };
      const quad = (u0, v0, u1, v1) => {
        g.beginPath();
        [[u0, v0], [u1, v0], [u1, v1], [u0, v1]].forEach(([i, j], z) => {
          const p = pt(i, j);
          z ? g.lineTo(p[0], p[1]) : g.moveTo(p[0], p[1]);
        });
        g.closePath();
      };
      const poly = k => {
        g.beginPath();
        [[-1, -1], [1, -1], [1, 1], [-1, 1]].forEach(([i, j], z) => {
          const p = pt(i, j, k);
          z ? g.lineTo(p[0], p[1]) : g.moveTo(p[0], p[1]);
        });
        g.closePath();
      };
      // Base face fill (pistons use stone body + wood/slime collar; updaters use subtle plum stone)
      poly(0.48);
      if (piston) {
        g.fillStyle = b.e.k === 'updater' ? '#7b5f8a' : '#7b8085';
      } else {
        g.fillStyle = b.c;
      }
      g.fill();

      // Rich per-face textures
      if (piston && faceDir != null) {
        const backDir = faceDir ^ 1;
        if (f === faceDir) {
          // Front face: bright slime pad (sticky) or warm oak head (normal)
          poly(0.48);
          g.fillStyle = b.e.sticky ? '#73c258' : '#d2b073';
          g.fill();
          poly(0.32);
          g.fillStyle = b.e.sticky ? '#95e272' : '#e8cf9b';
          g.fill();
          g.strokeStyle = b.e.sticky ? '#3d7d2e' : '#8b6a38';
          g.lineWidth = 1.2;
          g.stroke();
        } else if (f === backDir) {
          // Back face: distinct green border (sticky) or warm wood border (normal)
          poly(0.48);
          g.fillStyle = '#5e6267';
          g.fill();
          poly(0.38);
          g.strokeStyle = b.e.sticky ? '#7ee35d' : '#c99e57';
          g.lineWidth = 2.0;
          g.stroke();
          poly(0.22);
          g.fillStyle = '#3f4348';
          g.fill();
        } else {
          // Side face: stone base + bright front collar stripe (GREEN = sticky, OAK = normal)
          const pAxis = D[faceDir];
          const isQ0 = q[0] === 0 && pAxis[0] !== 0 || q[0] === 1 && pAxis[1] !== 0 || q[0] === 2 && pAxis[2] !== 0;
          const sgn = pAxis[isQ0 ? q[0] : q[1]];
          if (isQ0) {
            const u0 = sgn > 0 ? 0.16 : -0.48;
            const u1 = sgn > 0 ? 0.48 : -0.16;
            quad(u0 / 0.48, -1, u1 / 0.48, 1);
          } else {
            const v0 = sgn > 0 ? 0.16 : -0.48;
            const v1 = sgn > 0 ? 0.48 : -0.16;
            quad(-1, v0 / 0.48, 1, v1 / 0.48);
          }
          g.fillStyle = b.e.sticky ? '#7be05a' : '#d6b26f';
          g.fill();
          g.strokeStyle = b.e.sticky ? '#356b26' : '#7a5c2d';
          g.lineWidth = 0.9;
          g.stroke();
          // Subtle iron band stripe in the middle of piston body
          if (isQ0) {
            quad(-0.18, -0.98, 0.18, 0.98);
          } else {
            quad(-0.98, -0.18, 0.98, 0.18);
          }
          g.fillStyle = 'rgba(0,0,0,0.22)';
          g.fill();
        }
      } else if (b.e.k === 'observer' && faceDir != null) {
        if (f === faceDir) {
          // Output face: dark bezel + bright redstone dot
          poly(0.32);
          g.fillStyle = '#313438';
          g.fill();
          poly(0.16);
          g.fillStyle = '#ef3b2d';
          g.fill();
        } else if (f === (faceDir ^ 1)) {
          // Watched front face: crisp squinting observer "eyes"
          poly(0.38);
          g.fillStyle = '#484c50';
          g.fill();
          quad(-0.55, 0.05, -0.15, 0.35);
          g.fillStyle = '#cfd5da';
          g.fill();
          quad(0.15, 0.05, 0.55, 0.35);
          g.fillStyle = '#cfd5da';
          g.fill();
          quad(-0.35, -0.45, 0.35, -0.2);
          g.fillStyle = '#25282c';
          g.fill();
        }
      } else if (b.e.k === 'redstone') {
        poly(0.32);
        g.fillStyle = 'rgba(255,110,95,0.35)';
        g.fill();
      } else if (b.e.k === 'slime' || b.e.k === 'honey') {
        poly(0.28);
        g.fillStyle = 'rgba(255,255,255,0.18)';
        g.fill();
      }

      // Directional shading & crisp border
      poly(0.48);
      g.fillStyle = `rgba(0,0,0,${0.36 * (1 - v)})`;
      g.fill();
      g.strokeStyle = 'rgba(0,0,0,.48)';
      g.lineWidth = 1;
      g.stroke();
    }
    if (prefs.showLabels && (b.e.k === 'slime' || b.e.k === 'honey') && !b.e.dim) {
      const p = pr(b.x, b.y, b.z);
      g.globalAlpha = 0.9;
      g.font = 'bold 11px ui-monospace,monospace';
      g.fillStyle = '#0e161a';
      g.fillText(nodeName(b.e.seg), p[0] - 3, p[1] + 4);
    }
  }
  g.globalAlpha = 1;

  if (prefs.showArrow) {
    const a = pr(mid[0], mid[1], mid[2]), e = pr(mid[0] + 1, mid[1], mid[2]);
    const L = Math.hypot(e[0] - a[0], e[1] - a[1]) || 1;
    const ux = (e[0] - a[0]) / L, uy = (e[1] - a[1]) / L;
    g.strokeStyle = g.fillStyle = '#cfe2e5';
    g.lineWidth = 2;
    g.beginPath();
    g.moveTo(46 - ux * 18, h - 54 - uy * 18);
    g.lineTo(46 + ux * 18, h - 54 + uy * 18);
    g.stroke();
    g.beginPath();
    g.arc(46 + ux * 18, h - 54 + uy * 18, 3.5, 0, 7);
    g.fill();
    g.font = '11.5px system-ui,sans-serif';
    g.fillText('flies +x', 76, h - 50);
  }
}

// Pareto Frontier modal (Push Limit vs Speed)
const PARETO_SOURCES = [
  ['all', 'All'],
  ['own', 'Ours'],
  ['search', 'Search'],
  ['catalog', 'Catalog'],
  ['Pingu-compute', 'Pingu-compute'],
  ['imported', 'Imported'],
  ['0-tick', '0-tick'],
];

const clusterKey = x => `${x.limit}|${Math.round(speed(x) * 1000)}`;

function paretoFiltered() {
  const flyingOnly = $('pareto-flying').checked;
  const maxPlRaw = $('pareto-max-pl')?.value.trim();
  const maxSpdRaw = $('pareto-max-spd')?.value.trim();
  const maxPl = maxPlRaw ? Number(maxPlRaw) : Infinity;
  const maxSpd = maxSpdRaw ? Number(maxSpdRaw) : Infinity;
  return MACHINES.filter(x =>
    (!flyingOnly || x.flies)
    && hasTag(x, paretoSource)
    && (Number.isNaN(maxPl) || x.limit <= maxPl)
    && (Number.isNaN(maxSpd) || speed(x) <= maxSpd + 1e-6)
  );
}

function buildParetoData(list) {
  const map = new Map();
  for (const x of list) {
    const key = clusterKey(x);
    let g = map.get(key);
    if (!g) {
      g = { key, pl: x.limit, spd: speed(x), items: [], pareto: false };
      map.set(key, g);
    }
    g.items.push(x);
  }
  const rankKind = k => (k === 'own' ? 0 : k === 'search' ? 1 : 2);
  for (const g of map.values()) {
    g.items.sort((a, b) => a.problems - b.problems || blockCount(a) - blockCount(b) || rankKind(a.kind) - rankKind(b.kind) || a.name.localeCompare(b.name));
    g.rep = g.items[0];
    g.hasCurrent = g.items.includes(m);
  }
  const groups = [...map.values()];
  // Non-dominated: no other point has pl <= g.pl && spd >= g.spd with strict improvement
  const byPl = [...groups].sort((a, b) => a.pl - b.pl || b.spd - a.spd);
  const frontier = [];
  let maxSpd = -1;
  for (const g of byPl) {
    if (g.spd > maxSpd + 1e-6) {
      g.pareto = true;
      frontier.push(g);
      maxSpd = g.spd;
    }
  }
  return { groups, frontier };
}

function renderParetoFilters() {
  $('pareto-filters').replaceChildren(...PARETO_SOURCES.map(([id, label]) => {
    const b = document.createElement('button');
    b.type = 'button';
    b.textContent = label;
    b.classList.toggle('active', paretoSource === id);
    b.onclick = () => { paretoSource = id; renderParetoFilters(); renderPareto(); };
    return b;
  }));
}

function renderParetoSelection(groups, frontier) {
  let sel = groups.find(g => g.key === paretoSelectedKey);
  if (!sel && m) sel = groups.find(g => g.hasCurrent);
  if (!sel) sel = frontier[frontier.length - 1] || groups[0] || null;
  paretoSelectedKey = sel ? sel.key : null;

  const title = $('pareto-pick-title');
  const listEl = $('pareto-pick-list');
  if (!sel) {
    title.textContent = 'Selected Point';
    listEl.innerHTML = '<div class="note">No machines match this filter.</div>';
    return null;
  }
  title.innerHTML = `${groupPl(sel)} · ${sel.spd.toFixed(2)} b/s ${sel.pareto ? '<span class="badge zero">Pareto</span>' : ''}`;
  listEl.replaceChildren(...sel.items.map(x => {
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'pareto-engine' + (x === m ? ' current' : '') + (isPareto(x) ? ' pareto-card' : '');
    const tags = (x.tags || []).slice(0, 4).map(tag => {
      const cls = tag === 'updaters' ? 'upd' : tag === 'backward' ? 'back' : tag === '0-tick' ? 'zero' : tag === 'sticky-push' ? 'leaf' : '';
      return `<span class="badge ${cls}">${tag}</span>`;
    }).join('');
    btn.innerHTML = `<div class="pe-top"><span class="pe-name">${x.name}</span><span class="pe-open">${x === m ? 'Viewing' : 'View →'}</span></div>`
      + `<div class="pe-meta">${x.steps} in ${x.c} gt · ${blockCount(x)} blk · ${x.pistons.length} pist · ${x.words.length} seg</div>`
      + (tags ? `<div class="tags" style="display:flex;flex-wrap:wrap;gap:4px;margin-top:2px">${tags}</div>` : '');
    btn.onclick = () => { pick(x); $('pareto-dialog').close(); };
    return btn;
  }));
  return sel;
}

function renderParetoLadder(frontier) {
  $('pareto-step-count').textContent = `${frontier.length}`;
  $('pareto-ladder').replaceChildren(...frontier.map(g => {
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'pareto-step' + (g.key === paretoSelectedKey ? ' active' : '');
    btn.innerHTML = `<span class="st-pl">${groupPl(g)}</span>`
      + `<span style="min-width:0"><div class="st-spd">${g.spd.toFixed(2)} b/s <span style="color:var(--soft);font-weight:400">(${g.rep.steps}/${g.rep.c})</span></div><div class="st-nm">${g.rep.name}</div></span>`
      + `<span class="st-cnt">${g.items.length > 1 ? `×${g.items.length}` : `${blockCount(g.rep)}b`}</span>`;
    btn.onclick = () => {
      paretoSelectedKey = g.key;
      renderPareto();
    };
    btn.ondblclick = () => {
      pick(g.rep);
      $('pareto-dialog').close();
    };
    return btn;
  }));
}

function renderPareto() {
  const all = paretoFiltered();
  const { groups, frontier } = buildParetoData(all);
  const showDom = $('pareto-dominated').checked;
  const showLabels = $('pareto-labels').checked;
  // The fastest that really works with the game's push limit: one that needs exactly 9 or 10 does not.
  const best12 = all.filter(x => runsAt(x, 12)).sort((a, b) => speed(b) - speed(a))[0];
  const fastest = frontier.at(-1);
  $('pareto-summary').textContent = all.length
    ? `${all.length} engines · ${frontier.length} frontier steps` + (best12 ? ` · at push limit 12: ${speed(best12).toFixed(2)} b/s` : '') + (fastest ? ` · overall max ${fastest.spd.toFixed(2)} b/s (${groupPl(fastest)})` : '')
    : 'No matching engines';

  const sel = renderParetoSelection(groups, frontier);
  renderParetoLadder(frontier);

  const svg = $('pareto-svg');
  const tip = $('pareto-tip');
  tip.hidden = true;
  if (!groups.length) { svg.innerHTML = ''; return; }

  const W = 820, H = 500, pad = { l: 58, r: 28, t: 24, b: 48 };
  const maxPlRaw = $('pareto-max-pl')?.value.trim();
  const maxSpdRaw = $('pareto-max-spd')?.value.trim();
  const capPl = maxPlRaw ? Number(maxPlRaw) : NaN;
  const capSpd = maxSpdRaw ? Number(maxSpdRaw) : NaN;
  const maxPL = Number.isFinite(capPl) && capPl > 0
    ? Math.max(4, capPl)
    : Math.max(14, Math.ceil((Math.max(...groups.map(g => g.pl)) + 1) / 2) * 2);
  const maxSpd = Number.isFinite(capSpd) && capSpd > 0
    ? Math.max(1, capSpd)
    : Math.max(5.5, Math.ceil((Math.max(...groups.map(g => g.spd)) + 0.35) * 2) / 2);

  // Default: X = Push Limit, Y = Speed (b/s). Swapped: X = Speed (b/s), Y = Push Limit.
  const xOf = (pl, spd) => pad.l + (paretoSwap ? (spd / maxSpd) : (pl / maxPL)) * (W - pad.l - pad.r);
  const yOf = (pl, spd) => H - pad.b - (paretoSwap ? (pl / maxPL) : (spd / maxSpd)) * (H - pad.t - pad.b);

  let o = `<defs><linearGradient id="pf-fill" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="#6fe6d4" stop-opacity="0.16"/><stop offset="100%" stop-color="#6fe6d4" stop-opacity="0.01"/></linearGradient></defs>`;

  // Grid + ticks
  const plStep = maxPL <= 24 ? 2 : 4;
  for (let p = 0; p <= maxPL; p += plStep) {
    if (!paretoSwap) {
      const x = xOf(p, 0);
      o += `<line x1="${x.toFixed(1)}" y1="${pad.t}" x2="${x.toFixed(1)}" y2="${H - pad.b}" stroke="#16262c" stroke-width="1"/>`;
      o += `<text x="${x.toFixed(1)}" y="${H - pad.b + 17}" text-anchor="middle" font-size="11" fill="#8aa2a7">${p}</text>`;
    } else {
      const y = yOf(p, 0);
      o += `<line x1="${pad.l}" y1="${y.toFixed(1)}" x2="${W - pad.r}" y2="${y.toFixed(1)}" stroke="#16262c" stroke-width="1"/>`;
      o += `<text x="${pad.l - 9}" y="${(y + 4).toFixed(1)}" text-anchor="end" font-size="11" fill="#8aa2a7">${p}</text>`;
    }
  }
  for (let s = 0; s <= maxSpd + 1e-6; s += 0.5) {
    const major = Math.abs(s - Math.round(s)) < 1e-6;
    if (!paretoSwap) {
      const y = yOf(0, s);
      o += `<line x1="${pad.l}" y1="${y.toFixed(1)}" x2="${W - pad.r}" y2="${y.toFixed(1)}" stroke="${major ? '#1a2d34' : '#122026'}" stroke-width="1"/>`;
      if (major) o += `<text x="${pad.l - 9}" y="${(y + 4).toFixed(1)}" text-anchor="end" font-size="11" fill="#8aa2a7">${s.toFixed(0)}</text>`;
    } else {
      const x = xOf(0, s);
      o += `<line x1="${x.toFixed(1)}" y1="${pad.t}" x2="${x.toFixed(1)}" y2="${H - pad.b}" stroke="${major ? '#1a2d34' : '#122026'}" stroke-width="1"/>`;
      if (major) o += `<text x="${x.toFixed(1)}" y="${H - pad.b + 17}" text-anchor="middle" font-size="11" fill="#8aa2a7">${s.toFixed(0)}</text>`;
    }
  }

  // Axes
  o += `<line x1="${pad.l}" y1="${H - pad.b}" x2="${W - pad.r}" y2="${H - pad.b}" stroke="#335259" stroke-width="1.2"/>`;
  o += `<line x1="${pad.l}" y1="${pad.t}" x2="${pad.l}" y2="${H - pad.b}" stroke="#335259" stroke-width="1.2"/>`;
  o += `<text x="${((pad.l + W - pad.r) / 2).toFixed(1)}" y="${H - 10}" text-anchor="middle" font-size="12" font-weight="600" fill="#cfe2e5">${paretoSwap ? 'Speed (blocks / second)' : 'Push Limit (blocks)'}</text>`;
  o += `<text x="16" y="${((pad.t + H - pad.b) / 2).toFixed(1)}" text-anchor="middle" font-size="12" font-weight="600" fill="#cfe2e5" transform="rotate(-90 16 ${(pad.t + H - pad.b) / 2})">${paretoSwap ? 'Push Limit (blocks)' : 'Speed (blocks / second)'}</text>`;

  // Reference lines: Game: push limit 12 & 5.0 b/s
  if (maxPL >= 12) {
    if (!paretoSwap) {
      const x12 = xOf(12, 0);
      o += `<line x1="${x12.toFixed(1)}" y1="${pad.t}" x2="${x12.toFixed(1)}" y2="${H - pad.b}" stroke="#f2c06388" stroke-width="1.4" stroke-dasharray="5 4"/>`;
      o += `<text x="${(x12 + 5).toFixed(1)}" y="${pad.t + 13}" font-size="10.5" font-weight="600" fill="#f2c063">Game: push limit 12</text>`;
    } else {
      const y12 = yOf(12, 0);
      o += `<line x1="${pad.l}" y1="${y12.toFixed(1)}" x2="${W - pad.r}" y2="${y12.toFixed(1)}" stroke="#f2c06388" stroke-width="1.4" stroke-dasharray="5 4"/>`;
      o += `<text x="${W - pad.r - 4}" y="${(y12 - 5).toFixed(1)}" text-anchor="end" font-size="10.5" font-weight="600" fill="#f2c063">Game: push limit 12</text>`;
    }
  }
  if (maxSpd >= 5) {
    if (!paretoSwap) {
      const y5 = yOf(0, 5);
      o += `<line x1="${pad.l}" y1="${y5.toFixed(1)}" x2="${W - pad.r}" y2="${y5.toFixed(1)}" stroke="#e5605a66" stroke-width="1.2" stroke-dasharray="4 4"/>`;
      o += `<text x="${W - pad.r - 4}" y="${(y5 - 5).toFixed(1)}" text-anchor="end" font-size="10.5" fill="#ff9b96">5.0 b/s</text>`;
    } else {
      const x5 = xOf(0, 5);
      o += `<line x1="${x5.toFixed(1)}" y1="${pad.t}" x2="${x5.toFixed(1)}" y2="${H - pad.b}" stroke="#e5605a66" stroke-width="1.2" stroke-dasharray="4 4"/>`;
      o += `<text x="${(x5 + 5).toFixed(1)}" y="${pad.t + 13}" font-size="10.5" fill="#ff9b96">5.0 b/s</text>`;
    }
  }

  // Stepped Pareto frontier staircase + shaded achievable area
  if (frontier.length) {
    const pts = [];
    if (!paretoSwap) {
      pts.push([xOf(frontier[0].pl, 0), yOf(frontier[0].pl, 0)]);
      for (let i = 0; i < frontier.length; i++) {
        const g = frontier[i];
        if (i > 0) pts.push([xOf(g.pl, frontier[i - 1].spd), yOf(g.pl, frontier[i - 1].spd)]);
        pts.push([xOf(g.pl, g.spd), yOf(g.pl, g.spd)]);
      }
      const lastG = frontier[frontier.length - 1];
      pts.push([xOf(maxPL, lastG.spd), yOf(maxPL, lastG.spd)]);
      const area = [...pts, [xOf(maxPL, 0), yOf(maxPL, 0)]];
      o += `<polygon fill="url(#pf-fill)" points="${area.map(p => `${p[0].toFixed(1)},${p[1].toFixed(1)}`).join(' ')}"/>`;
    } else {
      pts.push([xOf(frontier[0].pl, 0), yOf(frontier[0].pl, 0)]);
      for (let i = 0; i < frontier.length; i++) {
        const g = frontier[i];
        if (i > 0) pts.push([xOf(g.pl, frontier[i - 1].spd), yOf(g.pl, frontier[i - 1].spd)]);
        pts.push([xOf(g.pl, g.spd), yOf(g.pl, g.spd)]);
      }
      const lastG = frontier[frontier.length - 1];
      pts.push([xOf(maxPL, lastG.spd), yOf(maxPL, lastG.spd)]);
    }
    o += `<polyline fill="none" stroke="#6fe6d4" stroke-width="2.2" stroke-linejoin="round" points="${pts.map(p => `${p[0].toFixed(1)},${p[1].toFixed(1)}`).join(' ')}"/>`;
  }

  // Draw dominated first, then frontier on top, then selected/current on very top
  const visible = groups.filter(g => showDom || g.pareto || g.hasCurrent || g.key === paretoSelectedKey);
  visible.sort((a, b) => Number(a.pareto) - Number(b.pareto) || Number(a.key === paretoSelectedKey) - Number(b.key === paretoSelectedKey));
  const dotColor = g => {
    if (g.items.some(x => x.kind === 'own')) return '#6fe6d4';
    if (g.items.some(x => x.kind === 'search')) return '#f5c878';
    return '#4c9be8';
  };
  for (const g of visible) {
    const cx = xOf(g.pl, g.spd), cy = yOf(g.pl, g.spd);
    const isSel = sel && g.key === sel.key;
    const col = dotColor(g);
    const r = g.pareto ? 6.5 : 4.3;
    const op = g.pareto || isSel || g.hasCurrent ? 1 : 0.55;
    o += `<g class="pf-dot" data-key="${g.key}" style="cursor:pointer" opacity="${op}">`;
    if (isSel) {
      o += `<circle cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" r="${r + 6.5}" fill="none" stroke="#6fe6d4" stroke-width="2" stroke-dasharray="3 2"/>`;
    }
    if (g.hasCurrent) {
      o += `<circle cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" r="${r + 3.5}" fill="none" stroke="#ffffff" stroke-width="2"/>`;
    }
    o += `<circle cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" r="${r}" fill="${col}" stroke="${g.pareto ? '#eaf2f3' : '#0b1317'}" stroke-width="${g.pareto ? 1.8 : 1.1}"/>`;
    if (g.items.length > 1 && (g.pareto || isSel)) {
      o += `<text x="${cx.toFixed(1)}" y="${(cy + 3.2).toFixed(1)}" text-anchor="middle" font-size="8.5" font-weight="700" fill="#091115" pointer-events="none">${g.items.length}</text>`;
    }
    if (showLabels && g.pareto) {
      const lx = paretoSwap ? cx + 9 : cx;
      const ly = paretoSwap ? cy + 4 : cy - 11;
      const anc = paretoSwap ? 'start' : 'middle';
      o += `<text x="${lx.toFixed(1)}" y="${ly.toFixed(1)}" text-anchor="${anc}" font-size="10" font-weight="600" fill="#d7fff8" paint-order="stroke" stroke="#0a1216" stroke-width="3.5" pointer-events="none">${g.spd.toFixed(2)}</text>`;
    }
    o += `</g>`;
  }
  svg.innerHTML = o;

  const byKey = new Map(groups.map(g => [g.key, g]));
  const wrap = svg.parentElement;
  const placeTip = e => {
    const wr = wrap.getBoundingClientRect();
    const tw = tip.offsetWidth || 230, th = tip.offsetHeight || 76;
    const mx = e.clientX - wr.left, my = e.clientY - wr.top;
    const x = mx + 16 + tw > wr.width - 8 ? Math.max(8, mx - tw - 16) : mx + 16;
    const y = my + 14 + th > wr.height - 8 ? Math.max(8, my - th - 14) : my + 14;
    tip.style.left = `${x}px`;
    tip.style.top = `${y}px`;
  };
  svg.querySelectorAll('.pf-dot').forEach(el => {
    const g = byKey.get(el.dataset.key);
    el.onpointerenter = e => {
      const extra = g.items.length > 1 ? `<div class="tt-more">+${g.items.length - 1} more engine${g.items.length > 2 ? 's' : ''} at this point (click to list)</div>` : '';
      tip.innerHTML = `<div class="tt-head">${g.rep.name}${g.pareto ? ' ★' : ''}</div>`
        + `<div class="tt-meta">${groupPl(g)} · ${g.spd.toFixed(3)} b/s (${g.rep.steps} in ${g.rep.c} gt)</div>`
        + `<div class="tt-more">${blockCount(g.rep)} blk · ${g.rep.pistons.length} pistons · ${g.rep.words.length} seg</div>${extra}`;
      tip.hidden = false;
      placeTip(e);
    };
    el.onpointermove = placeTip;
    el.onpointerleave = () => { tip.hidden = true; };
    el.onclick = () => {
      paretoSelectedKey = g.key;
      renderPareto();
    };
    el.ondblclick = () => {
      pick(g.rep);
      $('pareto-dialog').close();
    };
  });
}

function openPareto() {
  if (m) paretoSelectedKey = clusterKey(m);
  renderParetoFilters();
  renderPareto();
  $('pareto-dialog').showModal();
}

// Bank modal + Pareto chart
function filteredBank() {
  const q = $('bank-find').value.toLowerCase();
  let a = MACHINES.filter(x => (x.name + ' ' + x.note + ' ' + (x.tags || []).join(' ')).toLowerCase().includes(q) && hasTag(x, bankTag));
  const sort = $('bank-sort').value;
  if (sort === 'pl') a.sort((p, q) => p.limit - q.limit || speed(q) - speed(p));
  else if (sort === 'speed') a.sort((p, q) => speed(q) - speed(p) || p.limit - q.limit);
  else if (sort === 'blocks') a.sort((p, q) => blockCount(p) - blockCount(q) || p.limit - q.limit);
  else if (sort === 'cycle') a.sort((p, q) => p.c - q.c || p.limit - q.limit);
  return a;
}

function renderBankTags() {
  $('bank-tags').replaceChildren(...TAG_OPTIONS.map(([id, label]) => {
    const b = document.createElement('button');
    b.type = 'button';
    b.textContent = label;
    b.classList.toggle('active', bankTag === id);
    b.onclick = () => { bankTag = id; renderBankTags(); renderBankChart(); renderBankList(); };
    return b;
  }));
}

function renderBankChart() {
  const svg = $('bank-chart');
  const W = 720, H = 130, pad = { l: 38, r: 14, t: 12, b: 22 };
  const all = filteredBank();
  if (!all.length) { svg.innerHTML = ''; return; }
  const maxS = Math.max(4, ...all.map(speed));
  const maxP = Math.max(12, ...all.map(x => x.limit));
  const sx = s => pad.l + (s / maxS) * (W - pad.l - pad.r);
  const sy = p => H - pad.b - (p / maxP) * (H - pad.t - pad.b);
  let o = '';
  const pStep = maxP <= 16 ? 4 : maxP <= 32 ? 8 : maxP <= 60 ? 15 : 25;
  for (let p = 0; p <= maxP; p += pStep) {
    o += `<line x1="${pad.l}" y1="${sy(p)}" x2="${W - pad.r}" y2="${sy(p)}" stroke="#1b2d33" stroke-width="1"/>`;
    o += `<text x="${pad.l - 6}" y="${sy(p) + 4}" text-anchor="end" font-size="10" fill="#7f969b">${p}</text>`;
  }
  for (let s = 0; s <= Math.ceil(maxS); s += 1) {
    o += `<line x1="${sx(s)}" y1="${pad.t}" x2="${sx(s)}" y2="${H - pad.b}" stroke="#1b2d33" stroke-width="1"/>`;
    o += `<text x="${sx(s)}" y="${H - 6}" text-anchor="middle" font-size="10" fill="#7f969b">${s} b/s</text>`;
  }
  // Pareto frontier staircase (ascending PL -> ascending speed)
  const byPl = [...all].sort((a, b) => a.limit - b.limit || speed(b) - speed(a));
  const frontier = [];
  let maxSpd = -1;
  for (const x of byPl) {
    if (speed(x) > maxSpd + 1e-6) { frontier.push(x); maxSpd = speed(x); }
  }
  if (maxP >= 12) {
    o += `<line x1="${pad.l}" y1="${sy(12).toFixed(1)}" x2="${W - pad.r}" y2="${sy(12).toFixed(1)}" stroke="#f2c06355" stroke-width="1" stroke-dasharray="4 3"/>`;
  }
  if (frontier.length > 1) {
    const pts = [];
    for (let i = 0; i < frontier.length; i++) {
      if (i > 0) pts.push([sx(speed(frontier[i - 1])), sy(frontier[i].limit)]);
      pts.push([sx(speed(frontier[i])), sy(frontier[i].limit)]);
    }
    o += `<polyline fill="none" stroke="#6fe6d4aa" stroke-width="1.8" points="${pts.map(p => `${p[0].toFixed(1)},${p[1].toFixed(1)}`).join(' ')}"/>`;
  }
  for (const x of all) {
    const col = x === m ? '#fff' : x.kind === 'own' ? '#6fe6d4' : x.kind === 'search' ? '#f5c878' : '#4c9be8';
    const r = x === m ? 5.5 : 3.8;
    o += `<circle cx="${sx(speed(x)).toFixed(1)}" cy="${sy(x.limit).toFixed(1)}" r="${r}" fill="${col}" stroke="#0b1317" stroke-width="1" data-name="${x.name.replace(/"/g, '&quot;')}" style="cursor:pointer"/>`;
  }
  svg.innerHTML = o;
  svg.querySelectorAll('circle').forEach(c => {
    const x = MACHINES.find(o => o.name === c.dataset.name);
    c.onpointerenter = () => { $('chart-hover').textContent = `${x.name} · ${plOf(x)} · ${speed(x).toFixed(2)} b/s`; };
    c.onpointerleave = () => { $('chart-hover').textContent = ''; };
    c.onclick = () => { pick(x); $('bank-dialog').close(); };
  });
}

function renderBankList() {
  const a = filteredBank();
  $('bank-count').textContent = `${a.length} of ${MACHINES.length} machines`;
  $('bank-list').replaceChildren(...a.map(x => {
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'bank-card' + (x === m ? ' current' : '') + (isPareto(x) ? ' pareto-card' : '');
    const tags = (isPareto(x) ? `<span class="badge pareto">★ pareto</span>` : '') + (x.tags || []).map(tag => {
      const cls = tag === 'updaters' ? 'upd' : tag === 'backward' ? 'back' : tag === '0-tick' ? 'zero' : tag === 'sticky-push' ? 'leaf' : '';
      return `<span class="badge ${cls}">${tag}</span>`;
    }).join('');
    btn.innerHTML = `<div class="top-row"><span class="nm">${x.name}</span><span class="pl">${plOf(x)}</span></div>`
      + `<div class="meta">${speed(x).toFixed(2)} b/s · ${x.steps} in ${x.c} gt · ${blockCount(x)} blk</div>`
      + `<div class="tags">${tags}</div>`;
    btn.onclick = () => { pick(x); $('bank-dialog').close(); };
    return btn;
  }));
}

function openBank() {
  renderBankTags();
  renderBankChart();
  renderBankList();
  $('bank-dialog').showModal();
}

// Animation loop
function frame(now) {
  const dt = Math.min(0.1, (now - last) / 1000);
  last = now;
  if (m) {
    if (play) t = (t + dt * prefs.rate) % m.c;
    $('scrub').value = t;
    const k = Math.floor(t);
    $('step-counter').textContent = `gt ${k} / ${m.c}`;
    if (k !== lastTickInt) {
      lastTickInt = k;
      if (prefs.showTiming) {
        document.querySelectorAll('#timing-table .now').forEach(e => e.classList.remove('now'));
        document.querySelectorAll(`#timing-table [data-t="${k}"]`).forEach(e => e.classList.add('now'));
      }
      document.querySelectorAll('#board .body').forEach(el => {
        const s = +el.dataset.seg;
        const w = m.words[s];
        const moving = [0, 1].some(b => { const ch = w[(k - b + m.c) % m.c]; return ch === '1' || ch === '-'; });
        el.classList.toggle('moving', moving);
      });
    }
    if (prefs.showMoves) {
      const bw = 42, x0 = -bw / 2;
      for (let s = 0; s < m.words.length; s++) {
        const nb = $(`now-bar-${s}`);
        if (nb) nb.setAttribute('x', (x0 + (t / m.c) * bw - 1).toFixed(2));
      }
    }
    if (prefs.showMode !== 'graph') draw3D();
  }
  requestAnimationFrame(frame);
}

// Wire events
bindPref('color-per-node', 'colorPerNode');
bindPref('show-timing', 'showTiming');
bindPref('show-moves', 'showMoves');
bindPref('show-heaviest', 'showHeaviest');
bindPref('show-length', 'showLength');
bindPref('show-grid', 'showGrid');
bindPref('show-updaters', 'showUpdaters');
bindPref('show-labels', 'showLabels');
bindPref('show-arrow', 'showArrow');

$('toggle-colors').onclick = () => { prefs.colorPerNode = !prefs.colorPerNode; syncPrefs(); };
$('toggle-timing').onclick = () => { prefs.showTiming = !prefs.showTiming; syncPrefs(); };
$('hide-timing').onclick = () => { prefs.showTiming = false; syncPrefs(); };
$('toggle-settings').onclick = () => { prefs.settingsOpen = !prefs.settingsOpen; syncPrefs(); };
$('clear-seg').onclick = () => { selectedSeg = null; updateSegInfo(); renderGraph(); renderTimingTable(); };
$('play').onclick = () => { play = !play; $('play').textContent = play ? '❚❚' : '▶'; };
$('reset').onclick = () => { t = 0; lastTickInt = -1; };
$('step-back').onclick = () => { play = false; $('play').textContent = '▶'; t = (Math.floor(t) - 1 + m.c) % m.c; lastTickInt = -1; };
$('step').onclick = () => { play = false; $('play').textContent = '▶'; t = (Math.floor(t) + 1) % m.c; lastTickInt = -1; };
$('scrub').oninput = e => { play = false; $('play').textContent = '▶'; t = Math.min(m.c - 0.001, +e.target.value); lastTickInt = -1; };
$('rate').oninput = e => { prefs.rate = +e.target.value; $('rate-label').textContent = `${prefs.rate} gt/s`; savePrefs(); };
$('zoom-slider').oninput = e => { zoom = +e.target.value; $('zoom-label').textContent = `${zoom.toFixed(1)}×`; };
$('cam-reset').onclick = () => { yaw = 0.65; pitch = 0.48; zoom = 1; $('zoom-slider').value = 1; $('zoom-label').textContent = '1.0×'; if (prefs.layout === 'camera' && !prefs.lock) renderGraph(); };
$('layout').onchange = e => { prefs.layout = e.target.value; customPos = {}; savePrefs(); renderGraph(); };
$('tidy').onclick = () => { customPos = {}; graphPan = { x: 0, y: 0, scale: 1 }; renderGraph(); };
$('hold').onclick = () => { prefs.lock = !prefs.lock; syncPrefs(); };
for (const mode of ['flyer', 'both', 'graph']) {
  $(`shows-${mode}`).onclick = () => { prefs.showMode = mode; syncPrefs(); };
}
$('fullscreen').onclick = () => {
  const el = $('viewport');
  if (document.fullscreenElement) document.exitFullscreen();
  else el.requestFullscreen?.();
};
function refreshVersionOptions() {
  const sel = $('litematic-version');
  if (!sel) return;
  const current = prefs.litematicVersion || DEFAULT_LITEMATIC_VERSION;
  sel.replaceChildren(...LITEMATIC_VERSIONS.map(v => {
    const opt = document.createElement('option');
    opt.value = v.id;
    const compat = m ? versionCompatibility(m, v.id) : { ok: true };
    opt.textContent = compat.ok ? v.label : `${v.label} · needs honey ≥1.15`;
    opt.disabled = !compat.ok;
    return opt;
  }));
  // If previously selected version is incompatible with this machine (e.g. honey in 1.12.2), fall back to 1.21.4
  const valid = m ? versionCompatibility(m, current).ok : true;
  sel.value = valid ? current : DEFAULT_LITEMATIC_VERSION;
  if (!valid) { prefs.litematicVersion = DEFAULT_LITEMATIC_VERSION; savePrefs(); }
}

async function doExport(atCurrentTick) {
  if (!m) return;
  const st = $('export-status');
  try {
    const ver = $('litematic-version')?.value || prefs.litematicVersion || DEFAULT_LITEMATIC_VERSION;
    const gt = atCurrentTick ? Math.floor(t) : 0;
    const res = await exportLitematic(m, gt, ver);
    st.textContent = `Saved ${res.filename} (v${res.litematicVersion}, ${res.size.join('×')}, ${res.blockCount} blk, gt ${res.gt}, ${res.bytes} B)`;
    st.style.color = 'var(--ok)';
    st.hidden = false;
  } catch (err) {
    st.textContent = `Export failed: ${err.message || err}`;
    st.style.color = 'var(--warn)';
    st.hidden = false;
  }
}

async function importFile(file) {
  const x = await importMachine(file);
  let name = x.name;
  for (let n = 2; MACHINES.some(o => o.name === name); n++) name = `${x.name}_${n}`;
  x.name = name;
  MACHINES.push(x);
  imported.push(x);
  try { localStorage.setItem(IMPORT_KEY, JSON.stringify(imported)); } catch {}
  computeGlobalPareto();
  location.hash = encodeURIComponent(x.name);
  pick(x);
}

// A window with a real link: a tab that a script opens after a question may be blocked.
$('propose-import').onclick = () => {
  // Every imported machine can go along in the same pull request; only the one shown is ticked to begin with.
  const all = imported.filter(x => x.source);
  const boxes = all.map(x => {
    const label = document.createElement('label'), box = document.createElement('input');
    box.type = 'checkbox';
    box.checked = x === m;
    label.style.display = 'block';
    label.append(box, ` ${x.name}: ${x.source.text.split('\n', 1)[0]}`);
    return { x, box, label };
  });
  const show = () => {
    const chosen = boxes.filter(b => b.box.checked).map(b => b.x);
    $('propose-open').hidden = !chosen.length;
    const p = chosen.length ? proposal(chosen) : { file: 'none', lines: 0, fits: true, address: '' };
    $('propose-file').textContent = `The file name: ${p.file}`;
    $('propose-lines').textContent = `Each ticked machine: its name, the line beside it, its blocks and how it starts (${p.lines} lines in all)`;
    $('propose-large').hidden = p.fits;
    const copy = $('propose-copy');
    copy.hidden = p.fits;
    copy.textContent = 'Copy text';
    copy.onclick = () => navigator.clipboard.writeText(p.text).then(() => { copy.textContent = 'Copied'; }, () => { copy.textContent = 'Could not copy'; });
    $('propose-open').href = p.address;
  };
  boxes.forEach(b => { b.box.onchange = show; });
  $('propose-list').replaceChildren(...boxes.map(b => b.label));
  show();
  $('propose-dialog').showModal();
};
$('open-import').onclick = () => $('import-file').click();
$('import-file').onchange = async e => {
  const files = [...e.target.files];
  e.target.value = '';
  if (!files.length) return;
  const button = $('open-import'), refused = [];
  button.disabled = true;
  for (const [i, file] of files.entries()) {
    button.textContent = files.length > 1 ? `Flying ${i + 1}/${files.length}…` : 'Flying…';
    try { await importFile(file); }
    catch (err) { refused.push(`${file.name} was not imported: ${err.message || err}`); }
  }
  if (refused.length) alert(refused.join('\n'));
  button.disabled = false;
  button.textContent = 'Import';
};
$('remove-import').onclick = () => {
  imported = imported.filter(x => x !== m);
  localStorage.setItem(IMPORT_KEY, JSON.stringify(imported));
  MACHINES.splice(MACHINES.indexOf(m), 1);
  computeGlobalPareto();
  location.hash = '';
  pick(MACHINES[0]);
};

$('run-title').onclick = openBank;
$('open-pareto').onclick = openPareto;
$('open-bank').onclick = openBank;
$('litematic-version').onchange = e => { prefs.litematicVersion = e.target.value; savePrefs(); };
$('export-litematic').onclick = () => doExport(false);
$('export-litematic-rest').onclick = () => doExport(false);
$('export-litematic-now').onclick = () => doExport(true);
$('pareto-flying').onchange = renderPareto;
$('pareto-dominated').onchange = renderPareto;
$('pareto-labels').onchange = renderPareto;
$('pareto-max-pl').oninput = renderPareto;
$('pareto-max-spd').oninput = renderPareto;
$('pareto-reset-lim').onclick = () => { $('pareto-max-pl').value = ''; $('pareto-max-spd').value = ''; renderPareto(); };
$('pareto-swap').onclick = () => { paretoSwap = !paretoSwap; renderPareto(); };
$('open-help').onclick = () => $('help-dialog').showModal();
document.querySelectorAll('[data-close]').forEach(b => b.onclick = () => $(b.dataset.close).close());
$('bank-find').oninput = () => { renderBankChart(); renderBankList(); };
$('bank-sort').onchange = () => { renderBankList(); };

// 3D canvas drag & zoom
$('canvas').onpointerdown = e => { e.target.setPointerCapture(e.pointerId); };
$('canvas').onpointermove = e => {
  if (!e.buttons) return;
  yaw += e.movementX * 0.01;
  pitch = Math.max(-1.45, Math.min(1.45, pitch + e.movementY * 0.01));
  if (prefs.layout === 'camera' && !prefs.lock) renderGraph();
};
$('canvas').addEventListener('wheel', e => {
  e.preventDefault();
  zoom = Math.max(0.4, Math.min(3, zoom * (e.deltaY > 0 ? 0.92 : 1.09)));
  $('zoom-slider').value = zoom;
  $('zoom-label').textContent = `${zoom.toFixed(1)}×`;
}, { passive: false });

// Graph node drag & pan/zoom
const board = $('board');
// Hover is followed here, not on the nodes and arrows: every redraw replaces them, so they would never hear that the mouse left.
let mutedPart = null; // the part that was clicked away: no hover highlight until the mouse leaves it
const partAt = el => {
  const node = el.closest('.body'), arrow = el.closest('[data-arrow-hit]');
  return node ? `n${node.dataset.seg}` : arrow ? `a${arrow.dataset.arrowHit}` : null;
};
function setHover(part) {
  if (part !== mutedPart) mutedPart = null;
  const shown = part === mutedPart ? null : part;
  const seg = shown?.[0] === 'n' ? +shown.slice(1) : null;
  const arrow = shown?.[0] === 'a' ? +shown.slice(1) : null;
  if (seg === hoverSeg && arrow === hoverArrow) return;
  hoverSeg = seg;
  hoverArrow = arrow;
  renderGraph();
}
function select(s) {
  selectedSeg = s;
  updateSegInfo();
  renderGraph();
  renderTimingTable();
}
board.addEventListener('pointerleave', () => setHover(null));
board.addEventListener('pointerdown', e => {
  const part = partAt(e.target);
  if (part) { // an arrow: nodes keep their press to themselves
    mutedPart = part;
    setHover(part);
    select(null);
  } else if (e.target === board) {
    panning = { x: e.clientX, y: e.clientY, orig: { ...graphPan } };
    board.classList.add('panning');
    board.setPointerCapture(e.pointerId);
  }
});
board.addEventListener('pointermove', e => {
  if (dragNode) {
    const pt = svgPoint(board, e);
    if (Math.hypot(pt[0] - dragNode.start[0], pt[1] - dragNode.start[1]) > 4) dragNode.moved = true;
    customPos[dragNode.s] = [dragNode.orig[0] + pt[0] - dragNode.start[0], dragNode.orig[1] + pt[1] - dragNode.start[1]];
    renderGraph();
  } else if (panning) {
    const r = board.getBoundingClientRect();
    graphPan.x = panning.orig.x + (e.clientX - panning.x) / r.width * 500;
    graphPan.y = panning.orig.y + (e.clientY - panning.y) / r.height * 400;
    renderGraph();
  } else {
    setHover(partAt(e.target));
  }
});
board.addEventListener('pointerup', e => {
  if (dragNode && !dragNode.moved) {
    if (selectedSeg === dragNode.s) {
      mutedPart = `n${dragNode.s}`;
      setHover(mutedPart);
      select(null);
    } else {
      select(dragNode.s);
    }
  } else if (panning && selectedSeg != null && Math.hypot(e.clientX - panning.x, e.clientY - panning.y) < 4) {
    select(null); // a click on empty space
  }
  dragNode = null;
  panning = null;
  board.classList.remove('panning');
});
board.addEventListener('wheel', e => {
  e.preventDefault();
  graphPan.scale = Math.max(0.5, Math.min(2.5, graphPan.scale * (e.deltaY > 0 ? 0.92 : 1.09)));
  renderGraph();
}, { passive: false });

// Splitter drag
const splitter = $('splitter');
let splitDrag = false;
splitter.addEventListener('pointerdown', e => { splitDrag = true; splitter.classList.add('dragging'); splitter.setPointerCapture(e.pointerId); });
splitter.addEventListener('pointermove', e => {
  if (!splitDrag) return;
  const r = $('stage').getBoundingClientRect();
  const pct = Math.max(25, Math.min(78, (e.clientX - r.left) / r.width * 100));
  $('stage').style.setProperty('--split', `${pct}%`);
});
splitter.addEventListener('pointerup', () => { splitDrag = false; splitter.classList.remove('dragging'); });
splitter.addEventListener('dblclick', () => $('stage').style.removeProperty('--split'));

// Keyboard shortcuts
document.addEventListener('keydown', e => {
  if (e.target.matches('input,select,textarea')) return;
  const k = e.key.toLowerCase();
  if (k === 'k' || k === ' ') { e.preventDefault(); $('play').click(); }
  else if (k === 'j' || e.key === 'ArrowLeft') $('step-back').click();
  else if (k === 'l' || e.key === 'ArrowRight') $('step').click();
  else if (k === 'c') $('toggle-colors').click();
  else if (k === 't') $('toggle-timing').click();
  else if (k === 'x') $('toggle-settings').click();
  else if (k === 'p') openPareto();
  else if (k === 'b') openBank();
  else if (k === 'r') { $('cam-reset').click(); $('reset').click(); }
  else if (k === '?') $('help-dialog').showModal();
  else if (k === 'w') { pitch = Math.max(-1.45, pitch - 0.12); if (prefs.layout === 'camera' && !prefs.lock) renderGraph(); }
  else if (k === 's') { pitch = Math.min(1.45, pitch + 0.12); if (prefs.layout === 'camera' && !prefs.lock) renderGraph(); }
  else if (k === 'a' || k === 'q') { yaw -= 0.15; if (prefs.layout === 'camera' && !prefs.lock) renderGraph(); }
  else if (k === 'd' || k === 'e') { yaw += 0.15; if (prefs.layout === 'camera' && !prefs.lock) renderGraph(); }
});

// Boot
syncPrefs();
const fromHash = MACHINES.find(x => x.name === decodeURIComponent(location.hash.slice(1)));
pick(fromHash || MACHINES[0]);
requestAnimationFrame(frame);
