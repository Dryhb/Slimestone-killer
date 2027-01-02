//! near BASE.. [--limit 12] [--threads 10] [--turns N] [--out DIR] : every engine that differs from BASE by one or two edits
//! (a block taken away, put somewhere else, added or changed), tried for flying both ways. Honey counts as slime.
//! --turns N: in the N of the 48 orientations of BASE in which BASE itself gets furthest.
use diagonal::*;
use jsim::{fate, Block, Fate, Machine, Pos, Sim, Trigger};
use std::collections::{BTreeSet, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// How far an update to this observer gets: strokes in a row (up to 13) that go one way on each axis, and that way.
/// From the second period on a stroke has to move the same shape as six strokes before.
fn flight(sim: &mut Sim, m: &Machine, observer: Pos, limit: usize) -> (u32, [i32; 3]) {
    let (mut n, mut way, mut idle, mut shapes) = (0, [0i32; 3], 0, Vec::<Vec<Pos>>::new());
    if sim.start(&with(m, &[(0, Trigger::Update(observer))]), limit).is_err() { return (0, way); }
    for _ in 0..80 {
        if sim.tick().is_err() { break; }
        idle += 1;
        for s in sim.strokes() {
            if s.blocks.len() < 8 { continue; }
            let step = jsim::STEP[s.face as usize].map(|v| if s.extends { v } else { -v });
            if (0..3).any(|a| step[a] * way[a] < 0) { return (n, way); }
            for a in 0..3 { if step[a] != 0 { way[a] = step[a]; } }
            let mut shape = s.blocks;
            shape.sort_unstable();
            if shapes.len() >= 6 {
                let before = &shapes[shapes.len() - 6];
                if before.len() != shape.len() || before.iter().zip(&shape).any(|(a, b)| (0..3).any(|k| b[k] - a[k] != way[k])) { return (n, way); }
            }
            shapes.push(shape);
            n += 1;
            idle = 0;
        }
        if n >= 13 || idle > 14 || sim.quiet() { break; }
    }
    (n, way)
}

fn flights(sim: &mut Sim, m: &Machine, limit: usize) -> Vec<(u32, [i32; 3], Pos)> {
    m.blocks.iter().filter(|b| matches!(b.1, Block::Observer { .. })).map(|b| { let (n, w) = flight(sim, m, b.0, limit); (n, w, b.0) }).collect()
}

/// One change of one thing: what the cells then hold.
#[derive(Clone, Copy)]
enum Edit { Set(Pos, Option<Block>), Move(Pos, Pos) }

fn apply(m: &mut Machine, e: Edit) -> bool {
    let at = |m: &Machine, p: Pos| m.blocks.iter().position(|b| b.0 == p);
    match e {
        Edit::Set(p, b) => match (at(m, p), b) {
            (Some(i), Some(b)) => m.blocks[i].1 = b,
            (Some(i), None) => { m.blocks.remove(i); }
            (None, Some(b)) => m.blocks.push((p, b)),
            (None, None) => return false,
        },
        Edit::Move(from, to) => match (at(m, from), at(m, to)) {
            (Some(i), None) => m.blocks[i].0 = to,
            _ => return false,
        },
    }
    true
}

fn edits(m: &Machine) -> Vec<Edit> {
    let mut kinds = vec![Block::Slime];
    for d in 0..6 { kinds.extend([Block::Observer { looks: d, powered: false }, Block::Piston { sticky: true, face: d, extended: false }, Block::Piston { sticky: false, face: d, extended: false }]); }
    let full: HashSet<Pos> = m.blocks.iter().map(|b| b.0).collect();
    let free: BTreeSet<Pos> = m.blocks.iter().flat_map(|b| (0..6).map(|d| jsim::step(b.0, d))).filter(|p| !full.contains(p)).collect();
    let mut out = vec![];
    for &(p, b) in &m.blocks {
        out.push(Edit::Set(p, None));
        out.extend(kinds.iter().filter(|k| **k != b).map(|k| Edit::Set(p, Some(*k))));
        out.extend(free.iter().map(|&q| Edit::Move(p, q)));
    }
    for &q in &free { out.extend(kinds.iter().map(|k| Edit::Set(q, Some(*k)))); }
    out
}

fn main() {
    let mut upright = false;
    let (mut limit, mut threads, mut turns, mut out, mut files) = (12, 10, 4, String::from("diagonal/found"), vec![]);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut value = || args.next().expect("a value");
        match a.as_str() { "--limit" => limit = value().parse().unwrap(), "--threads" => threads = value().parse().unwrap(), "--turns" => turns = value().parse().unwrap(), "--out" => out = value(), "--upright" => upright = true, _ => files.push(a) }
    }
    std::fs::create_dir_all(&out).unwrap();
    let found = Mutex::new(HashSet::new());
    for file in &files {
        let mut base = Machine::load(file).unwrap();
        for b in &mut base.blocks { if b.1 == Block::Honey { b.1 = Block::Slime; } }
        let mut sim = Sim::new();
        let mut all: Vec<(u32, String, Machine)> = orientations(&base).into_iter().map(|(name, m)| {
            let mut n: Vec<u32> = flights(&mut sim, &m, limit).iter().map(|f| f.0).collect();
            n.sort_unstable_by(|a, b| b.cmp(a));
            (n.iter().take(2).enumerate().map(|(i, v)| v * if i == 0 { 100 } else { 101 }).sum(), name, m)
        }).collect();
        // The file as it is comes first, then the best of the others.
        all.sort_by_key(|a| (a.1 != "+x+y+z", std::cmp::Reverse(a.0)));
        let stem = std::path::Path::new(file).file_stem().unwrap().to_string_lossy().into_owned();
        // --upright: those that only turn around the vertical axis, mirrored or not (the ones in which the seeds fly both ways).
        if upright { all.retain(|a| a.1.as_bytes()[2..4] == *b"+y"); }
        for (value, name, m) in all.into_iter().take(turns) {
            let list = edits(&m);
            println!("{stem} {name} (score {value}): {} edits, {} candidates", list.len(), list.len() * (list.len() + 1) / 2);
            let next = AtomicUsize::new(0);
            let start = std::time::Instant::now();
            std::thread::scope(|scope| {
                for _ in 0..threads {
                    scope.spawn(|| {
                        let mut sim = Sim::new();
                        loop {
                            let i = next.fetch_add(1, Ordering::Relaxed);
                            if i >= list.len() { break; }
                            let mut one = m.clone();
                            if !apply(&mut one, list[i]) { continue; }
                            // j == i: the first edit alone.
                            for j in i..list.len() {
                                let mut two = one.clone();
                                if j > i && !apply(&mut two, list[j]) { continue; }
                                let f = flights(&mut sim, &two, limit);
                                for (a, x) in f.iter().enumerate() {
                                    for y in &f[a + 1..] {
                                        if x.0 < 12 || y.0 < 12 || (0..3).any(|k| x.1[k] * y.1[k] != -1) { continue; }
                                        let mut key: Vec<(Pos, u32)> = two.blocks.iter().map(|b| (b.0, b.1.code())).collect();
                                        key.sort_unstable();
                                        let mut go = |p| match fate(&mut sim, &with(&two, &[(0, Trigger::Update(p))]), limit, 900, 40) { Fate::Flies { by, .. } => Some(by), _ => None };
                                        let (Some(u), Some(v)) = (go(x.2), go(y.2)) else { continue };
                                        if (0..3).any(|k| u[k] != -v[k] || u[k] == 0) { continue; }
                                        let mut found = found.lock().unwrap();
                                        if found.insert(key) && found.len() <= 100 {
                                            let path = format!("{out}/bi_pl{limit}_{}b_{stem}_{}.txt", two.blocks.len(), found.len());
                                            std::fs::write(&path, format!("# flies {u:?} from update {:?}, {v:?} from update {:?}, at push limit {limit}\n{}", x.2, y.2, two.write())).unwrap();
                                            println!("FOUND {path} {u:?} {v:?}");
                                        }
                                    }
                                }
                            }
                        }
                    });
                }
            });
            println!("  done in {:.0} s, found so far: {}", start.elapsed().as_secs_f64(), found.lock().unwrap().len());
        }
    }
}
