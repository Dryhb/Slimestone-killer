#![allow(warnings)]
// Multi-segment e48/e48m rear-hooker for PL15!
// Unlike rear.rs (which forces all 3 tail P3 pistons onto ONE segment `fm`),
// this tests ALL non-overlapping placements of e48/e48m behind a PL15 front-hooked chain
// where the 3 tail P3 pistons can be split across ANY combination of e48's segments (c0,c1,c2,c3)!
// Usage: LIMIT=15 ADD=1 MORE=1 EVO=45 OUT=hook/split15 rear_split15 SECS THREADS FRONT1,FRONT2,...
use sj::*;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Rng(u64);
impl Rng { fn n(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as usize % n } }
fn env(n: &str, d: usize) -> usize { std::env::var(n).ok().map_or(d, |x| x.parse().unwrap()) }
fn jp(a: Pos, b: Pos) -> Pos { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: Pos, b: Pos) -> Pos { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn isglue(b: &Block) -> bool { matches!(b, Block::Slime | Block::Honey) }
fn made(mv: &[bool; 5], q: usize) -> i32 { (0..q).filter(|&i| mv[i]).count() as i32 }
fn slot(l: i32) -> usize { (-l - 4).rem_euclid(5) as usize }
fn name(b: &Block) -> String { match b { Block::Honey => "honey_block".into(), Block::Slime => "slime_block".into(), Block::Redstone => "redstone_block".into(), Block::Terracotta(_) => "cyan_glazed_terracotta facing=north".into(), Block::Piston { sticky, face, .. } => format!("piston sticky={} facing={} extended=0", *sticky as u8, ["down", "up", "north", "south", "west", "east"][*face as usize]), _ => "glass".into() } }
fn parse(k: &str) -> Block { if k.starts_with("slime") { Block::Slime } else if k.starts_with("honey") { Block::Honey } else if k.starts_with("redstone") { Block::Redstone } else if k.starts_with("cyan") { Block::Terracotta(2) } else if k.starts_with("glass") { Block::Glass } else { Block::Piston { sticky: k.contains("sticky=1"), face: ["down", "up", "north", "south", "west", "east"].iter().position(|f| k.contains(&format!("facing={f}"))).unwrap() as u8, extended: false } } }

#[derive(Clone)] struct Eb { at: Pos, block: Block, mv: [bool; 5], tag: String, kick: usize }
fn load_engine(f: &str) -> Vec<Eb> { std::fs::read_to_string(f).unwrap().lines().map(|l| { let w: Vec<&str> = l.split(' ').collect(); let n = |i: usize| w[i].parse::<i32>().unwrap(); let k = w[3]; let block = if k.starts_with("slime") { Block::Slime } else if k.starts_with("honey") { Block::Honey } else if k.starts_with("redstone") { Block::Redstone } else if k.starts_with("cyan") { Block::Terracotta(2) } else { Block::Piston { sticky: k.contains("sticky=1"), face: if k.contains("south") { 3 } else { 2 }, extended: false } }; let m: Vec<bool> = w[4].bytes().map(|b| b == b'1').collect(); Eb { at: [n(0), n(1), n(2)], block, mv: [m[0], m[1], m[2], m[3], m[4]], tag: w[5].into(), kick: w[6].parse().unwrap() } }).collect() }
#[derive(Clone)] struct Piece { at: Pos, block: Block, l: i32, item: usize, anchor: bool, mv: Option<[bool; 5]> }
#[derive(Clone)] struct Base { ps: Vec<Piece>, tag: Vec<u8>, ks: Vec<Pos>, pos: Vec<[Pos; 5]>, l0: i32 }
fn load_base(f: &str, limit: usize, codes: [u8; 2]) -> Base {
    let rd = |e: &str| std::fs::read_to_string(format!("{f}.{e}")).unwrap();
    let mut ps = vec![]; let mut tag = vec![];
    for (a, b) in rd("txt").lines().zip(rd("layers").lines()) {
        let w: Vec<&str> = b.split(' ').collect(); let n = |i: usize| w[i].parse::<i32>().unwrap();
        let k = a.splitn(4, ' ').nth(3).unwrap();
        let g = match w[3] { "engine" => 0, "added" => 1, _ => 2 };
        ps.push(Piece { at: [n(0), n(1), n(2)], block: parse(k), l: n(4), item: n(5) as usize, anchor: g == 2 && (n(5) == 0 || n(5) == 250), mv: None });
        tag.push(g);
    }
    let ks: Vec<Pos> = rd("kicks").lines().filter(|l| !l.trim().is_empty()).map(|l| { let v: Vec<i32> = l.split(',').map(|x| x.parse().unwrap()).collect(); [v[0], v[1], v[2]] }).collect();
    let mut sim = Sim::new(); let m = Machine { blocks: ps.iter().map(|c| (c.at, c.block)).collect(), ..Machine::default() };
    sim.start(&m, limit).unwrap();
    let mut at: HashMap<Pos, usize> = m.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    for p in &ks { if let Block::Piston { sticky, face, .. } = m.blocks[at[p]].1 { sim.push_event(Event { at: *p, block: codes[sticky as usize], data: [0, face] }).unwrap(); } }
    let mut now: Vec<Pos> = ps.iter().map(|p| p.at).collect(); let mut pos = vec![[[0; 3]; 5]; ps.len()]; let mut mv = vec![[false; 5]; ps.len()];
    for t in 0..15 {
        if t % 3 == 0 { for i in 0..ps.len() { pos[i][t / 3] = now[i]; } }
        sim.tick().unwrap();
        for s in sim.strokes() {
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let ids: Vec<(Pos, usize)> = s.blocks.iter().filter_map(|p| at.remove(p).map(|i| (jsim::step(*p, way), i))).collect();
            for (p, i) in ids { at.insert(p, i); now[i] = p; mv[i][t / 3] = true; }
        }
    }
    for i in 0..ps.len() { if tag[i] < 2 { ps[i].mv = Some(mv[i]); } }
    let l0 = ps.iter().zip(&tag).filter(|(p, g)| **g == 2 && p.item < 300).map(|x| x.0.l).min().unwrap();
    Base { ps, tag, ks, pos, l0 }
}

fn fly(sim: &mut Sim, codes: [u8; 2], ps: &[Piece], kicks: &[Pos], until: i32, limit: usize) -> (i32, u8, i32) {
    let m = Machine { blocks: ps.iter().map(|c| (c.at, c.block)).collect(), ..Machine::default() };
    if sim.start(&m, limit).is_err() { return (-1, 3, 0); }
    let mut at: HashMap<Pos, usize> = m.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    if at.len() != ps.len() { return (-1, 3, 0); }
    for p in kicks { if let Some(&i) = at.get(p) { if let Block::Piston { sticky, face, .. } = m.blocks[i].1 { let _ = sim.push_event(Event { at: *p, block: codes[sticky as usize], data: [0, face] }); } } }
    let mut moved = vec![false; ps.len()]; let mut n = 0;
    for t in 0..until {
        if sim.tick().is_err() { return (t, 3, n); }
        moved.iter_mut().for_each(|m| *m = false);
        let mut open = vec![];
        for s in sim.strokes() {
            if let Some(&i) = at.get(&s.piston) { if s.extends { open.push(i); } else { open.retain(|&j| j != i); } }
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let ids: Vec<(Pos, usize)> = s.blocks.iter().filter_map(|p| at.remove(p).map(|i| (jsim::step(*p, way), i))).collect();
            for (p, i) in ids { at.insert(p, i); if way != 3 || moved[i] { return (t, if ps[i].mv.is_some() { 1 } else { 2 }, n); } moved[i] = true; }
        }
        if !open.is_empty() { return (t, if ps[open[0]].l < 0 { 1 } else { 2 }, n); }
        let q = t.div_euclid(3).rem_euclid(5) as usize;
        for (i, p) in ps.iter().enumerate() {
            if let Some(mv) = &p.mv { if moved[i] != (t % 3 == 0 && mv[q]) { return (t, 1, n); } }
            else if p.anchor { let want = t % 3 == 0 && (t / 3 - p.l - 4).rem_euclid(5) != 0; if moved[i] != want { return (t, 2, n); } n += want as i32; }
        }
    }
    (until, 0, n)
}

#[derive(Clone)] struct Hit { score: i32, who: u8, n: i32, bi: usize, ei: usize, ph: usize, layers: i32, off: Pos, first: bool, drop: u8, add: Vec<(Pos, Block, [bool; 5])>, addm: Vec<(Pos, Block)> }

fn build(b: &Base, eng: &[Eb], h: &Hit, m: i32) -> (Vec<Piece>, Vec<Pos>) {
    let mut ps: Vec<Piece> = b.ps.iter().zip(&b.tag).filter(|(p, g)| **g < 2 || p.l < m || (p.l == m && (p.item < 300 || h.drop >> (p.item - 300) & 1 == 0))).map(|x| x.0.clone()).collect();
    let have: HashSet<Pos> = ps.iter().map(|p| p.at).collect();
    let k1: Vec<Pos> = b.ks.iter().copied().filter(|k| have.contains(k)).collect();
    for a in &h.addm { ps.push(Piece { at: a.0, block: a.1, l: m, item: 250, anchor: true, mv: None }); }
    for x in eng {
        let mv: [bool; 5] = [0, 1, 2, 3, 4].map(|q| x.mv[(q + h.ph) % 5]);
        ps.push(Piece { at: jp(x.at, h.off), block: x.block, l: -2, item: 0, anchor: false, mv: Some(mv) });
    }
    for a in &h.add { ps.push(Piece { at: a.0, block: a.1, l: -2, item: 1, anchor: false, mv: Some(a.2) }); }
    let mut ek: Vec<(usize, Pos)> = eng.iter().filter(|e| e.kick > 0).map(|e| (e.kick, jp(e.at, h.off))).collect();
    ek.sort(); let k2: Vec<Pos> = ek.into_iter().map(|x| x.1).collect();
    (ps, if h.first { k2.into_iter().chain(k1).collect() } else { k1.into_iter().chain(k2).collect() })
}

fn main() {
    let limit = env("LIMIT", 15);
    let more = env("MORE", 1) as i32;
    let least = env("LEAST", 3) as i32;
    let a: Vec<String> = std::env::args().skip(1).collect();
    let secs: u64 = a[0].parse().unwrap();
    let threads: usize = a[1].parse().unwrap();
    let codes = codes();
    let names: Vec<String> = a[2].split(',').map(|s| s.to_string()).collect();
    let bases: Vec<Base> = names.iter().map(|n| load_base(&format!("hook/{n}"), limit, codes)).collect();
    let engs: Vec<(String, Vec<Eb>)> = ["e48", "e48m"].iter().map(|n| (n.to_string(), load_engine(&format!("hook/eng_{n}.txt")))).collect();
    // Try ALL 5 phase shifts of e48/e48m (since we allow multi-segment contact!)
    let mut jobs = vec![];
    for bi in 0..bases.len() {
        for ei in 0..engs.len() {
            for ph in 0..5usize {
                for k in 0..=more {
                    let n = least + 5 * k;
                    for x in -9..10i32 { jobs.push((bi, ei, ph, n, x)); }
                }
            }
        }
    }
    println!("split15: LIMIT={limit} bases={} jobs={}", bases.len(), jobs.len());
    let (nx, tn, rn) = (&AtomicUsize::new(0), &AtomicUsize::new(0), &AtomicUsize::new(0));
    let t0 = std::time::Instant::now();
    let (bases, engs, jobs) = (&bases, &engs, &jobs);
    let mut hits: Vec<Hit> = std::thread::scope(|s| {
        let v: Vec<_> = (0..threads).map(|_| s.spawn(move || {
            let mut sim = Sim::new(); let mut out = vec![];
            loop {
                let i = nx.fetch_add(1, Relaxed);
                if i >= jobs.len() || t0.elapsed().as_secs() > secs { break; }
                let (bi, ei, ph, n, x) = jobs[i];
                let b = &bases[bi]; let eng = &engs[ei].1;
                let m = b.l0 + n - 1;
                let sel: Vec<usize> = (0..b.ps.len()).filter(|&j| b.tag[j] < 2 || b.ps[j].l < m || (b.ps[j].l == m && b.ps[j].item != 300)).collect();
                let us: Vec<usize> = (0..b.ps.len()).filter(|&j| b.tag[j] == 2 && b.ps[j].l == m && b.ps[j].item > 300 && matches!(b.ps[j].block, Block::Piston { .. })).collect();
                if us.len() != 3 { continue; }
                let c = b.ps[us[0]].at;
                let kp: Vec<HashSet<Pos>> = (0..5).map(|q| sel.iter().map(|&j| b.pos[j][q]).collect()).collect();
                let ep: Vec<Vec<(Pos, [bool; 5], Block)>> = (0..5).map(|q| {
                    eng.iter().map(|e| {
                        let mv: [bool; 5] = [0, 1, 2, 3, 4].map(|qq| e.mv[(qq + ph) % 5]);
                        ([e.at[0], e.at[1], e.at[2] + made(&mv, q)], mv, e.block)
                    }).collect()
                }).collect();
                let epos: Vec<HashSet<Pos>> = (0..5).map(|q| ep[q].iter().map(|x| x.0).collect()).collect();
                for y in c[1] - 7..c[1] + 5 { for z in c[2] - 8..c[2] + 4 {
                    let off = [c[0] + x - 2, y, z];
                    if !(0..5).all(|q| epos[q].iter().all(|&p| !kp[q].contains(&jp(p, off)))) { continue; }
                    // Require at least 2 of the 3 P3 pistons to directly touch ANY engine block (glue/solid/piston) at phase 0
                    let touches: usize = us.iter().filter(|&&ui| {
                        let p = b.pos[ui][0];
                        (0..6).any(|d| epos[0].contains(&sub(jsim::step(p, d), off)))
                    }).count();
                    if touches < 2 { continue; }
                    tn.fetch_add(1, Relaxed);
                    let mut best: Option<Hit> = None;
                    for k in 0..4usize {
                        let h = Hit { score: -1, who: 0, n: 0, bi, ei, ph, layers: n, off, first: k & 1 == 0, drop: ((k >> 1) & 1) as u8, add: vec![], addm: vec![] };
                        let (ps, ks) = build(b, eng, &h, m);
                        let q = fly(&mut sim, codes, &ps, &ks, 60, limit);
                        rn.fetch_add(1, Relaxed);
                        if best.as_ref().is_none_or(|b| (q.0, q.2) > (b.score, b.n)) {
                            let mut hh = h; (hh.score, hh.who, hh.n) = q; best = Some(hh);
                        }
                    }
                    if let Some(h) = best { if h.score >= 3 { out.push(h); } }
                }}
                if out.len() > 2000 { out.sort_by_key(|h| std::cmp::Reverse((h.score, h.n))); out.truncate(500); }
            }
            out
        })).collect();
        v.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    hits.sort_by_key(|h| std::cmp::Reverse((h.score, h.n)));
    let mut hist: BTreeMap<(i32, u8), usize> = BTreeMap::new();
    for h in &hits { *hist.entry((h.score, h.who)).or_insert(0) += 1; }
    println!("done places={} runs={} {:?}\nhist: {hist:?}", tn.load(Relaxed), rn.load(Relaxed), t0.elapsed());
    for (i, h) in hits.iter().take(12).enumerate() {
        println!("HIT {i} t={} who={} n={} front={} rear={} ph={} layers={} off={:?} first={} drop={}",
            h.score, h.who, h.n, names[h.bi], engs[h.ei].0, h.ph, h.layers, h.off, h.first, h.drop);
    }
}
