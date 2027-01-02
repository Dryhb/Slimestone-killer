//! search --seeds DIR_OR_FILES.. [--limit 12] [--threads 10] [--minutes N] [--out DIR]
//! Local search for an engine that flies both ways from one rest pose, with slime as the only sticky block.
//! A candidate is scored by how many strokes in a row go one way after an update to one observer, and the same the other way
//! after an update to another one. A candidate that gets 12 both ways is flown with `fate` before it counts.
use diagonal::*;
use jsim::{fate, Block, Fate, Machine, Pos, Sim, Trigger};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn below(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
}

/// How far an update to this observer gets: strokes (up to 12) that all go one way on each axis, and that way.
fn flight(sim: &mut Sim, m: &Machine, observer: Pos, limit: usize) -> (u32, [i32; 3]) {
    let (mut n, mut way) = (0, [0i32; 3]);
    if sim.start(&with(m, &[(0, Trigger::Update(observer))]), limit).is_err() { return (0, way); }
    let mut idle = 0;
    let mut shapes: Vec<Vec<Pos>> = vec![];
    for _ in 0..80 {
        if sim.tick().is_err() { break; }
        idle += 1;
        for s in sim.strokes() {
            // A half has many blocks: a stroke of a few is a loose piece.
            if s.blocks.len() < 8 { continue; }
            let step = jsim::STEP[s.face as usize].map(|v| if s.extends { v } else { -v });
            if (0..3).any(|a| step[a] * way[a] < 0) { return (n, way); }
            for a in 0..3 { if step[a] != 0 { way[a] = step[a]; } }
            // From the second period on, a stroke has to move the same shape as six strokes before, one further on each axis.
            let mut shape = s.blocks.clone();
            shape.sort_unstable();
            if shapes.len() >= 6 {
                let before = &shapes[shapes.len() - 6];
                if before.len() != shape.len() || before.iter().zip(&shape).any(|(a, b)| (0..3).any(|k| b[k] - a[k] != way[k])) { return (n, way); }
            }
            shapes.push(shape);
            n += 1;
            idle = 0;
        }
        if n >= 14 || idle > 14 || sim.quiet() { break; }
    }
    (n, way)
}

struct Score {
    value: u32,
    /// Two observers that both got 12, opposite ways.
    both: Option<(Pos, Pos)>,
}

fn score(sim: &mut Sim, m: &Machine, limit: usize) -> Score {
    let all: Vec<(u32, [i32; 3], Pos)> = m.blocks.iter().filter(|b| matches!(b.1, Block::Observer { .. })).map(|b| { let (n, w) = flight(sim, m, b.0, limit); (n, w, b.0) }).collect();
    let (mut pair, mut both, mut first, mut second) = (0, None, 0, 0);
    for (i, a) in all.iter().enumerate() {
        if a.0 > first { second = first; first = a.0 } else if a.0 > second { second = a.0 }
        for b in &all[i + 1..] {
            // Opposite: no axis the same way, at least two axes opposite.
            let opposite = (0..3).filter(|&k| a.1[k] * b.1[k] < 0).count();
            if (0..3).all(|k| a.1[k] * b.1[k] <= 0) && opposite >= 1 && a.0 > 0 && b.0 > 0 {
                let v = a.0.min(b.0) * 8 + a.0.max(b.0) + opposite as u32 * 4;
                if v > pair { pair = v; }
                if a.0 >= 12 && b.0 >= 12 && opposite == 3 { both = Some((a.2, b.2)); }
            }
        }
    }
    Score { value: pair * 100 + first * 10 + second, both }
}

fn random_block(rng: &mut Rng) -> Block {
    let d = rng.below(6) as u8;
    match rng.below(10) {
        0..=3 => Block::Slime,
        4..=5 => Block::Observer { looks: d, powered: false },
        6..=8 => Block::Piston { sticky: true, face: d, extended: false },
        _ => Block::Piston { sticky: false, face: d, extended: false },
    }
}

/// A free cell that touches the machine.
fn free_cell(rng: &mut Rng, m: &Machine) -> Pos {
    loop {
        let p = jsim::step(m.blocks[rng.below(m.blocks.len())].0, rng.below(6) as u8);
        if m.blocks.iter().all(|b| b.0 != p) { return p; }
    }
}

fn change(rng: &mut Rng, m: &mut Machine, most: usize) {
    let n = m.blocks.len();
    let i = rng.below(n);
    match rng.below(12) {
        // Turn a piston or an observer.
        0 | 1 => {
            let d = rng.below(6) as u8;
            match &mut m.blocks[i].1 {
                Block::Piston { face, .. } => *face = d,
                Block::Observer { looks, .. } => *looks = d,
                _ => {}
            }
        }
        2 => if let Block::Piston { sticky, .. } = &mut m.blocks[i].1 { *sticky = !*sticky },
        // Move a block.
        3..=5 => m.blocks[i].0 = free_cell(rng, m),
        6 => { let p = jsim::step(m.blocks[i].0, rng.below(6) as u8); if m.blocks.iter().all(|b| b.0 != p) { m.blocks[i].0 = p; } }
        // Swap what two places hold.
        7 | 8 => { let j = rng.below(n); let (a, b) = (m.blocks[i].1, m.blocks[j].1); m.blocks[i].1 = b; m.blocks[j].1 = a; }
        9 => m.blocks[i].1 = random_block(rng),
        10 => if n > 18 { m.blocks.swap_remove(i); },
        _ => if n < most { let p = free_cell(rng, m); let b = random_block(rng); m.blocks.push((p, b)); },
    }
}

