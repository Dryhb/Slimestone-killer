#![allow(warnings)]
// Targeted PL17/PL16 simulated-annealing repair for near-miss closed machines.
// Allows unrestricted edits on rear-added blocks AND last-layer blocks (unlike rear.rs which locks `fixed`),
// plus shifting rear offset, mutating block types (including pistons/terracotta/redstone/glass/slime/honey),
// and toggling kick ordering.
// Usage: LIMIT=17 UNTIL=120 OUT=hook/rep17 repair17 SECS THREADS FILE1,FILE2,...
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
    fn f(&mut self) -> f64 {
        (self.n(1_000_000) as f64) / 1_000_000.0
    }
}
fn env(n: &str, d: usize) -> usize {
    std::env::var(n).ok().map_or(d, |x| x.parse().unwrap())
}
fn isglue(b: &Block) -> bool { matches!(b, Block::Slime | Block::Honey) }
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
fn parse(k: &str) -> Block {
    if k.starts_with("slime") { Block::Slime }
    else if k.starts_with("honey") { Block::Honey }
    else if k.starts_with("redstone") { Block::Redstone }
    else if k.starts_with("cyan") { Block::Terracotta(2) }
    else if k.starts_with("glass") { Block::Glass }
    else {
        Block::Piston {
            sticky: k.contains("sticky=1"),
            face: ["down", "up", "north", "south", "west", "east"].iter().position(|f| k.contains(&format!("facing={f}"))).unwrap() as u8,
            extended: false,
        }
    }
}

#[derive(Clone)]
struct Blk {
    at: Pos,
    block: Block,
    tag: String, // "engine", "added", "rear", "chain"
    l: i32,
    item: i32,
    mv: [bool; 5],
    mutable: bool, // true if rear added or last-layer added (or rear non-piston when ALLREAR=1)
    anchor: bool,
}

#[derive(Clone)]
struct State {
    bs: Vec<Blk>,
    ks: Vec<Pos>,
    score: i32,
    moves: i32,
    big: usize,
    who: u8,
    rear_glue: Vec<(Pos, Block, [bool; 5])>,
    last_glue: Vec<(Pos, Block, [bool; 5])>,
}

