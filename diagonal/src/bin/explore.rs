//! explore split SEED.. | explore thirds [SEED..]  [--seconds 300] [--threads 10] [--limit 12] [--out DIR]
//! Random search with restarts. A candidate is scored by how far updates to two observers get, opposite ways; those that get far are flown.
//! split: any speed, up to 36 blocks, blocks may come in as whole new groups (a piston, an observer, slime).
//! thirds: each half maps onto itself when turned about a (1,1,1) axis: p -> (z,x,y) + t with x+y+z of t zero. Pistons and observers come in threes.
use diagonal::*;
use jsim::{Block, Machine, Pos, Sim};

fn value(sim: &mut Sim, m: &Machine, limit: usize) -> (u32, u32) {
    let all: Vec<(u32, [i32; 3])> = m.blocks.iter().filter(|b| matches!(b.1, Block::Observer { .. })).map(|b| progress(sim, m, b.0, limit, 18)).collect();
    let (mut pair, mut one) = (0, 0);
    for (i, a) in all.iter().enumerate() {
        one = one.max(a.0);
        for b in &all[i + 1..] {
            let opposite = (0..3).filter(|&k| a.1[k] * b.1[k] < 0).count() as u32;
            if opposite >= 2 && (0..3).all(|k| a.1[k] * b.1[k] <= 0) { pair = pair.max(a.0.min(b.0) * 8 + a.0.max(b.0) + opposite * 4); }
        }
    }
    (pair * 100 + one, one)
}

fn kind(rng: &mut Rng) -> Block {
    let face = rng.below(6) as u8;
    match rng.below(10) { 0..=3 => Block::Slime, 4..=5 => Block::Observer { looks: face, powered: false }, 6..=8 => Block::Piston { sticky: true, face, extended: false }, _ => Block::Piston { sticky: false, face, extended: false } }
}
fn full(m: &Machine, p: Pos) -> bool { m.blocks.iter().any(|b| b.0 == p) }
fn near(rng: &mut Rng, m: &Machine) -> Pos {
    loop { let p = jsim::step(m.blocks[rng.below(m.blocks.len())].0, rng.below(6) as u8); if !full(m, p) { return p; } }
}

fn change(rng: &mut Rng, m: &mut Machine) {
    let n = m.blocks.len();
    let i = rng.below(n);
    match rng.below(12) {
        0 | 1 => { let d = rng.below(6) as u8; match &mut m.blocks[i].1 { Block::Piston { face, .. } => *face = d, Block::Observer { looks, .. } => *looks = d, _ => {} } }
        2 => if let Block::Piston { sticky, .. } = &mut m.blocks[i].1 { *sticky = !*sticky },
        3 | 4 => m.blocks[i].0 = near(rng, m),
        5 => { let p = jsim::step(m.blocks[i].0, rng.below(6) as u8); if !full(m, p) { m.blocks[i].0 = p; } }
        6 => { let j = rng.below(n); let (a, b) = (m.blocks[i].1, m.blocks[j].1); m.blocks[i].1 = b; m.blocks[j].1 = a; }
        7 => m.blocks[i].1 = kind(rng),
        8 => if n > 18 { m.blocks.swap_remove(i); },
        9 => if n < 36 { let p = near(rng, m); let b = kind(rng); m.blocks.push((p, b)); },
        // A group: slime with a piston and an observer beside it.
        _ => if n < 34 {
            let slime = near(rng, m);
            m.blocks.push((slime, Block::Slime));
            for b in [Block::Piston { sticky: true, face: rng.below(6) as u8, extended: false }, Block::Observer { looks: rng.below(6) as u8, powered: false }] {
                let p = jsim::step(slime, rng.below(6) as u8);
                if !full(m, p) { m.blocks.push((p, b)); }
            }
        },
    }
}