fn key(m: &Machine) -> Vec<(Pos, u32)> {
    let low = [0, 1, 2].map(|a| m.blocks.iter().map(|b| b.0[a]).min().unwrap_or(0));
    let mut k: Vec<_> = m.blocks.iter().map(|&(p, b)| ([p[0] - low[0], p[1] - low[1], p[2] - low[2]], b.code())).collect();
    k.sort_unstable();
    k
}

/// Flown with `fate`: both updates fly, opposite ways.
fn proven(sim: &mut Sim, m: &Machine, limit: usize, a: Pos, b: Pos) -> Option<(Pos, Pos)> {
    let mut go = |p| match fate(sim, &with(m, &[(0, Trigger::Update(p))]), limit, 900, 40) { Fate::Flies { by, .. } => Some(by), _ => None };
    let (u, v) = (go(a)?, go(b)?);
    (u.iter().zip(v).all(|(x, y)| *x == -y) && u.iter().all(|x| *x != 0)).then_some((u, v))
}

fn main() {
    let (mut limit, mut threads, mut minutes, mut out, mut seeds, mut most) = (12, 10, 5u64, String::from("diagonal/found"), vec![], 26);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut value = || args.next().expect("a value");
        match a.as_str() {
            "--limit" => limit = value().parse().unwrap(), "--threads" => threads = value().parse().unwrap(), "--minutes" => minutes = value().parse().unwrap(),
            "--most" => most = value().parse().unwrap(), "--out" => out = value(), _ => seeds.push(a),
        }
    }
    let seeds: Vec<Machine> = seeds.iter().flat_map(|f| {
        let base = Machine::load(f).unwrap();
        // No honey: it becomes slime. All 48 orientations, as the order of updates goes by direction.
        let slimed = Machine { blocks: base.blocks.iter().map(|&(p, b)| (p, if b == Block::Honey { Block::Slime } else { b })).collect(), ..base };
        let sticky = Machine { blocks: slimed.blocks.iter().map(|&(p, b)| (p, if let Block::Piston { face, .. } = b { Block::Piston { sticky: true, face, extended: false } } else { b })).collect(), ..slimed.clone() };
        [slimed, sticky].iter().flat_map(|m| orientations(m).into_iter().map(|o| o.1)).collect::<Vec<_>>()
    }).collect();
    std::fs::create_dir_all(&out).unwrap();
    let (evals, best, found) = (AtomicU64::new(0), Mutex::new((0u32, String::new())), Mutex::new(HashSet::new()));
    let start = std::time::Instant::now();
    let end = std::time::Duration::from_secs(60 * minutes);
    std::thread::scope(|scope| {
        for t in 0..threads {
            let (seeds, evals, best, found, out) = (&seeds, &evals, &best, &found, &out);
            scope.spawn(move || {
                let mut rng = Rng(0x9e37_79b9_7f4a_7c15u64.wrapping_mul(t as u64 + 1) ^ std::process::id() as u64);
                let mut sim = Sim::new();
                // The best states that this thread has met: restarts come from them.
                let mut pool: HashMap<Vec<(Pos, u32)>, (u32, Machine)> = HashMap::new();
                while start.elapsed() < end {
                    let mut now = if pool.len() < 20 || rng.below(3) == 0 { seeds[rng.below(seeds.len())].clone() } else {
                        let mut all: Vec<_> = pool.values().collect();
                        all.sort_by_key(|x| std::cmp::Reverse(x.0));
                        all[rng.below(20)].1.clone()
                    };
                    let mut value = score(&mut sim, &now, limit).value;
                    let mut stale = 0;
                    while stale < 4000 && start.elapsed() < end {
                        let mut next = now.clone();
                        for _ in 0..=[0, 0, 0, 1, 1, 2, 3, 5][rng.below(8)] { change(&mut rng, &mut next, most); }
                        let s = score(&mut sim, &next, limit);
                        evals.fetch_add(1, Ordering::Relaxed);
                        stale += 1;
                        if let Some((a, b)) = s.both {
                            if let Some((u, v)) = proven(&mut sim, &next, limit, a, b) {
                                let mut found = found.lock().unwrap();
                                if found.insert(key(&next)) && found.len() <= 200 {
                                    let file = format!("{out}/bi_pl{limit}_{}b_{t}_{}.txt", next.blocks.len(), found.len());
                                    std::fs::write(&file, format!("# flies {u:?} from update {a:?}, {v:?} from update {b:?}, at push limit {limit}\n{}", next.write())).unwrap();
                                    println!("FOUND {file} {u:?} {v:?}");
                                }
                                stale = 4000;
                            }
                        }
                        if s.value >= value {
                            if s.value > value { stale = 0; }
                            value = s.value;
                            now = next;
                        }
                    }
                    let mut b = best.lock().unwrap();
                    if value > b.0 { *b = (value, now.write()); std::fs::write(format!("{out}/best_pl{limit}.txt"), &b.1).unwrap(); }
                    drop(b);
                    pool.insert(key(&now), (value, now));
                    if pool.len() > 200 {
                        let mut values: Vec<u32> = pool.values().map(|x| x.0).collect();
                        values.sort_unstable();
                        let cut = values[100];
                        pool.retain(|_, x| x.0 > cut);
                    }
                }
            });
        }
        scope.spawn(|| {
            let mut last = 0;
            while start.elapsed() < end {
                std::thread::sleep(std::time::Duration::from_secs(2));
                if start.elapsed().as_secs() >= last + 30 {
                    last = start.elapsed().as_secs();
                    println!("{last} s: {} candidates, best score {}, found {}", evals.load(Ordering::Relaxed), best.lock().unwrap().0, found.lock().unwrap().len());
                }
            }
        });
    });
}