fn load_state(f: &str, codes: [u8; 2], learn_limit: usize) -> State {
    let tx = std::fs::read_to_string(format!("{f}.txt")).unwrap();
    let ly = std::fs::read_to_string(format!("{f}.layers")).unwrap();
    let mut bs = vec![];
    let mut lmax = -100i32;
    let mut lmin = 1000i32;
    for (a, b) in tx.lines().zip(ly.lines()) {
        let w: Vec<&str> = a.splitn(4, ' ').collect();
        let y: Vec<&str> = b.split(' ').collect();
        let n = |i: usize| w[i].parse::<i32>().unwrap();
        let tag = y[3].to_string();
        let l = y[4].parse::<i32>().unwrap();
        let item = y[5].parse::<i32>().unwrap();
        if tag == "chain" && l > lmax { lmax = l; }
        if tag == "chain" && l < lmin { lmin = l; }
        let block = parse(w[3]);
        bs.push(Blk {
            at: [n(0), n(1), n(2)],
            block,
            tag,
            l,
            item,
            mv: [false; 5],
            mutable: false,
            anchor: false,
        });
    }
    let all_rear = env("ALLREAR", 0) == 1;
    let front_mode = env("FRONT", 0) == 1;
    let ks: Vec<Pos> = std::fs::read_to_string(format!("{f}.kicks")).unwrap()
        .lines().filter(|l| !l.trim().is_empty())
        .map(|l| { let v: Vec<i32> = l.split(',').map(|x| x.parse().unwrap()).collect(); [v[0], v[1], v[2]] })
        .collect();
    // Learn steady-state mv at learn_limit for 30 gt (wait: use t in 0..15 for initial phase)
    let mut sim = Sim::new();
    let m = Machine { blocks: bs.iter().map(|b| (b.at, b.block)).collect(), ..Machine::default() };
    sim.start(&m, learn_limit).unwrap();
    let mut at: HashMap<Pos, usize> = m.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    for p in &ks {
        if let Some(&i) = at.get(p) {
            if let Block::Piston { sticky, face, .. } = m.blocks[i].1 {
                let _ = sim.push_event(Event { at: *p, block: codes[sticky as usize], data: [0, face] });
            }
        }
    }
    for t in 0..15 {
        sim.tick().unwrap();
        for s in sim.strokes() {
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let ids: Vec<(Pos, usize)> = s.blocks.iter().filter_map(|p| at.remove(p).map(|i| (jsim::step(*p, way), i))).collect();
            for (p, i) in ids {
                at.insert(p, i);
                if t % 3 == 0 { bs[i].mv[(t / 3) as usize] = true; }
            }
        }
    }
    // Deduce expected mv for chain/rear blocks that got stuck in tick 0..15:
    // For engine: already exact. For chain layer l: rests at mode rest of glue in layer l.
    let mut rear_glue = vec![];
    let mut last_glue = vec![];
    let target_l = if front_mode { lmin } else { lmax };
    let target_tag = if front_mode { "engine" } else { "rear" };
    for b in &mut bs {
        if b.tag == "chain" && b.l == target_l && (b.item == 250 || b.item == 200 || b.item == 201 || b.item == 202) {
            b.mutable = true;
        }
        if !front_mode && b.tag == "rear" && (b.item == 1 || (all_rear && !matches!(b.block, Block::Piston { .. }))) {
            b.mutable = true;
        }
        if front_mode && (b.tag == "added" || (all_rear && b.tag == "engine" && !matches!(b.block, Block::Piston { .. }))) {
            b.mutable = true;
        }
        if b.tag == "chain" && b.item < 200 && isglue(&b.block) {
            b.anchor = true;
        }
    }
    // Fix mv of target layer glue from mode
    let last_mv = bs.iter().find(|b| b.tag == "chain" && b.l == target_l && b.item == 0).map(|b| b.mv).unwrap_or([true; 5]);
    let rear_mv = bs.iter().find(|b| (b.tag == target_tag && b.item == 1) || (front_mode && b.tag == "added")).map(|b| b.mv).unwrap_or([true, true, true, true, false]);
    for b in &mut bs {
        if b.tag == "chain" && b.l == target_l && b.item == 250 { b.mv = last_mv; }
        if b.tag == target_tag && b.item == 1 { b.mv = rear_mv; }
        if b.tag == target_tag && b.item == 0 && isglue(&b.block) && (front_mode || b.mv == rear_mv) {
            rear_glue.push((b.at, b.block, b.mv));
        }
        if b.tag == "chain" && b.l == target_l && b.item < 200 && isglue(&b.block) {
            last_glue.push((b.at, b.block, last_mv));
        }
    }
    // In front_mode, ignore chain blocks past lmin+16 (open tail stalls) and don't enforce exact mv on broken tail
    if front_mode {
        for b in &mut bs {
            if b.tag == "chain" && b.l > lmin + 6 {
                b.mv = [false; 5];
            }
        }
    }
    // Also mark rear_mv for chain layer lmax's 3 P3 pistons? Keep their learned mv!
    for b in &mut bs {
        if b.tag == "chain" && b.l == lmax && b.item >= 300 && b.mv.iter().filter(|x| **x).count() != 4 {
            // Infer from 3-way missing move: leave mv unchecked for mutated blocks
            b.mv = [false; 5];
        }
    }
    // If closed machine (all 4-in-5), use exact mv; else check all blocks with 4 trues
    State { bs, ks, score: 0, moves: 0, big: 0, who: 0, rear_glue, last_glue }
}

fn eval(sim: &mut Sim, codes: [u8; 2], st: &State, limit: usize, until: i32) -> (i32, i32, usize, u8) {
    let m = Machine { blocks: st.bs.iter().map(|b| (b.at, b.block)).collect(), ..Machine::default() };
    if sim.start(&m, limit).is_err() { return (-1, 0, 99, 3); }
    let mut at: HashMap<Pos, usize> = m.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    if at.len() != st.bs.len() { return (-1, 0, 99, 3); }
    for p in &st.ks {
        if let Some(&i) = at.get(p) {
            if let Block::Piston { sticky, face, .. } = m.blocks[i].1 {
                let _ = sim.push_event(Event { at: *p, block: codes[sticky as usize], data: [0, face] });
            }
        }
    }
    let mut moved = vec![false; st.bs.len()];
    let mut moves = 0i32;
    let mut big = 0usize;
    for t in 0..until {
        if sim.tick().is_err() { return (t, moves, big, 3); }
        moved.iter_mut().for_each(|x| *x = false);
        for s in sim.strokes() {
            if !s.blocks.is_empty() { big = big.max(s.blocks.len()); }
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let ids: Vec<(Pos, usize)> = s.blocks.iter().filter_map(|p| at.remove(p).map(|i| (jsim::step(*p, way), i))).collect();
            for (p, i) in ids {
                at.insert(p, i);
                let way_chk = if env("FRONT", 0) == 1 { st.bs[i].mv.iter().any(|x| *x) } else { true };
                if way_chk && (way != 3 || moved[i]) {
                    return (t, moves, big, if st.bs[i].tag == "chain" { 2 } else { 1 });
                }
                moved[i] = true;
            }
        }
        let q = (t / 3 % 5) as usize;
        for (i, b) in st.bs.iter().enumerate() {
            let cnt = b.mv.iter().filter(|x| **x).count();
            if cnt == 4 {
                let want = t % 3 == 0 && b.mv[q];
                if moved[i] != want {
                    return (t, moves, big, if b.tag == "chain" { 2 } else { 1 });
                }
                if want { moves += 1; }
            }
        }
    }
    (until, moves, big, 0)
}