/// One half of a threefold machine: its turn and one block of each group of three; the slime is free.
#[derive(Clone)]
struct Half { t: Pos, thirds: Vec<(Pos, Block)>, slime: Vec<Pos> }
fn turn_pos(p: Pos, t: Pos) -> Pos { [p[2] + t[0], p[0] + t[1], p[1] + t[2]] }
fn turn_dir(d: u8) -> u8 {
    let s = jsim::STEP[d as usize];
    let new = [s[2], s[0], s[1]];
    jsim::STEP.iter().position(|v| *v == new).expect("a direction") as u8
}
fn build(halves: &[Half; 2]) -> Option<Machine> {
    let mut m = Machine::default();
    for h in halves {
        for &(mut p, mut b) in &h.thirds {
            for _ in 0..3 {
                if full(&m, p) { return None; }
                m.blocks.push((p, b));
                p = turn_pos(p, h.t);
                match &mut b { Block::Piston { face, .. } => *face = turn_dir(*face), Block::Observer { looks, .. } => *looks = turn_dir(*looks), _ => {} }
            }
        }
        for &p in &h.slime { if full(&m, p) { return None; } m.blocks.push((p, Block::Slime)); }
    }
    Some(m)
}
fn cell(rng: &mut Rng) -> Pos { [rng.below(4) as i32, rng.below(4) as i32, rng.below(4) as i32] }
fn shift(rng: &mut Rng) -> Pos { rng.of(&[[0, 0, 0], [0, 0, 0], [1, -1, 0], [-1, 1, 0], [0, 1, -1], [0, -1, 1], [1, 0, -1], [-1, 0, 1]]) }
fn random_half(rng: &mut Rng) -> Half {
    let face = |rng: &mut Rng| rng.below(6) as u8;
    let piston = Block::Piston { sticky: true, face: face(rng), extended: false };
    let observer = Block::Observer { looks: face(rng), powered: false };
    let thirds = vec![(cell(rng), piston), (cell(rng), observer)];
    let mut slime = vec![cell(rng)];
    while slime.len() < 6 { let p = jsim::step(rng.of(&slime), face(rng)); if !slime.contains(&p) { slime.push(p); } }
    Half { t: shift(rng), thirds, slime }
}
fn change_half(rng: &mut Rng, h: &mut Half) {
    match rng.below(10) {
        0..=1 => { let i = rng.below(h.thirds.len()); let d = rng.below(6) as u8; match &mut h.thirds[i].1 { Block::Piston { face, .. } => *face = d, Block::Observer { looks, .. } => *looks = d, _ => {} } }
        2..=4 => { let i = rng.below(h.thirds.len()); h.thirds[i].0 = jsim::step(h.thirds[i].0, rng.below(6) as u8); }
        5..=7 => { if !h.slime.is_empty() { let i = rng.below(h.slime.len()); let from = if rng.below(2) == 0 { rng.of(&h.slime) } else { h.thirds[rng.below(h.thirds.len())].0 }; h.slime[i] = jsim::step(from, rng.below(6) as u8); } }
        8 => if h.slime.len() > 3 && rng.below(2) == 0 { h.slime.swap_remove(rng.below(h.slime.len())); } else if h.slime.len() < 6 { let from = rng.of(&h.slime); h.slime.push(jsim::step(from, rng.below(6) as u8)); },
        _ => h.t = shift(rng),
    }
}

fn main() {
    let (mut seconds, mut threads, mut limit, mut out, mut words) = (300u64, 10, 12, String::from("diagonal/found/explore"), vec![]);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut v = || args.next().expect("a value");
        match a.as_str() { "--seconds" => seconds = v().parse().unwrap(), "--threads" => threads = v().parse().unwrap(), "--limit" => limit = v().parse().unwrap(), "--out" => out = v(), _ => words.push(a) }
    }
    let mode = words.remove(0);
    let seeds: Vec<Machine> = words.iter().flat_map(|f| {
        let mut base = Machine::load(f).expect("a machine file");
        for b in &mut base.blocks { if b.1 == Block::Honey { b.1 = Block::Slime; } }
        orientations(&base).into_iter().filter(|o| &o.0[2..4] == "+y").map(|o| o.1).collect::<Vec<_>>()
    }).collect();
    let found = Found::new(&out, limit);
    let start = std::time::Instant::now();
    let end = std::time::Duration::from_secs(seconds);
    let (count, best) = (std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU32::new(0));
    std::thread::scope(|scope| {
        for t in 0..threads {
            let (seeds, found, count, best, mode) = (&seeds, &found, &count, &best, &mode);
            scope.spawn(move || {
                let mut rng = Rng(0x2545_f491_4f6c_dd1d_u64.wrapping_mul(t as u64 * 2 + 1));
                let mut sim = Sim::new();
                let mut judged = std::collections::HashSet::new();
                while start.elapsed() < end {
                    let mut halves = [random_half(&mut rng), random_half(&mut rng)];
                    let mut now = if mode == "split" { seeds[rng.below(seeds.len())].clone() } else {
                        loop { if let Some(m) = build(&halves) { break m; } halves = [random_half(&mut rng), random_half(&mut rng)]; }
                    };
                    let mut score = value(&mut sim, &now, limit).0;
                    let mut stale = 0;
                    while stale < 3000 && start.elapsed() < end {
                        let (mut next, mut h) = (now.clone(), halves.clone());
                        if mode == "split" {
                            for _ in 0..=rng.of(&[0, 0, 1, 2, 4]) { change(&mut rng, &mut next); }
                        } else {
                            for _ in 0..=rng.of(&[0, 0, 1, 2]) { let k = rng.below(2); change_half(&mut rng, &mut h[k]); }
                            let Some(m) = build(&h) else { continue };
                            next = m;
                        }
                        let (s, one) = value(&mut sim, &next, limit);
                        count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        stale += 1;
                        if one >= 9 {
                            let mut key: Vec<(Pos, u32)> = next.blocks.iter().map(|b| (b.0, b.1.code())).collect();
                            key.sort_unstable();
                            if judged.len() < 200_000 && judged.insert(key) { let f = judge(&mut sim, &next, limit, 9); found.record(&next, &f); }
                        }
                        if s >= score {
                            if s > score { stale = 0; }
                            score = s;
                            now = next;
                            halves = h;
                        }
                    }
                    best.fetch_max(score, std::sync::atomic::Ordering::Relaxed);
                }
            });
        }
    });
    println!("{mode}: {} candidates in {seconds} s, best score {} (strokes each way about {}), {} kinds found",
        count.into_inner(), best.load(std::sync::atomic::Ordering::Relaxed), best.into_inner() / 900, found.count());
}
