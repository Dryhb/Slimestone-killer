#![allow(warnings)]
// Front-hook searcher for adapted flat 3+1 chain `chain_4_w1_PL14-18_b13` (13 b/l, PL14-18).
// Tests ALL 8 engines (e48,e48m,fm987,fm987m,v2,v2m,pat7,pat7m) x 8 (x,y) orientations x front cut layer.
// Usage: LIMIT=15 ADD=4 EVO=90 OUT=hook/c4w1_15 hook_c4w1 SECS THREADS ENGINES
use sj::*;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Rng(u64);
impl Rng {
    fn n(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % n
    }
}
fn env(n: &str, d: usize) -> usize {
    std::env::var(n).ok().map_or(d, |x| x.parse().unwrap())
}
fn jp(a: Pos, b: Pos) -> Pos { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: Pos, b: Pos) -> Pos { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn isglue(b: &Block) -> bool { matches!(b, Block::Slime | Block::Honey) }
fn made(mv: &[bool; 5], q: usize) -> i32 { (0..q).filter(|&i| mv[i]).count() as i32 }
fn has(r: Pos, p: Pos, face: usize) -> bool {
    let up = jsim::step(p, 1);
    (0..6).any(|d| d != face && jsim::step(p, d as u8) == r)
        || (r != p && (0..6).any(|d| { let n = jsim::step(up, d); n == r && n != p }))
}
fn name(b: &Block) -> String {
    match b {
        Block::Honey => "honey_block".into(),
        Block::Slime => "slime_block".into(),
        Block::Redstone => "redstone_block".into(),
        Block::Terracotta(_) => "cyan_glazed_terracotta facing=north".into(),
        Block::Piston { sticky, face, .. } => format!(
            "piston sticky={} facing={} extended=0",
            *sticky as u8,
            ["down", "up", "north", "south", "west", "east"][*face as usize]
        ),
        _ => "glass".into(),
    }
}
fn round(g: &[Pos]) -> Vec<Pos> {
    let mut r: Vec<Pos> = g.iter().flat_map(|&p| (0..6).map(move |d| jsim::step(p, d))).filter(|p| !g.contains(p)).collect();
    r.sort();
    r.dedup();
    r
}

#[derive(Clone)]
struct Eb { at: Pos, block: Block, mv: [bool; 5], tag: String, kick: usize }
fn load_engine(f: &str) -> Vec<Eb> {
    std::fs::read_to_string(f).unwrap().lines().map(|l| {
        let w: Vec<&str> = l.split(' ').collect();
        let n = |i: usize| w[i].parse::<i32>().unwrap();
        let k = w[3];
        let block = if k.starts_with("slime") { Block::Slime }
            else if k.starts_with("honey") { Block::Honey }
            else if k.starts_with("redstone") { Block::Redstone }
            else if k.starts_with("cyan") { Block::Terracotta(2) }
            else { Block::Piston { sticky: k.contains("sticky=1"), face: if k.contains("south") { 3 } else { 2 }, extended: false } };
        let m: Vec<bool> = w[4].bytes().map(|b| b == b'1').collect();
        Eb { at: [n(0), n(1), n(2)], block, mv: [m[0], m[1], m[2], m[3], m[4]], tag: w[5].into(), kick: w[6].parse().unwrap() }
    }).collect()
}
fn parse(k: &str) -> Block {
    if k.starts_with("slime") { Block::Slime }
    else if k.starts_with("honey") { Block::Honey }
    else if k.starts_with("redstone") { Block::Redstone }
    else if k.starts_with("cyan") { Block::Terracotta(2) }
    else if k.starts_with("glass") { Block::Glass }
    else {
        Block::Piston {
            sticky: k.contains("sticky=1"),
            face: if k.contains("south") { 3 } else { 2 },
            extended: false,
        }
    }
}

#[derive(Clone)]
struct Cb { at: Pos, block: Block, l: i32, item: usize, anchor: bool }
#[derive(Clone)]
struct RawChain { blocks: Vec<Cb>, kicks: Vec<(i32, Pos)> }

fn load_c4w1() -> RawChain {
    let base = "/home/dryhb/Documents/MC/AI/Slimestone-killer/From_Pingu/chain_starting_engines/adapted_chains/chain_4_w1_PL14-18_b13";
    let tx = std::fs::read_to_string(format!("{base}.txt")).unwrap();
    let kt = std::fs::read_to_string(format!("{base}.kicks")).unwrap();
    let mut blocks = vec![];
    // Extract x=10..14 tile and repeat it cleanly for arbitrary lengths later
    let mut raw: Vec<(Pos, Block)> = vec![];
    for l in tx.lines() {
        let w: Vec<&str> = l.splitn(4, ' ').collect();
        let n = |i: usize| w[i].parse::<i32>().unwrap();
        let p = [n(0), n(1), n(2)];
        if (10..=14).contains(&p[0]) {
            raw.push((p, parse(w[3])));
        }
    }
    let raw_kicks_vec: Vec<Pos> = kt.split_whitespace().map(|s| {
        let v: Vec<i32> = s.split(',').map(|x| x.parse().unwrap()).collect();
        [v[0], v[1], v[2]]
    }).collect();
    // Preserve exact orbit order! For each kick in raw_kicks_vec inside 10..=14, record its rank.
    let raw_kicks_rank: HashMap<Pos, usize> = raw_kicks_vec.iter().enumerate().map(|(i, &p)| (p, i)).collect();
    // Tile 6 repeats (30 layers, l=0..30). Exact step per 5 layers is (5, 0, -9) and honey<->slime swaps!
    let mut kicks_ranked: Vec<(usize, i32, Pos)> = vec![];
    for rep in 0..6i32 {
        let dx = 5 * rep;
        let dz = -9 * rep;
        let swap = rep % 2 == 1;
        for &(p, b) in &raw {
            let l = (p[0] - 10) + 5 * rep;
            let q = [p[0] - 10 + dx, p[1], p[2] + dz];
            let block = match b {
                Block::Honey if swap => Block::Slime,
                Block::Slime if swap => Block::Honey,
                x => x,
            };
            let item = match block {
                Block::Piston { sticky: true, face: 2, .. } => 300, // Q2
                Block::Piston { sticky: false, face: 3, .. } => {
                    if p[1] == 2 { 301 } else if p[1] == 5 { 302 } else { 303 }
                }
                Block::Glass => 202,
                Block::Redstone => if p[2] <= (29 - 2 * (p[0] - 10)) { 200 } else { 201 },
                _ => (p[1] - 2) as usize * 2 + (p[2] & 1) as usize,
            };
            let anchor = isglue(&block) && p[1] == 4;
            if let Some(&rk) = raw_kicks_rank.get(&p) {
                kicks_ranked.push((rk, l, q));
            }
            blocks.push(Cb { at: q, block, l, item, anchor });
        }
    }
    kicks_ranked.sort_by_key(|&(rk, l, _)| (rk, l));
    let kicks = kicks_ranked.into_iter().map(|(_, l, q)| (l, q)).collect();
    RawChain { blocks, kicks }
}

fn orient(p: Pos, o: usize) -> Pos {
    let (mut x, mut y) = (p[0], p[1]);
    if o & 1 != 0 { x = -x; }
    if o & 2 != 0 { y = -y; }
    if o & 4 != 0 { std::mem::swap(&mut x, &mut y); }
    [x, y, p[2]]
}

#[derive(Clone)]
struct Piece { at: Pos, block: Block, l: i32, item: usize, anchor: bool, mv: Option<[bool; 5]> }

// Cut chain at layer l0 (keeping l >= l0), mirror/rotate by o, optionally swap honey/slime,
// optionally keep subset of l0-1's Q2/G/R blocks (not needed — l0 itself holds Q2!).
// Wait: l0's own rest slot is (l0 % 5)! Q2 of l0 rests at ((l0 + 1) % 5)!
fn slice_chain(raw: &RawChain, l0: i32, n: i32, o: usize, par: bool, drop_mask: u8) -> Vec<Cb> {
    let mut out = vec![];
    // Find anchor of l0
    let a0 = raw.blocks.iter().find(|b| b.l == l0 && b.anchor).unwrap().at;
    let only_q2 = env("ONLY_Q2", 0) == 1;
    for b in &raw.blocks {
        if b.l < l0 || b.l >= l0 + n { continue; }
        // In hook.rs's tail(), the first layer l0 keeps ONLY its Q2 sticky piston (item 300)
        // when ONLY_Q2=1, so the engine directly drives Q2 without dangling body/P3 blocks!
        if only_q2 && b.l == l0 && b.item != 300 {
            if !(b.item == 202 && (drop_mask & 1 == 0)) && !(b.item == 201 && (drop_mask & 2 == 0)) {
                continue;
            }
        }
        if !only_q2 && b.l == l0 && b.item == 202 && (drop_mask & 1 != 0) { continue; }
        if !only_q2 && b.l == l0 && b.item == 201 && (drop_mask & 2 != 0) { continue; }
        let block = match b.block {
            Block::Honey | Block::Slime => {
                if ((b.l - l0) % 2 == 0) == par { Block::Honey } else { Block::Slime }
            }
            x => x,
        };
        out.push(Cb { at: orient(sub(b.at, a0), o), block, l: b.l, item: b.item, anchor: b.anchor });
    }
    out
}

fn chain_kicks(raw: &RawChain, l0: i32, n: i32, o: usize) -> Vec<Pos> {
    let a0 = raw.blocks.iter().find(|b| b.l == l0 && b.anchor).unwrap().at;
    raw.kicks.iter().filter(|&&(l, _)| l >= l0 && l < l0 + n).map(|&(_, p)| orient(sub(p, a0), o)).collect()
}

fn fly(sim: &mut Sim, codes: [u8; 2], ps: &[Piece], kicks: &[Pos], until: i32, limit: usize, end: i32, l0: i32) -> (i32, u8, i32) {
    let m = Machine { blocks: ps.iter().map(|c| (c.at, c.block)).collect(), ..Machine::default() };
    if sim.start(&m, limit).is_err() { return (-1, 3, 0); }
    let mut at: HashMap<Pos, usize> = m.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    if at.len() != ps.len() { return (-1, 3, 0); }
    for p in kicks {
        if let Some(&i) = at.get(p) {
            if let Block::Piston { sticky, face, .. } = m.blocks[i].1 {
                let _ = sim.push_event(Event { at: *p, block: codes[sticky as usize], data: [0, face] });
            }
        }
    }
    // Also add front-stall guard: self-check only checks interior l >= l0 && t < 3*(l - l0) - 3
    let check_front = env("CHECK_FRONT", 1) == 1;
    let mut moved = vec![false; ps.len()];
    let mut n = 0;
    for t in 0..until {
        if sim.tick().is_err() { return (t, 3, n); }
        moved.iter_mut().for_each(|x| *x = false);
        let mut open = vec![];
        for s in sim.strokes() {
            if let Some(&i) = at.get(&s.piston) {
                if s.extends { open.push(i); } else { open.retain(|&j| j != i); }
            }
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let ids: Vec<(Pos, usize)> = s.blocks.iter().filter_map(|p| at.remove(p).map(|i| (jsim::step(*p, way), i))).collect();
            for (p, i) in ids {
                at.insert(p, i);
                if ps[i].mv.is_some() || (ps[i].l >= l0 && (check_front || t < 3 * (ps[i].l - l0))) {
                    if way != 3 || moved[i] { return (t, if ps[i].mv.is_some() { 1 } else { 2 }, n); }
                }
                moved[i] = true;
            }
        }
        for &i in &open {
            if ps[i].l < 0 || (ps[i].l >= l0 && t < 12 * (end - ps[i].l) - 20 && (check_front || t < 3 * (ps[i].l - l0))) {
                return (t, if ps[i].l < 0 { 1 } else { 2 }, n);
            }
        }
        let q = t.div_euclid(3).rem_euclid(5) as usize;
        for (i, p) in ps.iter().enumerate() {
            if let Some(mv) = &p.mv {
                if moved[i] != (t % 3 == 0 && mv[q]) { return (t, 1, n); }
            } else if p.anchor && p.l >= l0 && t < 12 * (end - p.l) - 20 && (check_front || t < 3 * (p.l - l0)) {
                // layer l rests at q == (l % 5)
                let want = t % 3 == 0 && q != (p.l.rem_euclid(5) as usize);
                if moved[i] != want { return (t, 2, n); }
                n += want as i32;
            }
        }
    }
    (until, 0, n)
}

#[derive(Clone)]
struct Hit {
    score: i32, who: u8, n: i32, e: usize, r: usize, o: usize, l0: i32,
    off: Pos, add: Vec<(Pos, Block)>, add1: Vec<(Pos, Block)>, par: bool, first: bool, drop_mask: u8,
}

fn assemble(raw: &RawChain, eng: &[Eb], h: &Hit, nlayers: i32) -> (Vec<Piece>, Vec<Pos>, i32) {
    let fm: [bool; 5] = [0, 1, 2, 3, 4].map(|q| q != h.r);
    let mut ps: Vec<Piece> = eng.iter().map(|e| Piece { at: e.at, block: e.block, l: -1, item: 0, anchor: false, mv: Some(e.mv) }).collect();
    for a in &h.add {
        ps.push(Piece { at: a.0, block: a.1, l: -1, item: 1, anchor: false, mv: Some(fm) });
    }
    let ch = slice_chain(raw, h.l0, nlayers, h.o, h.par, h.drop_mask);
    for a in &h.add1 {
        ps.push(Piece { at: a.0, block: a.1, l: h.l0, item: 250, anchor: true, mv: None });
    }
    for c in &ch {
        ps.push(Piece { at: jp(c.at, h.off), block: c.block, l: c.l, item: c.item, anchor: c.anchor, mv: None });
    }
    let mut ek: Vec<(usize, Pos)> = eng.iter().filter(|e| e.kick > 0).map(|e| (e.kick, e.at)).collect();
    ek.sort();
    let k1: Vec<Pos> = ek.into_iter().map(|x| x.1).collect();
    let k2: Vec<Pos> = chain_kicks(raw, h.l0, nlayers, h.o).into_iter().map(|p| jp(p, h.off)).collect();
    let ks = if h.first { k2.into_iter().chain(k1).collect() } else { k1.into_iter().chain(k2).collect() };
    (ps, ks, h.l0 + nlayers)
}

fn main() {
    let limit = env("LIMIT", 16);
    let cap = env("ADD", 4);
    let evo_s = env("EVO", 90) as u64;
    let a: Vec<String> = std::env::args().skip(1).collect();
    let secs: u64 = a[0].parse().unwrap();
    let threads: usize = a[1].parse().unwrap();
    let codes = codes();
    let raw = load_c4w1();
    // Self-check chain alone at limit 16
    {
        let ch = slice_chain(&raw, 0, 25, 0, true, 0);
        let ps: Vec<Piece> = ch.iter().map(|c| Piece { at: c.at, block: c.block, l: c.l, item: c.item, anchor: c.anchor, mv: None }).collect();
        let ks = chain_kicks(&raw, 0, 25, 0);
        let res = fly(&mut Sim::new(), codes, &ps, &ks, 60, 16, 25, 5);
        println!("c4w1 self-check PL16 (60gt, 25L, l>=5): {:?} (blocks={} kicks={})", res, ps.len(), ks.len());
    }
    let engs: Vec<(String, Vec<Eb>)> = a[2].split(',').map(|n| (n.to_string(), load_engine(&format!("hook/eng_{n}.txt")))).collect();
    let mut jobs = vec![];
    for e in 0..engs.len() {
        let mut rs: Vec<usize> = engs[e].1.iter().filter(|x| x.tag.starts_with('c')).map(|x| x.mv.iter().position(|m| !m).unwrap()).collect();
        rs.sort();
        rs.dedup();
        for r in rs {
            // Try ALL 2 key alignments:
            //  - l0 = (r + 4) % 5  => Q2 of l0 has rest == r (EXACT match with fm!)
            //  - l0 = (r + 1) % 5  => fm plays role of l0-1 (pulls Q2 at q=l0%5)
            //  - l0 = r            => fm shares l0's rest
            for d in [4i32, 1, 0] {
                let l0 = (r as i32 + d).rem_euclid(5);
                for o in 0..8usize {
                    jobs.push((e, r, o, l0));
                }
            }
        }
    }
    let mut r0 = Rng(13371337);
    for i in (1..jobs.len()).rev() { jobs.swap(i, r0.n(i + 1)); }
    println!("LIMIT={limit} ADD={cap} jobs={}", jobs.len());
    let (raw, engs, jobs) = (&raw, &engs, &jobs);
    let (nx, tn, rn) = (&AtomicUsize::new(0), &AtomicUsize::new(0), &AtomicUsize::new(0));
    let t1 = std::time::Instant::now();
    let mut hits: Vec<Hit> = std::thread::scope(|s| {
        let v: Vec<_> = (0..threads).map(|th| s.spawn(move || {
            let mut rng = Rng(777 + 100003 * (th as u64 + 1));
            let mut sim = Sim::new();
            let mut out = vec![];
            loop {
                let i = nx.fetch_add(1, Relaxed);
                if i >= jobs.len() || t1.elapsed().as_secs() > secs { break; }
                let (e, r, o, l0) = jobs[i];
                let eng = &engs[e].1;
                let fm: [bool; 5] = [0, 1, 2, 3, 4].map(|q| q != r);
                let inf = |j: usize| eng[j].tag.starts_with('c') && eng[j].mv == fm;
                let fkind = eng.iter().enumerate().find(|(j, x)| inf(*j) && isglue(&x.block)).map(|x| x.1.block).unwrap();
                let ep: Vec<HashMap<Pos, usize>> = (0..5).map(|q| {
                    eng.iter().enumerate().map(|(j, x)| ([x.at[0], x.at[1], x.at[2] + made(&x.mv, q) - made(&fm, q)], j)).collect()
                }).collect();
                // Precompute l0's Q2 position at phase 0, plus l0+..l0+5 positions across phases
                let ch0 = slice_chain(raw, l0, 6, o, true, 0);
                let q2_rel = ch0.iter().find(|c| c.l == l0 && c.item == 300).unwrap().at;
                // Wait: in phase q, l0's body rests at q0 = l0 % 5, Q2 rests at q1 = (l0 + 1) % 5.
                // Engine segment fm moves at q != r, while Q2 moves at q != (l0+1)%5!
                // Wait: at q = r (the engine's rest!), Q2 is ALSO moved? No, Q2 moves at q = r (pulled by engine!),
                // rests at q = r+1, wait: Q2 in l0 has rest (l0+1)%5 = (r+2)%5! So let's check both l0 = r+1 and direct glue contact.
                let q2_mv: [bool; 5] = [0, 1, 2, 3, 4].map(|q| q != ((l0 + 1).rem_euclid(5) as usize));
                let l0_mv: [bool; 5] = [0, 1, 2, 3, 4].map(|q| q != (l0.rem_euclid(5) as usize));
                // Check l0 positions shifted relative to fm frame
                let ch_busy: Vec<HashSet<Pos>> = (0..5).map(|q| {
                    ch0.iter().map(|c| {
                        let mv = if c.item == 300 || c.item == 202 { q2_mv } else if c.item == 201 { fm } else { l0_mv };
                        [c.at[0], c.at[1], c.at[2] + made(&mv, q) - made(&fm, q)]
                    }).collect()
                }).collect();
                let lo = [0, 1, 2].map(|k| eng.iter().map(|x| x.at[k]).min().unwrap() - 4);
                let hi = [0, 1, 2].map(|k| eng.iter().map(|x| x.at[k]).max().unwrap() + 5);
                let fglue = |p: Pos| (0..6).any(|d| ep[0].get(&jsim::step(p, d)).is_some_and(|&j| inf(j) && isglue(&eng[j].block)));
                // Also need Q2 powered at q = (l0+1)%5 (facing north = 2)
                for x in lo[0]..hi[0] {
                    for y in lo[1]..hi[1] {
                        for z in lo[2]..hi[2] {
                            let off = [x, y, z];
                            let q2_at = jp(q2_rel, off);
                            // Quick distance filter: Q2 must be within 3 Manhattan of front segment glue
                            let near_fg = eng.iter().enumerate().any(|(j, x)| {
                                inf(j) && isglue(&x.block)
                                    && (x.at[0] - q2_at[0]).abs() + (x.at[1] - q2_at[1]).abs() + (x.at[2] - q2_at[2]).abs() <= 4
                            });
                            if !near_fg { continue; }
                            if !(0..5).all(|q| ch_busy[q].iter().all(|p| !ep[q].contains_key(&jp(*p, off)))) { continue; }
                            let q_pull = (l0.rem_euclid(5)) as usize;
                            let q2_r = [q2_at[0], q2_at[1], q2_at[2] + made(&q2_mv, q_pull) - made(&fm, q_pull)];
                            let mut need: Vec<(usize, Vec<Pos>)> = vec![];
                            if !fglue(q2_r) {
                                need.push((0, (0..6).map(|d| jsim::step(q2_r, d)).collect()));
                            }
                            let qfire = ((l0 + 1).rem_euclid(5)) as usize;
                            let q2_fire = [q2_at[0], q2_at[1], q2_at[2] + made(&q2_mv, qfire) - made(&fm, qfire)];
                            let powered = ep[qfire].iter().any(|(&c, &j)| eng[j].block == Block::Redstone && has(c, q2_fire, 2));
                            if !powered {
                                let mut w = vec![];
                                for dx in -1..2i32 { for dy in -1..3i32 { for dz in -1..2i32 {
                                    let c = jp(q2_fire, [dx, dy, dz]);
                                    if has(c, q2_fire, 2) { w.push(c); }
                                }}}
                                need.push((1, w));
                            }
                            let free = |c: Pos| (0..5).all(|q| !ep[q].contains_key(&c) && !ch_busy[q].contains(&sub(c, off)));
                            let touch = |c: Pos, glue: bool| (0..5).any(|q| (0..6).any(|d| {
                                ep[q].get(&jsim::step(c, d)).is_some_and(|&j| !inf(j) && !matches!(eng[j].block, Block::Piston { .. }) && (glue || isglue(&eng[j].block)))
                            }));
                            let mut sets: Vec<Vec<(Pos, usize)>> = vec![];
                            let mut stack: Vec<Vec<(Pos, usize)>> = vec![vec![]];
                            let mut guard = 0;
                            while let Some(cur) = stack.pop() {
                                guard += 1;
                                if guard > 2000 || sets.len() >= 16 { break; }
                                let g = |p: Pos| cur.iter().any(|c| c.1 == 0 && c.0 == p);
                                let Some(nd) = need.iter().find(|nd| !nd.1.iter().any(|p| cur.iter().any(|c| c.1 == nd.0 && c.0 == *p))) else {
                                    if !sets.contains(&cur) { sets.push(cur); }
                                    continue;
                                };
                                if cur.len() >= cap { continue; }
                                let on = |p: Pos| fglue(p) || (0..6).any(|d| g(jsim::step(p, d)));
                                for &p in &nd.1 {
                                    if !free(p) || cur.iter().any(|c| c.0 == p) || touch(p, nd.0 == 0) { continue; }
                                    if on(p) {
                                        let mut c = cur.clone(); c.push((p, nd.0)); stack.push(c);
                                    } else if cur.len() + 2 <= cap {
                                        for d in 0..6 {
                                            let m = jsim::step(p, d);
                                            if free(m) && on(m) && !touch(m, true) && !cur.iter().any(|c| c.0 == m) {
                                                let mut c = cur.clone(); c.push((m, 0)); c.push((p, nd.0)); stack.push(c);
                                            }
                                        }
                                    }
                                }
                            }
                            for set in sets {
                                tn.fetch_add(1, Relaxed);
                                let mut best: Option<Hit> = None;
                                for k in 0..8usize {
                                    let add: Vec<(Pos, Block)> = set.iter().map(|c| (c.0, if c.1 == 0 { fkind } else { Block::Redstone })).collect();
                                    let h = Hit { score: -1, who: 0, n: 0, e, r, o, l0, off, add, add1: vec![], par: k & 1 == 0, first: k & 2 == 0, drop_mask: ((k >> 2) & 1) as u8 };
                                    let (ps, ks, end) = assemble(raw, eng, &h, 9);
                                    let q = fly(&mut sim, codes, &ps, &ks, 60, limit, end, h.l0 + 1);
                                    rn.fetch_add(1, Relaxed);
                                    if best.as_ref().is_none_or(|b| (q.0, q.2) > (b.score, b.n)) {
                                        let mut hh = h; (hh.score, hh.who, hh.n) = q; best = Some(hh);
                                    }
                                }
                                if let Some(b) = best { if b.score >= 3 { out.push(b); } }
                            }
                        }
                    }
                }
                if out.len() > 4000 {
                    out.sort_by_key(|h| std::cmp::Reverse((h.score, h.n)));
                    out.truncate(1500);
                }
            }
            out
        })).collect();
        v.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    hits.sort_by_key(|h| std::cmp::Reverse((h.score, h.n)));
    let show = |v: &[Hit]| {
        let mut hist: BTreeMap<(i32, u8), usize> = BTreeMap::new();
        for h in v { *hist.entry((h.score, h.who)).or_insert(0) += 1; }
        format!("{hist:?}")
    };
    println!("jobs done {}, sets {}, runs {}, {:?}\nfirst wrong: {}", nx.load(Relaxed).min(jobs.len()), tn.load(Relaxed), rn.load(Relaxed), t1.elapsed(), show(&hits));
    // Repair
    let mut seeds = vec![];
    let mut cnt: HashMap<(usize, usize, usize, i32), usize> = HashMap::new();
    for h in &hits {
        let c = cnt.entry((h.e, h.r, h.o, h.score)).or_insert(0);
        *c += 1;
        if *c <= env("SAME", 8) && seeds.len() < 400 { seeds.push(h.clone()); }
    }
    println!("seeds {}", seeds.len());
    let t2 = std::time::Instant::now();
    let (seeds, sx) = (&seeds, &AtomicUsize::new(0));
    let mut won: Vec<Hit> = std::thread::scope(|s| {
        let v: Vec<_> = (0..threads).map(|th| s.spawn(move || {
            let mut rng = Rng(99991 * (th as u64 + 5));
            let mut sim = Sim::new();
            let mut out = vec![];
            let until = 120;
            loop {
                if t2.elapsed().as_secs() > evo_s || seeds.is_empty() { break; }
                let mut cur = seeds[sx.fetch_add(1, Relaxed) % seeds.len()].clone();
                let eng = &engs[cur.e].1;
                let fm: [bool; 5] = [0, 1, 2, 3, 4].map(|q| q != cur.r);
                let mut top = cur.clone();
                let mut calm = 0;
                for k in 0..1500 {
                    if k % 64 == 0 && t2.elapsed().as_secs() > evo_s { break; }
                    let mut h = cur.clone();
                    for _ in 0..1 + rng.n(3) {
                        let on1 = rng.n(2) == 0;
                        match rng.n(10) {
                            0..=4 => {
                                let glue: Vec<(Pos, Block)> = if on1 {
                                    slice_chain(raw, h.l0, 1, h.o, h.par, h.drop_mask).iter()
                                        .filter(|c| isglue(&c.block))
                                        .map(|c| (jp(c.at, h.off), c.block))
                                        .chain(h.add1.iter().filter(|a| isglue(&a.1)).copied())
                                        .collect()
                                } else {
                                    eng.iter().filter(|x| x.tag.starts_with('c') && x.mv == fm && isglue(&x.block))
                                        .map(|x| (x.at, x.block))
                                        .chain(h.add.iter().filter(|a| isglue(&a.1)).copied())
                                        .collect()
                                };
                                if glue.is_empty() { continue; }
                                let g = glue[rng.n(glue.len())];
                                let p = jsim::step(g.0, rng.n(6) as u8);
                                let b = match rng.n(12) {
                                    0..=3 => Block::Glass,
                                    4..=6 => g.1,
                                    7..=8 => Block::Redstone,
                                    9 => Block::Terracotta(2),
                                    _ => Block::Piston { sticky: rng.n(2) == 0, face: rng.n(6) as u8, extended: false },
                                };
                                let v = if on1 { &mut h.add1 } else { &mut h.add };
                                if v.len() < 6 && !v.iter().any(|a| a.0 == p) { v.push((p, b)); }
                            }
                            5..=6 => {
                                let v = if on1 { &mut h.add1 } else { &mut h.add };
                                if !v.is_empty() { let i = rng.n(v.len()); v.swap_remove(i); }
                            }
                            7 => {
                                let v = if on1 { &mut h.add1 } else { &mut h.add };
                                if !v.is_empty() { let i = rng.n(v.len()); v[i].1 = [Block::Glass, Block::Slime, Block::Honey, Block::Redstone][rng.n(4)]; }
                            }
                            8 => match rng.n(4) {
                                0 => h.par = !h.par,
                                1 => h.first = !h.first,
                                2 => h.drop_mask ^= 1 << rng.n(2),
                                _ => {
                                    let ax = rng.n(3); let d = if rng.n(2) == 0 { 1 } else { -1 };
                                    h.off[ax] += d; for a in h.add1.iter_mut() { a.0[ax] += d; }
                                }
                            },
                            _ => {}
                        }
                    }
                    let (ps, ks, end) = assemble(raw, eng, &h, 14);
                    let q = fly(&mut sim, codes, &ps, &ks, until, limit, end, h.l0 + 1);
                    h.score = q.0; h.who = q.1; h.n = q.2;
                    calm += 1;
                    let sz = (h.add.len() + h.add1.len()) as i32;
                    let key = (h.score, h.n, -sz);
                    let ckey = (cur.score, cur.n, -((cur.add.len() + cur.add1.len()) as i32));
                    let tkey = (top.score, top.n, -((top.add.len() + top.add1.len()) as i32));
                    if key >= ckey || (h.score == cur.score && rng.n(6) == 0) || (h.score + 3 >= cur.score && rng.n(60) == 0) { cur = h.clone(); }
                    if key > tkey { if h.score > top.score { calm = 0; } top = h; }
                    if calm > 700 && top.score < until { break; }
                }
                out.push(top);
            }
            out
        })).collect();
        v.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    won.sort_by_key(|h| (std::cmp::Reverse((h.score, h.n)), h.add.len() + h.add1.len()));
    println!("after repair ({} seeds): {}", won.len(), show(&won));
    let out = std::env::var("OUT").unwrap_or("hook/c4w1".into());
    std::fs::create_dir_all(&out).unwrap();
    let mut seen = HashMap::new();
    won.retain(|h| { let c = seen.entry((h.e, h.r, h.o)).or_insert(0); *c += 1; *c <= 2 });
    for (i, h) in won.iter().take(env("KEEP", 16)).enumerate() {
        println!("HOOK {i} t {} who {} n {} eng {} r {} o {} l0 {} off {:?} add {:?} add1 {:?} par {} first {} drop {}",
            h.score, h.who, h.n, engs[h.e].0, h.r, h.o, h.l0, h.off, h.add, h.add1, h.par, h.first, h.drop_mask);
        let (ps, ks, _) = assemble(raw, &engs[h.e].1, h, 25);
        std::fs::write(format!("{out}/w{i}.txt"), ps.iter().map(|p| format!("{} {} {} {}\n", p.at[0], p.at[1], p.at[2], name(&p.block))).collect::<String>()).unwrap();
        std::fs::write(format!("{out}/w{i}.layers"), ps.iter().map(|p| format!("{} {} {} {} {} {}\n", p.at[0], p.at[1], p.at[2], if p.mv.is_some() { if p.item == 1 { "added" } else { "engine" } } else { "chain" }, p.l, p.item)).collect::<String>()).unwrap();
        std::fs::write(format!("{out}/w{i}.kicks"), ks.iter().map(|p| format!("{},{},{}\n", p[0], p[1], p[2])).collect::<String>()).unwrap();
    }
}