fn main() {
    let limit = env("LIMIT", 17);
    let until = env("UNTIL", 120) as i32;
    let learn_lim = env("LEARN", 18);
    let out_dir = std::env::var("OUT").unwrap_or("hook/rep17".into());
    let a: Vec<String> = std::env::args().skip(1).collect();
    let secs: u64 = a[0].parse().unwrap();
    let threads: usize = a[1].parse().unwrap();
    let files: Vec<String> = a[2].split(',').map(|s| s.to_string()).collect();
    let codes = codes();
    let mut seeds = vec![];
    for f in &files {
        let mut st = load_state(f, codes, learn_lim);
        let (sc, mv, bg, wh) = eval(&mut Sim::new(), codes, &st, limit, until);
        st.score = sc; st.moves = mv; st.big = bg; st.who = wh;
        let nmut = st.bs.iter().filter(|b| b.mutable).count();
        println!("load {f}: @PL{limit} t={sc} who={wh} moves={mv} big={bg} blocks={} mut={nmut}", st.bs.len());
        seeds.push((f.clone(), st));
    }
    let t0 = std::time::Instant::now();
    let seeds = &seeds;
    let runs = &AtomicUsize::new(0);
    let res: Vec<(String, State)> = std::thread::scope(|s| {
        let v: Vec<_> = (0..threads).map(|th| s.spawn(move || {
            let mut rng = Rng(0xA5A5_1234_5678_9ABCu64 ^ (th as u64 + 1).wrapping_mul(0x9E37_79B9));
            let mut sim = Sim::new();
            let (nm, init) = &seeds[th % seeds.len()];
            let mut cur = init.clone();
            let mut top = init.clone();
            let total = secs as f64;
            loop {
                let now = t0.elapsed().as_secs_f64();
                if now > total { break; }
                let temp = 4.0 * (1.0 - now / total).powi(2) + 0.05;
                let mut h = cur.clone();
                let steps = 1 + rng.n(3);
                for _ in 0..steps {
                    let on_rear = rng.n(2) == 0;
                    match rng.n(12) {
                        0..=3 => { // add block on rear or last layer
                            let pool: Vec<(Pos, Block, [bool; 5])> = if on_rear {
                                h.rear_glue.iter().copied().chain(h.bs.iter().filter(|b| b.mutable && b.tag == "rear" && isglue(&b.block)).map(|b| (b.at, b.block, b.mv))).collect()
                            } else {
                                h.last_glue.iter().copied().chain(h.bs.iter().filter(|b| b.mutable && b.tag == "chain" && isglue(&b.block)).map(|b| (b.at, b.block, b.mv))).collect()
                            };
                            if pool.is_empty() { continue; }
                            let g = pool[rng.n(pool.len())];
                            let p = jsim::step(g.0, rng.n(6) as u8);
                            if h.bs.iter().any(|b| b.at == p) { continue; }
                            let bl = match rng.n(12) {
                                0..=3 => Block::Glass,
                                4..=6 => g.1,
                                7..=8 => Block::Redstone,
                                9 => Block::Terracotta(2),
                                _ => Block::Piston { sticky: rng.n(2) == 0, face: rng.n(6) as u8, extended: false },
                            };
                            let lmax = if env("FRONT", 0) == 1 {
                                h.bs.iter().filter(|b| b.tag == "chain").map(|b| b.l).min().unwrap_or(0)
                            } else {
                                h.bs.iter().filter(|b| b.tag == "chain").map(|b| b.l).max().unwrap_or(0)
                            };
                            let tg_add = if on_rear { if env("FRONT", 0) == 1 { "added" } else { "rear" } } else { "chain" };
                            if h.bs.iter().filter(|b| b.mutable && b.tag == tg_add).count() < 10 {
                                h.bs.push(Blk { at: p, block: bl, tag: tg_add.into(), l: if on_rear { -2 } else { lmax }, item: if on_rear { 1 } else { 250 }, mv: g.2, mutable: true, anchor: false });
                            }
                        }
                        4..=6 => { // remove mutable block
                            let muts: Vec<usize> = (0..h.bs.len()).filter(|&i| h.bs[i].mutable).collect();
                            if !muts.is_empty() {
                                let i = muts[rng.n(muts.len())];
                                let p = h.bs[i].at;
                                h.bs.swap_remove(i);
                                h.ks.retain(|k| *k != p);
                            }
                        }
                        7..=8 => { // change mutable block type
                            let muts: Vec<usize> = (0..h.bs.len()).filter(|&i| h.bs[i].mutable).collect();
                            if !muts.is_empty() {
                                let i = muts[rng.n(muts.len())];
                                h.bs[i].block = match rng.n(10) {
                                    0..=2 => Block::Glass,
                                    3..=4 => Block::Slime,
                                    5..=6 => Block::Honey,
                                    7 => Block::Redstone,
                                    8 => Block::Terracotta(2),
                                    _ => Block::Piston { sticky: rng.n(2) == 0, face: rng.n(6) as u8, extended: false },
                                };
                            }
                        }
                        9 => { // move mutable block
                            let muts: Vec<usize> = (0..h.bs.len()).filter(|&i| h.bs[i].mutable).collect();
                            if !muts.is_empty() {
                                let i = muts[rng.n(muts.len())];
                                let d = rng.n(6) as u8;
                                let p = jsim::step(h.bs[i].at, d);
                                if !h.bs.iter().any(|b| b.at == p) {
                                    h.bs[i].at = p;
                                }
                            }
                        }
                        10 => { // swap two kicks
                            if h.ks.len() > 1 {
                                let (x, y) = (rng.n(h.ks.len()), rng.n(h.ks.len()));
                                h.ks.swap(x, y);
                            }
                        }
                        _ => {}
                    }
                }
                let (sc, mv, bg, wh) = eval(&mut sim, codes, &h, limit, until);
                runs.fetch_add(1, Relaxed);
                let sz = h.bs.len() as i32;
                let e_h = (sc as f64) * 100.0 + (mv as f64) * 0.05 - (sz as f64) * 0.2;
                let e_c = (cur.score as f64) * 100.0 + (cur.moves as f64) * 0.05 - (cur.bs.len() as f64) * 0.2;
                if e_h >= e_c || rng.f() < ((e_h - e_c) / temp).exp() {
                    h.score = sc; h.moves = mv; h.big = bg; h.who = wh;
                    cur = h.clone();
                    if (cur.score, cur.moves, -(cur.bs.len() as i32)) > (top.score, top.moves, -(top.bs.len() as i32)) {
                        top = cur.clone();
                        if top.score == until {
                            println!("  [th={th}] HIT {until}gt @PL{limit} from {nm}: big={bg} blocks={sz} t={:.1}s", now);
                        }
                    }
                }
            }
            (nm.clone(), top)
        })).collect();
        v.into_iter().map(|h| h.join().unwrap()).collect()
    });
    println!("runs {}", runs.load(Relaxed));
    std::fs::create_dir_all(&out_dir).unwrap();
    for (i, (nm, s)) in res.iter().enumerate() {
        println!("REP {i} from {nm}: t={} who={} moves={} big={} blocks={}", s.score, s.who, s.moves, s.big, s.bs.len());
        let o = format!("{out_dir}/p{i}");
        std::fs::write(format!("{o}.txt"), s.bs.iter().map(|b| format!("{} {} {} {}\n", b.at[0], b.at[1], b.at[2], name(&b.block))).collect::<String>()).unwrap();
        std::fs::write(format!("{o}.layers"), s.bs.iter().map(|b| format!("{} {} {} {} {} {}\n", b.at[0], b.at[1], b.at[2], b.tag, b.l, b.item)).collect::<String>()).unwrap();
        std::fs::write(format!("{o}.kicks"), s.ks.iter().map(|p| format!("{},{},{}\n", p[0], p[1], p[2])).collect::<String>()).unwrap();
    }
}
