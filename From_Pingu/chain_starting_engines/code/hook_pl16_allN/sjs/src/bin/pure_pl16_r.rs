#![allow(warnings)]
// Exhaustive PL16 pure-chain body scanner + fast rear-hooker.
// Mode 1 (scan): scans ALL 27,618 shapes of shapes(7) at LIMIT=16 (or LIMIT env) with EXTRA=0..=max_extra
//   and writes EVERY unique working body to OUT_FILE (one per line, deduplicated by body tuple).
//   Usage: LIMIT=16 EXTRA=2 TRIES=24 OUT_FILE=hook/pl16_bodies.txt pure_pl16 scan THREADS
// Mode 2 (rear): loads bodies from IN_FILE, deduplicates by family (up to PER per family),
//   runs BFS rear hook at LIMIT=16 with ADD=cap across ENGINES, and saves any t>=48 who=0 hits!
//   Usage: LIMIT=16 ADD=1 PER=2 MORE=1 EVO=60 IN_FILE=hook/pl16_bodies.txt OUT=hook/r16_pure pure_pl16 rear SECS THREADS ENGINES
use sj::{hyb::add, join::expected, norm::{Cellx, Role}, *};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

type Pat = [Pos; 5];
type Four = [Pos; 4];
fn sub(a: Pos, b: Pos) -> Pos { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn jp(a: Pos, b: Pos) -> Pos { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn near(g: &[Pos], p: Pos) -> bool { (0..6).any(|d| g.contains(&jsim::step(p, d))) }
fn at(pt: &Pat, c: Pos) -> Pat { pt.map(|p| add(p, c)) }
fn apart(v: &[Pat]) -> bool { (0..v.len()).all(|i| (0..i).all(|j| (0..5).all(|s| v[i][s] != v[j][s]))) }
fn round(g: &[Pos]) -> Vec<Pos> {
    let mut r: Vec<Pos> = g.iter().flat_map(|&p| (0..6).map(move |d| jsim::step(p, d))).filter(|p| !g.contains(p)).collect();
    r.sort(); r.dedup(); r
}
fn shapes(max: usize) -> Vec<Vec<Pos>> {
    let norm = |g: &[Pos]| {
        let lo = [0, 1, 2].map(|i| g.iter().map(|p| p[i]).min().unwrap());
        let mut v: Vec<Pos> = g.iter().map(|&p| sub(p, lo)).collect();
        v.sort(); v
    };
    let mut last: HashSet<Vec<Pos>> = [vec![[0, 0, 0]]].into();
    let mut out = vec![];
    for _ in 1..max {
        let mut n = HashSet::new();
        for g in &last {
            for p in round(g) { let mut h = g.clone(); h.push(p); n.insert(norm(&h)); }
        }
        out.extend(n.iter().filter(|g| g.len() > 2).cloned());
        last = n;
    }
    out.sort(); out
}
fn held(hard: &[Pos], glue: &[Pos], d: Pos) -> usize { hard.iter().filter(|&&b| near(glue, sub(b, d))).count() }
struct Rng(u64);
impl Rng { fn n(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as usize % n } }
fn env(n: &str, d: usize) -> usize { std::env::var(n).ok().map_or(d, |x| x.parse().unwrap()) }
fn isglue(b: &Block) -> bool { matches!(b, Block::Slime | Block::Honey) }
fn made(mv: &[bool; 5], q: usize) -> i32 { (0..q).filter(|&i| mv[i]).count() as i32 }
fn slot(l: i32) -> usize { (-l - 4).rem_euclid(5) as usize }

#[derive(Clone, Debug)] struct Item { own: usize, kind: u8, b: Pat, f: Pat, hang_b: Vec<usize>, hang_f: Vec<usize> }
#[derive(Clone, Debug)] struct Tpl { name: String, items: Vec<Item>, size: usize, body: Vec<(Pos, u8)>, v: Four, d: Pos, sticky: [bool; 3] }
fn tpl(n: &str) -> Tpl {
    let c = Chain::load(n); let nl = 44; let mut parts = vec![];
    for (k, cl) in c.classes.iter().enumerate() { for j in 0..nl { parts.push(Part { at: cl.pos(c.side, j), block: cl.block(j, false), class: k, j }); } }
    let mut ks = vec![];
    for &(k, r) in &c.kicks { for j in 0..nl { if j % 5 == r { ks.push(c.classes[k].pos(c.side, j)); } } }
    let mut sim = Sim::new(); let blocks: Vec<_> = parts.iter().map(|p| (p.at, p.block)).collect();
    let (hits, _) = run(&mut sim, codes(), &blocks, &ks, 12, 62);
    let glue = c.classes.iter().position(|k| k.kind == *b"Gg").unwrap(); let short = c.classes[glue].short;
    let nc = c.classes.len(); let mut rides = vec![BTreeSet::new(); nc]; let mut fire = vec![0usize; nc];
    for h in &hits {
        if h.t < 30 || h.t > 59 { continue; }
        let Some(l) = h.ids.iter().find(|&&i| parts[i].class == glue).map(|&i| parts[i].j) else { continue };
        if !(15..27).contains(&l) { continue; }
        let s = (h.t / 3 - (l - short) - 4).rem_euclid(5) as usize;
        for &i in &h.ids { rides[parts[i].class].insert((l - parts[i].j, s)); }
        fire[parts[h.piston].class] = s;
    }
    let lay: Vec<i32> = (0..nc).map(|k| rides[k].iter().map(|x| x.0).min().unwrap()).collect();
    let two: Vec<bool> = (0..nc).map(|k| rides[k].iter().any(|x| x.0 > lay[k])).collect();
    let mut pos: Vec<Pos> = parts.iter().map(|p| p.at).collect();
    let id = |k: usize, j: i32| k * nl as usize + j as usize; let l0 = 20i32;
    let mut b = vec![[[0; 3]; 5]; nc]; let mut f = vec![[[0; 3]; 5]; nc];
    let mut d = [0; 3]; let mut face = vec![[0; 3]; nc]; let mut bodyc: Vec<(Pos, u8)> = vec![]; let mut hi = 0;
    for t in 0..60 {
        if t % 3 == 0 && t >= 30 {
            for (l, front) in [(l0, true), (l0 + 1, false)] {
                let s = (t / 3 - (l - short) - 4).rem_euclid(5) as usize; let org = pos[id(glue, l)];
                for k in 0..nc {
                    let j = l0 - lay[k]; let p = sub(pos[id(k, j)], org);
                    if front { b[k][s] = p; if bodyc.len() < nc && s == 1 && !two[k] { bodyc.push((p, c.classes[k].kind[0])); } } else { f[k][s] = p; }
                }
                if front && s == 1 { d = sub(pos[id(glue, l0 + 1)], org); }
            }
        }
        while hi < hits.len() && hits[hi].t == t {
            let h = &hits[hi]; hi += 1;
            if t >= 30 {
                let p = &parts[h.piston]; let k = p.class;
                if two[k] && p.j == l0 - lay[k] && fire[k] > 0 {
                    let up = c.classes[k].kind[1] == b'f'; let l = if up { l0 } else { l0 + 1 };
                    let q = pos[h.piston]; let z = if up { 1 } else { -1 };
                    if let Some(&i) = (1..5).filter_map(|n| h.ids.iter().find(|&&i| pos[i] == [q[0], q[1], q[2] + n * z] && c.classes[parts[i].class].kind[0] == b'G')).next() {
                        face[k] = sub(pos[i], pos[id(glue, l)]);
                    }
                }
            }
            let dz = if h.out == (c.classes[parts[h.piston].class].kind[1] == b'f') { 1 } else { -1 };
            for &i in &h.ids { pos[i][2] += dz; }
        }
    }
    bodyc.sort(); bodyc.dedup();
    let mut v = [[0; 3]; 4];
    for k in 0..nc { if two[k] && fire[k] > 0 { v[fire[k] - 1] = if c.classes[k].kind[1] == b'b' { add(face[k], d) } else { face[k] }; } }
    let mut items = vec![]; let mut sticky = [false; 3];
    for k in 0..nc {
        if !two[k] { continue; }
        let own = if fire[k] > 0 { fire[k] - 1 } else { 2 };
        if fire[k] > 1 { sticky[fire[k] - 2] = c.classes[k].kind[0] == b'S'; }
        let base = v[own];
        items.push(Item {
            own, kind: c.classes[k].kind[0], b: b[k].map(|p| sub(p, base)), f: f[k].map(|p| sub(p, sub(base, d))),
            hang_b: if fire[k] > 0 { rides[k].iter().filter(|x| x.0 == lay[k]).map(|x| x.1).filter(|&s| c.classes[k].kind[1] == b'b' || s < fire[k]).collect() } else { vec![] },
            hang_f: if fire[k] > 0 { rides[k].iter().filter(|x| x.0 > lay[k]).map(|x| x.1).filter(|&s| c.classes[k].kind[1] == b'f' || s > fire[k]).collect() } else { vec![] },
        });
    }
    items.sort_by_key(|i| (i.kind == b'T', i.own));
    Tpl { name: n.into(), items, size: bodyc.len(), body: bodyc, v, d, sticky }
}
fn behind(t: &Tpl, v: &Four) -> Vec<Pat> { t.items.iter().map(|i| at(&i.b, v[i.own])).collect() }
fn before(t: &Tpl, v: &Four) -> Vec<Pat> { t.items.iter().map(|i| at(&i.f, v[i.own])).collect() }
fn clear(ps: &[Pat], g: &[Pos]) -> bool { ps.iter().all(|t| t.iter().all(|p| !g.contains(p))) }
fn hb(t: &Tpl, ps: &[Pat], g: &[Pos]) -> bool { t.items.iter().zip(ps).all(|(i, p)| i.kind == b'T' || i.hang_b.iter().all(|&s| near(g, p[s]))) }
fn hf(t: &Tpl, ps: &[Pat], g: &[Pos]) -> bool { (0..ps.len()).any(|i| t.items[i].own > 0 && t.items[i].kind != b'T' && near(g, ps[i][1])) && t.items.iter().zip(ps).all(|(i, p)| i.kind == b'T' || i.hang_f.iter().all(|&s| near(g, p[s]))) }
fn has(r: Pos, p: Pos, face: usize) -> bool { let up = jsim::step(p, 1); (0..6).any(|d| d != face && jsim::step(p, d as u8) == r) || (r != p && (0..6).any(|d| { let n = jsim::step(up, d); n == r && n != p })) }
fn mask(r: Pos, t: &Tpl, ps: &[Pat]) -> u32 { t.items.iter().zip(ps).filter(|(i, _)| i.kind != b'T').map(|(i, p)| { let s = if i.own == 0 { 2 } else { i.own + 1 }; (has(r, p[s], if i.own == 0 { 2 } else { 3 }) as u32) << i.own }).sum() }
fn reds(t: &Tpl, ps: &[Pat], free: &[Pos], most: usize) -> Vec<Vec<Pos>> {
    let base = if t.name == "yours" { 2 } else { 0 };
    let ms: Vec<(Pos, u32)> = free.iter().filter(|r| !ps.iter().any(|t| t.contains(r))).map(|&r| (r, mask(r, t, ps))).filter(|x| x.1 & !base != 0).map(|x| (x.0, x.1 | base)).collect();
    let mut out = vec![];
    for i in 0..ms.len() {
        if ms[i].1 == 15 { out.push(vec![ms[i].0]); }
        else if most > 1 {
            for j in i + 1..ms.len() {
                if ms[j].1 != 15 && ms[i].1 | ms[j].1 == 15 { out.push(vec![ms[i].0, ms[j].0]); }
                else if most > 2 && ms[j].1 != 15 {
                    for l in j + 1..ms.len() {
                        if ms[l].1 != 15 && ms[i].1 | ms[l].1 != 15 && ms[j].1 | ms[l].1 != 15 && ms[i].1 | ms[j].1 | ms[l].1 == 15 {
                            out.push(vec![ms[i].0, ms[j].0, ms[l].0]);
                        }
                    }
                }
            }
        }
    }
    out
}
fn fill(g: &[Pos], red: &[Pos], size: usize, next: &[Pos], d: Pos, taken: &[&[Pat]], r: &mut Rng) -> Option<Vec<Pos>> {
    let far = [d[0], d[1], d[2] - 1]; if held(red, next, far) > 0 { return None; }
    let room = size.checked_sub(g.len() + red.len())?;
    let mut spots: Vec<Pos> = round(g).into_iter().filter(|p| !red.contains(p) && !taken.iter().any(|t| t.iter().any(|t| t.contains(p))) && !next.contains(&sub(*p, d)) && !next.contains(&sub(*p, far)) && !near(next, sub(*p, far))).collect();
    let mut out = vec![];
    for _ in 0..room { if spots.is_empty() { return None; } let i = r.n(spots.len()); out.push(spots.swap_remove(i)); }
    Some(out)
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Body { glue: Vec<Pos>, red: Vec<Pos>, fill: Vec<Pos>, t: usize, v: Four, d: Pos, sticky: [bool; 3] }
fn cells(t: &[Tpl], b: &Body, n: i32) -> Option<Vec<Cellx>> {
    let mut out = vec![]; let mut org = [0; 3];
    for l in 0..n {
        let s = slot(l); let gl = if l % 2 == 0 { Block::Honey } else { Block::Slime };
        for (m, &p) in b.glue.iter().enumerate() { out.push(Cellx { at: add(p, org), block: gl, l, item: m, second: false, anchor: m == 0, role: Role::Body }); }
        for (m, &p) in b.red.iter().chain(&b.fill).enumerate() { out.push(Cellx { at: add(p, org), block: if m < b.red.len() { Block::Redstone } else { Block::Glass }, l, item: 200 + m, second: false, anchor: false, role: Role::Body }); }
        for i in &t[b.t].items {
            out.push(Cellx { at: add(add(i.b[s], b.v[i.own]), org), block: if i.kind == b'T' { Block::Terracotta(2) } else { Block::Piston { sticky: i.own == 0 || b.sticky[i.own - 1], face: if i.own == 0 { 2 } else { 3 }, extended: false } }, l, item: 300 + i.own, second: false, anchor: false, role: if i.kind == b'T' { Role::Extra } else { [Role::P1, Role::U1, Role::P2, Role::U2][i.own] } });
        }
        org = add(org, b.d); if s != 1 { org[2] -= 1; }
    }
    let mut used = HashSet::with_capacity(out.len());
    out.iter().all(|c| used.insert(c.at)).then_some(out)
}
fn start(c: &[Cellx], order: usize) -> Vec<Pos> {
    let mut v: Vec<(usize, Pos)> = c.iter().filter(|x| x.item >= 300 && x.role != Role::Extra).filter_map(|x| {
        let own = x.item - 300; let res = [4, 4, 3, 2][own];
        let rank = [[0, 3, 2, 1], [2, 3, 1, 0], [0, 1, 2, 3]][order][own];
        (x.l.rem_euclid(5) == res).then_some((rank, x.at))
    }).collect();
    v.sort_by_key(|x| x.0); v.into_iter().map(|x| x.1).collect()
}
fn test(sim: &mut Sim, codes: [u8; 2], c: &[Cellx], order: usize, (a, b): (i32, i32), until: i32, limit: usize) -> (usize, usize) {
    let m = Machine { blocks: c.iter().map(|c| (c.at, c.block)).collect(), ..Machine::default() };
    if sim.start(&m, limit).is_err() { return (0, 1); }
    let mut at: HashMap<Pos, usize> = m.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    for p in &start(c, order) { if let Block::Piston { sticky, face, .. } = m.blocks[at[p]].1 { let _ = sim.push_event(Event { at: *p, block: codes[sticky as usize], data: [0, face] }); } }
    let ex: Vec<Vec<i32>> = (a..b).map(|l| expected(l, 0, until.min(3 * l - 9))).collect();
    let all = ex.iter().map(|e| e.len()).sum(); let mut n = vec![0usize; ex.len()];
    for t in 0..until {
        if sim.tick().is_err() { break; }
        for s in sim.strokes() {
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let ids: Vec<(Pos, usize)> = s.blocks.iter().filter_map(|p| at.remove(p).map(|i| (jsim::step(*p, way), i))).collect();
            for (p, i) in ids {
                at.insert(p, i);
                if c[i].anchor && (a..b).contains(&c[i].l) {
                    let l = (c[i].l - a) as usize;
                    if t < 3 * c[i].l - 9 { if ex[l].get(n[l]) == Some(&t) { n[l] += 1; } else { return (n.iter().sum(), all); } }
                }
            }
        }
        for l in 0..ex.len() { if ex[l].get(n[l]).is_some_and(|&x| x <= t) { return (n.iter().sum(), all); } }
    }
    (n.iter().sum(), all)
}
fn fam(t: &[Tpl], b: &Body) -> String { let o = b.v[0]; format!("{} step {:?} pushes {:?} {:?} {:?}", t[b.t].name, b.d, sub(b.v[1], o), sub(b.v[2], o), sub(b.v[3], o)) }
fn fmt_pos_list(v: &[Pos]) -> String { v.iter().map(|p| format!("{},{},{}", p[0], p[1], p[2])).collect::<Vec<_>>().join(";") }
fn parse_pos_list(s: &str) -> Vec<Pos> { if s.is_empty() { return vec![]; } s.split(';').map(|x| { let v: Vec<i32> = x.split(',').map(|y| y.parse().unwrap()).collect(); [v[0], v[1], v[2]] }).collect() }
fn body_to_line(b: &Body, o: usize) -> String {
    format!("{}|{}|{}|{}|{}|{}|{}|{}", b.t, o, fmt_pos_list(&b.glue), fmt_pos_list(&b.red), fmt_pos_list(&b.fill), fmt_pos_list(&b.v), format!("{},{},{}", b.d[0], b.d[1], b.d[2]), b.sticky.iter().map(|x| if *x { '1' } else { '0' }).collect::<String>())
}
fn body_from_line(l: &str) -> (Body, usize) {
    let w: Vec<&str> = l.split('|').collect();
    let vv = parse_pos_list(w[5]); let dd = parse_pos_list(w[6])[0];
    let sb = w[7].as_bytes();
    (Body { t: w[0].parse().unwrap(), glue: parse_pos_list(w[2]), red: parse_pos_list(w[3]), fill: parse_pos_list(w[4]), v: [vv[0], vv[1], vv[2], vv[3]], d: dd, sticky: [sb[0] == b'1', sb[1] == b'1', sb[2] == b'1'] }, w[1].parse().unwrap())
}

fn name(b: &Block) -> String { match b { Block::Honey => "honey_block".into(), Block::Slime => "slime_block".into(), Block::Redstone => "redstone_block".into(), Block::Terracotta(_) => "cyan_glazed_terracotta facing=north".into(), Block::Piston { sticky, face, .. } => format!("piston sticky={} facing={} extended=0", *sticky as u8, ["down", "up", "north", "south", "west", "east"][*face as usize]), _ => "glass".into() } }
#[derive(Clone)] struct Eb { at: Pos, block: Block, mv: [bool; 5], tag: String, kick: usize }
fn load_engine(f: &str) -> Vec<Eb> { std::fs::read_to_string(f).unwrap().lines().map(|l| { let w: Vec<&str> = l.split(' ').collect(); let n = |i: usize| w[i].parse::<i32>().unwrap(); let k = w[3]; let block = if k.starts_with("slime") { Block::Slime } else if k.starts_with("honey") { Block::Honey } else if k.starts_with("redstone") { Block::Redstone } else if k.starts_with("cyan") { Block::Terracotta(2) } else { Block::Piston { sticky: k.contains("sticky=1"), face: if k.contains("south") { 3 } else { 2 }, extended: false } }; let m: Vec<bool> = w[4].bytes().map(|b| b == b'1').collect(); Eb { at: [n(0), n(1), n(2)], block, mv: [m[0], m[1], m[2], m[3], m[4]], tag: w[5].into(), kick: w[6].parse().unwrap() } }).collect() }
#[derive(Clone)] struct Piece { at: Pos, block: Block, l: i32, item: usize, anchor: bool, mv: Option<[bool; 5]> }
#[derive(Clone)] struct Base { ps: Vec<Piece>, tag: Vec<u8>, ks: Vec<Pos>, pos: Vec<[Pos; 5]>, l0: i32 }
fn based(mut ps: Vec<Piece>, tag: Vec<u8>, ks: Vec<Pos>, limit: usize, codes: [u8; 2]) -> Option<Base> {
    let mut sim = Sim::new(); let m = Machine { blocks: ps.iter().map(|c| (c.at, c.block)).collect(), ..Machine::default() };
    sim.start(&m, limit).ok()?; let mut at: HashMap<Pos, usize> = m.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    for p in &ks { if let Block::Piston { sticky, face, .. } = m.blocks[at[p]].1 { sim.push_event(Event { at: *p, block: codes[sticky as usize], data: [0, face] }).ok()?; } }
    let mut now: Vec<Pos> = ps.iter().map(|p| p.at).collect(); let mut pos = vec![[[0; 3]; 5]; ps.len()]; let mut mv = vec![[false; 5]; ps.len()];
    for t in 0..15 {
        if t % 3 == 0 { for i in 0..ps.len() { pos[i][t / 3] = now[i]; } }
        sim.tick().ok()?;
        for s in sim.strokes() {
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let ids: Vec<(Pos, usize)> = s.blocks.iter().filter_map(|p| at.remove(p).map(|i| (jsim::step(*p, way), i))).collect();
            for (p, i) in ids { at.insert(p, i); now[i] = p; mv[i][t / 3] = true; }
        }
    }
    for i in 0..ps.len() { if tag[i] < 2 { ps[i].mv = Some(mv[i]); } }
    let l0 = ps.iter().zip(&tag).filter(|(p, g)| **g == 2 && p.item < 300).map(|x| x.0.l).min()?;
    Some(Base { ps, tag, ks, pos, l0 })
}
fn fly(sim: &mut Sim, codes: [u8; 2], ps: &[Piece], kicks: &[Pos], until: i32, limit: usize, end: i32, lf: i32) -> (i32, u8, i32) {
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
        for &i in &open {
            if ps[i].l >= 0 && t >= 3 * (ps[i].l - lf) - 15 { continue; }
            if ps[i].l < 0 || t < 12 * (end - ps[i].l) - 20 { return (t, if ps[i].l < 0 { 1 } else { 2 }, n); }
        }
        let q = t.div_euclid(3).rem_euclid(5) as usize;
        for (i, p) in ps.iter().enumerate() {
            if let Some(mv) = &p.mv { if moved[i] != (t % 3 == 0 && mv[q]) { return (t, 1, n); } }
            else if p.anchor && t < 3 * (p.l - lf) - 12 && t < 12 * (end - p.l) - 20 {
                let want = t % 3 == 0 && (t / 3 - p.l - 4).rem_euclid(5) != 0;
                if moved[i] != want { return (t, 2, n); }
                n += want as i32;
            }
        }
    }
    (until, 0, n)
}
#[derive(Clone)] struct Rear { score: i32, who: u8, n: i32, b: usize, e: usize, r: usize, layers: i32, off: Pos, add: Vec<(Pos, Block)>, addm: Vec<(Pos, Block)>, first: bool, drop: u8, mix: u64 }
fn build(b: &Base, eng: &[Eb], h: &Rear, m: i32) -> (Vec<Piece>, Vec<Pos>) {
    let fm: [bool; 5] = [0, 1, 2, 3, 4].map(|q| q != h.r);
    let mut ps: Vec<Piece> = b.ps.iter().zip(&b.tag).filter(|(p, g)| **g < 2 || p.l < m || (p.l == m && (p.item < 300 || h.drop >> (p.item - 300) & 1 == 0))).map(|x| x.0.clone()).collect();
    let have: HashSet<Pos> = ps.iter().map(|p| p.at).collect();
    let k1: Vec<Pos> = b.ks.iter().copied().filter(|k| have.contains(k)).collect();
    for a in &h.addm { ps.push(Piece { at: a.0, block: a.1, l: m, item: 250, anchor: true, mv: None }); }
    for x in eng { ps.push(Piece { at: jp(x.at, h.off), block: x.block, l: -2, item: 0, anchor: false, mv: Some(x.mv) }); }
    for a in &h.add { ps.push(Piece { at: jp(a.0, h.off), block: a.1, l: -2, item: 1, anchor: false, mv: Some(fm) }); }
    let mut ek: Vec<(usize, Pos)> = eng.iter().filter(|e| e.kick > 0).map(|e| (e.kick, jp(e.at, h.off))).collect();
    ek.sort(); let k2: Vec<Pos> = ek.into_iter().map(|x| x.1).collect();
    if h.mix > 0 {
        let mut g = Rng(h.mix.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let (mut i, mut j) = (0, 0); let mut o = vec![];
        while i < k1.len() || j < k2.len() {
            if j == k2.len() || (i < k1.len() && g.n(k1.len() + k2.len() - i - j) < k1.len() - i) { o.push(k1[i]); i += 1; } else { o.push(k2[j]); j += 1; }
        }
        return (ps, o);
    }
    (ps, if h.first { k2.into_iter().chain(k1).collect() } else { k1.into_iter().chain(k2).collect() })
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mode = &a[0];
    let limit = env("LIMIT", 16);
    let codes = codes();
    let t = vec![tpl("4"), tpl("yours")];
    if mode == "scan" {
        let threads: usize = a[1].parse().unwrap();
        let extra = env("EXTRA", 2);
        let tries = env("TRIES", 24);
        let lo_sh = env("SH_LO", 0);
        let sh = shapes(7);
        let hi_sh = env("SH_HI", sh.len()).min(sh.len());
        let out_file = std::env::var("OUT_FILE").unwrap_or("hook/pl16_bodies.txt".into());
        println!("scan: LIMIT={limit} EXTRA={extra} TRIES={tries} shapes {lo_sh}..{hi_sh} / {}", sh.len());
        let t0 = std::time::Instant::now();
        let next = AtomicUsize::new(lo_sh);
        let cn = AtomicUsize::new(0); let rn = AtomicUsize::new(0);
        let (tt, sh, nx, cn, rn) = (&t, &sh, &next, &cn, &rn);
        let res: Vec<(Body, usize)> = std::thread::scope(|s| {
            let v: Vec<_> = (0..threads).map(|th| s.spawn(move || {
                let mut r = Rng(7919 * (th as u64 + 3) + 17);
                let mut sim = Sim::new();
                let mut out = vec![];
                loop {
                    let i = nx.fetch_add(1, Relaxed);
                    if i >= hi_sh { break; }
                    let g = &sh[i]; let ring = round(g);
                    for (ti, t0) in tt.iter().enumerate() {
                        if g.len() >= t0.size + extra { continue; }
                        let pit = t0.items.iter().find(|i| i.own == 0).unwrap();
                        for &p in g {
                            if !clear(&[at(&pit.f, p)], g) { continue; }
                            let mut ds: Vec<Pos> = ring.iter().map(|&q| sub(sub(q, pit.b[1]), p)).collect();
                            ds.sort(); ds.dedup();
                            for d in ds {
                                if d[2] >= 0 { continue; }
                                let far = [d[0], d[1], d[2] - 1];
                                if g.iter().any(|&p| [d, far].iter().any(|&e| g.contains(&sub(p, e)))) { continue; }
                                let pb = at(&pit.b, add(p, d));
                                if !clear(&[pb], g) || !pit.hang_b.iter().all(|&s| near(g, pb[s])) { continue; }
                                let good: Vec<Vec<Pos>> = (1..4).map(|own| g.iter().copied().filter(|&u| t0.items.iter().filter(|i| i.own == own).all(|i| { let (b, f) = (at(&i.b, u), at(&i.f, sub(u, d))); clear(&[b, f], g) && (i.kind == b'T' || (i.hang_b.iter().all(|&s| near(g, b[s])) && i.hang_f.iter().all(|&s| near(g, f[s])))) })).collect()).collect();
                                for &u2 in &good[0] { for &u3 in &good[1] { for &u4 in &good[2] {
                                    let v = [add(p, d), u2, u3, u4];
                                    let ps = behind(t0, &v); let fs = before(t0, &v.map(|q| sub(q, d)));
                                    if !apart(&ps) || !hf(t0, &fs, g) || !fs.iter().all(|a| ps.iter().all(|c| (0..5).all(|s| a[s] != c[s]))) { continue; }
                                    for red in reds(t0, &ps, &ring, t0.size + extra.min(2) - g.len()) {
                                        if g.len() + red.len() > t0.size + extra || fs.iter().any(|t| t.iter().any(|p| red.contains(p))) { continue; }
                                        cn.fetch_add(1, Relaxed);
                                        let mut keep = None;
                                        for n in 0..tries {
                                            let sz = t0.size + (n / 8) % (extra + 1);
                                            let Some(fl) = fill(g, &red, sz, g, d, &[&ps, &fs], &mut r) else { continue };
                                            let b = Body { glue: g.clone(), red: red.clone(), fill: fl, t: ti, v, d, sticky: [n & 1 == 1, n & 2 == 2, n & 4 == 4] };
                                            let Some(c) = cells(tt, &b, 20) else { continue };
                                            let q = test(&mut sim, codes, &c, n % 3, (10, 15), 30, limit);
                                            rn.fetch_add(1, Relaxed);
                                            if q.0 == q.1 { keep = Some((b, n % 3)); break; }
                                        }
                                        if let Some(k) = keep { out.push(k); }
                                    }
                                }}}
                            }
                        }
                    }
                }
                out
            })).collect();
            v.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        let mut fams: BTreeMap<String, usize> = BTreeMap::new();
        let mut fp = std::fs::File::create(&out_file).unwrap();
        for (b, o) in &res {
            *fams.entry(fam(&t, b)).or_insert(0) += 1;
            writeln!(fp, "{}", body_to_line(b, *o)).unwrap();
        }
        println!("scan done {:?}: cands={} runs={} full={} families={}", t0.elapsed(), cn.load(Relaxed), rn.load(Relaxed), res.len(), fams.len());
    } else if mode == "rear" {
        let secs: u64 = a[1].parse().unwrap();
        let threads: usize = a[2].parse().unwrap();
        let eng_list = &a[3];
        let in_file = std::env::var("IN_FILE").unwrap_or("hook/pl16_bodies.txt".into());
        let cap = env("ADD", 1);
        let per = env("PER", 2);
        let more = env("MORE", 0) as i32;
        let least = env("LEAST", 3) as i32;
        let nl = 26i32; let lm = nl - 6;
        let mut fams: BTreeMap<String, Vec<(Body, usize)>> = BTreeMap::new();
        for l in std::fs::read_to_string(&in_file).unwrap().lines() {
            if l.trim().is_empty() { continue; }
            let (b, o) = body_from_line(l);
            let f = fam(&t, &b);
            let v = fams.entry(f).or_default();
            if v.len() < per { v.push((b, o)); }
        }
        let mut names = vec![]; let mut bases = vec![]; let mut bodies = vec![];
        for (f, (nm, v)) in fams.iter().enumerate() {
            for (bd, o) in v {
                let Some(c) = cells(&t, bd, nl) else { continue };
                let ps: Vec<Piece> = c.iter().map(|x| Piece { at: x.at, block: x.block, l: x.l, item: x.item, anchor: x.anchor, mv: None }).collect();
                let ks = start(&c, *o);
                if fly(&mut Sim::new(), codes, &ps, &ks, 50, limit, nl, 0).0 < 50 { continue; }
                let tag = vec![2; ps.len()];
                let Some(mut b) = based(ps, tag, ks, limit, codes) else { continue };
                b.l0 = lm - 4;
                names.push(format!("f{f} {}", nm.replace(' ', "")));
                bodies.push(body_to_line(bd, *o));
                bases.push(b);
            }
        }
        let engs: Vec<(String, Vec<Eb>)> = eng_list.split(',').map(|n| (n.to_string(), load_engine(&format!("hook/eng_{n}.txt")))).collect();
        let mut jobs = vec![];
        for b in 0..bases.len() {
            for e in 0..engs.len() {
                let mut rs: Vec<usize> = engs[e].1.iter().filter(|x| x.tag.starts_with('c')).map(|x| x.mv.iter().position(|m| !m).unwrap()).collect();
                rs.sort(); rs.dedup();
                let only_r = std::env::var("ONLY_R").ok().map(|v| v.parse::<usize>().unwrap());
                for r in rs {
                    if only_r.is_some_and(|o| o != r) { continue; }
                    let n = (least..least + 5).find(|n| slot(bases[b].l0 + n) == (5 - r) % 5).unwrap();
                    for x in -12..13i32 { for k in 0..=more { jobs.push((b, e, r, n + 5 * k, x)); } }
                }
            }
        }
        let mut r0 = Rng(5150);
        for i in (1..jobs.len()).rev() { jobs.swap(i, r0.n(i + 1)); }
        println!("rear: LIMIT={limit} ADD={cap} families={} chains={} jobs={}", fams.len(), bases.len(), jobs.len());
        let (nx, tn, rn) = (&AtomicUsize::new(0), &AtomicUsize::new(0), &AtomicUsize::new(0));
        let t1 = std::time::Instant::now();
        let (jobs, engs, bases) = (&jobs, &engs, &bases);
        let mut hits: Vec<Rear> = std::thread::scope(|s| {
            let v: Vec<_> = (0..threads).map(|_| s.spawn(move || {
                let mut sim = Sim::new(); let mut out = vec![];
                loop {
                    let i = nx.fetch_add(1, Relaxed);
                    if i >= jobs.len() || t1.elapsed().as_secs() > secs { break; }
                    let (bi, e, r, n, x) = jobs[i]; let b = &bases[bi]; let eng = &engs[e].1;
                    let m = b.l0 + n - 1; let fm: [bool; 5] = [0, 1, 2, 3, 4].map(|q| q != r);
                    let inf = |i: usize| eng[i].tag.starts_with('c') && eng[i].mv == fm;
                    let ep: Vec<HashMap<Pos, usize>> = (0..5).map(|q| eng.iter().enumerate().map(|(i, x)| ([x.at[0], x.at[1], x.at[2] + made(&x.mv, q)], i)).collect()).collect();
                    let sel: Vec<usize> = (0..b.ps.len()).filter(|&i| b.tag[i] < 2 || b.ps[i].l < m || (b.ps[i].l == m && b.ps[i].item != 300)).collect();
                    let us: Vec<usize> = (0..b.ps.len()).filter(|&i| b.tag[i] == 2 && b.ps[i].l == m && b.ps[i].item > 300 && matches!(b.ps[i].block, Block::Piston { .. })).collect();
                    if us.len() != 3 { continue; }
                    let c = b.ps[us[0]].at;
                    let kp: Vec<HashSet<Pos>> = (0..5).map(|q| sel.iter().map(|&i| b.pos[i][q]).collect()).collect();
                    let fkind = eng.iter().enumerate().find(|(i, x)| inf(*i) && isglue(&x.block)).map(|x| x.1.block).unwrap();
                    for y in c[1] - 12..c[1] + 9 { for z in c[2] - 14..c[2] + 9 {
                        let off = [c[0] + x - 3, y, z];
                        if !(0..5).all(|q| ep[q].keys().all(|&p| !kp[q].contains(&jp(p, off)))) { continue; }
                        let fglue = |p: Pos| (0..6).any(|d| ep[0].get(&jsim::step(p, d)).is_some_and(|&i| inf(i) && isglue(&eng[i].block)));
                        let see = |i: usize, q: usize| { let p = sub(b.pos[i][q], off); [p[0], p[1], p[2] - made(&fm, q)] };
                        let mut need: Vec<Vec<Pos>> = vec![]; let mut have = 0;
                        for &i in &us { let own = b.ps[i].item - 300; for s in own + 1..5 { let p = see(i, (r + s) % 5); if fglue(p) { have += 1; } else { need.push((0..6).map(|d| jsim::step(p, d)).collect()); } } }
                        for &i in &us { let own = b.ps[i].item - 300; let q = (r + own) % 5; let a = b.pos[i][q]; if !(0..6).any(|d| ep[q].get(&sub(jsim::step(a, d), off)).is_some_and(|&i| eng[i].mv[q])) { let p = see(i, q); need.push((0..6).map(|d| jsim::step(p, d)).collect()); } }
                        if have + 2 * cap < 6 { continue; }
                        let busy: HashSet<Pos> = (0..5).flat_map(|q| sel.iter().map(move |&i| (i, q))).map(|(i, q)| see(i, q)).collect();
                        let ebusy: HashSet<Pos> = (0..5).flat_map(|q| ep[q].keys().map(move |&p| [p[0], p[1], p[2] - made(&fm, q)])).collect();
                        let free = |p: Pos| !busy.contains(&p) && !ebusy.contains(&p);
                        let mut sets: Vec<Vec<Pos>> = vec![];
                        let mut stack: VecDeque<Vec<Pos>> = VecDeque::from([vec![]]);
                        let mut guard = 0;
                        while let Some(cur) = stack.pop_front() {
                            guard += 1; if guard > 8000 || sets.len() >= 32 { break; }
                            let Some(nd) = need.iter().find(|n| !n.iter().any(|p| cur.contains(p))) else { if !sets.contains(&cur) { sets.push(cur); } continue; };
                            if cur.len() >= cap { continue; }
                            let on = |p: Pos| fglue(p) || (0..6).any(|d| cur.contains(&jsim::step(p, d)));
                            for &p in nd {
                                if !free(p) || cur.contains(&p) { continue; }
                                if on(p) { let mut c = cur.clone(); c.push(p); stack.push_back(c); }
                                else if cur.len() + 2 <= cap { for d in 0..6 { let m = jsim::step(p, d); if free(m) && on(m) && !cur.contains(&m) { let mut c = cur.clone(); c.push(m); c.push(p); stack.push_back(c); } } }
                            }
                        }
                        for set in sets {
                            tn.fetch_add(1, Relaxed); let mut best: Option<Rear> = None;
                            for k in 0..14usize {
                                let mut h = Rear { score: -1, who: 0, n: 0, b: bi, e, r, layers: n, off, add: set.iter().map(|&p| (p, fkind)).collect(), addm: vec![], first: k % 2 == 0, drop: if k % 4 < 2 { 1 } else { 0 }, mix: if k < 4 { 0 } else { k as u64 } };
                                let (ps, ks) = build(b, eng, &h, m);
                                let q = fly(&mut sim, codes, &ps, &ks, 48, limit, 100000, 0);
                                rn.fetch_add(1, Relaxed); (h.score, h.who, h.n) = q;
                                if best.as_ref().is_none_or(|b| (q.0, q.2) > (b.score, b.n)) { best = Some(h); }
                            }
                            if let Some(b) = best { if b.score > 0 { out.push(b); } }
                        }
                    }}
                    if out.len() > 4000 { out.sort_by_key(|h| std::cmp::Reverse((h.score, h.n))); out.truncate(1500); }
                }
                out
            })).collect();
            v.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        hits.sort_by_key(|h| std::cmp::Reverse((h.score, h.n)));
        let show = |v: &[Rear]| { let mut hist: BTreeMap<(i32, u8), usize> = BTreeMap::new(); for h in v { *hist.entry((h.score, h.who)).or_insert(0) += 1; } format!("{hist:?}") };
        println!("jobs done {}, places {}, runs {}, {:?}\nfirst wrong: {}", nx.load(Relaxed).min(jobs.len()), tn.load(Relaxed), rn.load(Relaxed), t1.elapsed(), show(&hits));
        let t2 = std::time::Instant::now(); let es = env("EVO", 60) as u64;
        let mut seeds = vec![]; let mut cnt: HashMap<(usize, usize, usize, i32), usize> = HashMap::new();
        for h in &hits { let c = cnt.entry((h.b, h.e, h.r, h.score)).or_insert(0); *c += 1; if *c <= env("SAME", 12) && seeds.len() < 500 { seeds.push(h.clone()); } }
        let (seeds, sx) = (&seeds, &AtomicUsize::new(0));
        let mut won: Vec<Rear> = std::thread::scope(|s| {
            let v: Vec<_> = (0..threads).map(|th| s.spawn(move || {
                let mut rng = Rng(77773 * (th as u64 + 3)); let mut sim = Sim::new(); let mut out = vec![];
                loop {
                    if t2.elapsed().as_secs() > es || seeds.is_empty() { break; }
                    let mut cur = seeds[sx.fetch_add(1, Relaxed) % seeds.len()].clone();
                    let b = &bases[cur.b]; let eng = &engs[cur.e].1; let m = b.l0 + cur.layers - 1;
                    let fm: [bool; 5] = [0, 1, 2, 3, 4].map(|q| q != cur.r);
                    let fixed: Vec<Pos> = cur.add.iter().map(|a| a.0).collect();
                    let mut top = cur.clone(); let mut calm = 0;
                    for k in 0..1500 {
                        if k % 32 == 0 && t2.elapsed().as_secs() > es { break; }
                        let mut h = cur.clone();
                        for _ in 0..1 + rng.n(3) {
                            let onm = rng.n(2) == 0;
                            match rng.n(10) {
                                0..=4 => {
                                    let glue: Vec<(Pos, Block)> = if onm { b.ps.iter().zip(&b.tag).filter(|(p, g)| **g == 2 && p.l == m && p.item < 200 && isglue(&p.block)).map(|x| (x.0.at, x.0.block)).chain(h.addm.iter().filter(|a| isglue(&a.1)).copied()).collect() } else { eng.iter().filter(|x| x.tag.starts_with('c') && x.mv == fm && isglue(&x.block)).map(|x| (x.at, x.block)).chain(h.add.iter().filter(|a| isglue(&a.1)).copied()).collect() };
                                    let g = glue[rng.n(glue.len())]; let p = jsim::step(g.0, rng.n(6) as u8);
                                    let bl = match rng.n(12) { 0..=3 => Block::Glass, 4..=6 => g.1, 7..=8 => Block::Redstone, 9 => Block::Terracotta(2), _ => Block::Piston { sticky: rng.n(2) == 0, face: rng.n(6) as u8, extended: false } };
                                    let v = if onm { &mut h.addm } else { &mut h.add };
                                    if v.len() < 7 && !v.iter().any(|a| a.0 == p) { v.push((p, bl)); }
                                }
                                5..=6 => { let v = if onm { &mut h.addm } else { &mut h.add }; if !v.is_empty() { let i = rng.n(v.len()); v.swap_remove(i); } }
                                7 => { let v = if onm { &mut h.addm } else { &mut h.add }; if !v.is_empty() { let i = rng.n(v.len()); v[i].1 = [Block::Glass, Block::Slime, Block::Honey, Block::Redstone][rng.n(4)]; } }
                                8 => match rng.n(4) { 0 => { h.first = !h.first; h.mix = 0; } 1 => h.drop ^= 1, _ => h.mix = 1 + rng.n(5000) as u64 },
                                _ => {}
                            }
                        }
                        if fixed.iter().any(|p| !h.add.iter().any(|a| a.0 == *p && isglue(&a.1))) { continue; }
                        let (ps, ks) = build(b, eng, &h, m);
                        (h.score, h.who, h.n) = fly(&mut sim, codes, &ps, &ks, 48, limit, 100000, 0);
                        calm += 1;
                        let key = |h: &Rear| (h.score, h.n, -((h.add.len() + h.addm.len()) as i32));
                        if key(&h) >= key(&cur) || (h.score == cur.score && rng.n(6) == 0) || (h.score + 3 >= cur.score && rng.n(60) == 0) { cur = h.clone(); }
                        if key(&h) > key(&top) { if h.score > top.score { calm = 0; } top = h; }
                        if calm > 600 && top.score < 48 { break; }
                    }
                    out.push(top);
                }
                out
            })).collect();
            v.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        won.sort_by_key(|h| (std::cmp::Reverse((h.score, h.n)), h.add.len() + h.addm.len()));
        println!("after repair ({} seeds): {}", won.len(), show(&won));
        let out = std::env::var("OUT").unwrap_or("hook/r16_pure".into());
        std::fs::create_dir_all(&out).unwrap();
        let mut seen = HashMap::new();
        won.retain(|h| { let c = seen.entry((h.b, h.e, h.r)).or_insert(0); *c += 1; *c <= 2 });
        for (i, h) in won.iter().take(env("KEEP", 24)).enumerate() {
            println!("REAR {i} t {} who {} front {} rear {} rest {} layers {} off {:?} add {:?} addm {:?} first {} drop {}\n    BODY {}", h.score, h.who, names[h.b], engs[h.e].0, h.r, h.layers, h.off, h.add, h.addm, h.first, h.drop, bodies[h.b]);
            let b = &bases[h.b]; let (ps, ks) = build(b, &engs[h.e].1, h, b.l0 + h.layers - 1);
            std::fs::write(format!("{out}/r{i}.txt"), ps.iter().map(|p| format!("{} {} {} {}\n", p.at[0], p.at[1], p.at[2], name(&p.block))).collect::<String>()).unwrap();
            std::fs::write(format!("{out}/r{i}.layers"), ps.iter().map(|p| format!("{} {} {} {} {} {}\n", p.at[0], p.at[1], p.at[2], if p.mv.is_none() { "chain" } else if p.l == -2 { "rear" } else { "engine" }, p.l, p.item)).collect::<String>()).unwrap();
            std::fs::write(format!("{out}/r{i}.kicks"), ks.iter().map(|p| format!("{},{},{}\n", p[0], p[1], p[2])).collect::<String>()).unwrap();
        }
    }
}
