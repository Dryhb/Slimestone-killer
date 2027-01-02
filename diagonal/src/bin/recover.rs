//! recover [--seconds 1200] [--threads 10] [--limit 12] [--period 9] [--by 2] [--out DIR]
//! From nothing: random search for straight flyers of slime, redstone blocks, observers and pistons, started by one update.
//! Every flyer that `fate` confirms is kept, the smallest for each speed. The aim is `--by` blocks in `--period` gt.
use diagonal::*;
use jsim::{fate, Block, Fate, Machine, Pos, Sim, Trigger};
use std::collections::BTreeMap;

fn starters(m: &Machine) -> impl Iterator<Item = Pos> + '_ { m.blocks.iter().filter(|b| matches!(b.1, Block::Piston { .. } | Block::Observer { .. })).map(|b| b.0) }

/// Strokes that keep going one way along x, after an update to `p`, and the ticks that the last one took.
fn run(sim: &mut Sim, m: &Machine, p: Pos, limit: usize) -> (u32, i32) {
    if sim.start(&with(m, &[(0, Trigger::Update(p))]), limit).is_err() { return (0, 0); }
    let (mut n, mut way, mut idle, mut last) = (0u32, 0, 0, 0);
    'run: for t in 1..200 {
        if sim.tick().is_err() { break; }
        idle += 1;
        for s in sim.strokes() {
            if s.blocks.len() < 3 { continue; }
            let step = jsim::STEP[s.face as usize].map(|v| if s.extends { v } else { -v });
            if step[1] != 0 || step[2] != 0 || step[0] * way < 0 { if step[0] * way < 0 { break 'run; } continue; }
            way = step[0];
            n += 1;
            idle = 0;
            last = t;
        }
        if n >= 20 || idle > 24 || sim.quiet() { break; }
    }
    (n, last)
}

fn kind(rng: &mut Rng) -> Block {
    let face = if rng.below(2) == 0 { rng.of(&[4, 5]) } else { rng.below(6) as u8 };
    match rng.below(20) { 0..=6 => Block::Slime, 7..=9 => Block::Redstone, 10..=11 => Block::Observer { looks: face, powered: false }, 12..=16 => Block::Piston { sticky: true, face, extended: false }, _ => Block::Piston { sticky: false, face, extended: false } }
}
fn full(m: &Machine, p: Pos) -> bool { m.blocks.iter().any(|b| b.0 == p) }
fn near(rng: &mut Rng, m: &Machine) -> Pos {
    loop { let mut p = jsim::step(m.blocks[rng.below(m.blocks.len())].0, rng.below(6) as u8); if rng.below(5) == 0 { p = jsim::step(p, rng.below(6) as u8); } if !full(m, p) { return p; } }
}
fn change(rng: &mut Rng, m: &mut Machine, most: usize) {
    let n = m.blocks.len();
    let i = rng.below(n);
    match rng.below(11) {
        0 | 1 => { let d = rng.below(6) as u8; match &mut m.blocks[i].1 { Block::Piston { face, .. } => *face = d, Block::Observer { looks, .. } => *looks = d, _ => {} } }
        2 => if let Block::Piston { sticky, .. } = &mut m.blocks[i].1 { *sticky = !*sticky },
        3 => m.blocks[i].0 = near(rng, m),
        4 | 5 => { let p = jsim::step(m.blocks[i].0, rng.below(6) as u8); if !full(m, p) { m.blocks[i].0 = p; } }
        6 => { let j = rng.below(n); let (a, b) = (m.blocks[i].1, m.blocks[j].1); m.blocks[i].1 = b; m.blocks[j].1 = a; }
        7 => m.blocks[i].1 = kind(rng),
        8 => if n > 5 { m.blocks.swap_remove(i); },
        // A copy of a block, moved along: flyers often repeat themselves.
        9 => if n < most { let b = m.blocks[i].1; let mut p = m.blocks[i].0; p[0] += rng.of(&[-2, -1, 1, 2]); p[1] += rng.of(&[-1, 0, 0, 1]); p[2] += rng.of(&[-1, 0, 0, 1]); if !full(m, p) { m.blocks.push((p, b)); } },
        _ => if n < most { let p = near(rng, m); let b = kind(rng); m.blocks.push((p, b)); },
    }
}
fn random(rng: &mut Rng) -> Machine {
    let mut m = Machine::default();
    m.blocks.push(([0, 0, 0], Block::Piston { sticky: true, face: rng.of(&[4, 5]), extended: false }));
    let n = 6 + rng.below(12);
    while m.blocks.len() < n { let p = near(rng, &m); let b = kind(rng); m.blocks.push((p, b)); }
    m
}

fn main() {
    let (mut seconds, mut threads, mut limit, mut period, mut by, mut out, mut seed) = (1200u64, 10usize, 12usize, 9, 2, String::from("diagonal/found/recover"), 0u64);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let v = args.next().expect("a value");
        match a.as_str() { "--seconds" => seconds = v.parse().unwrap(), "--threads" => threads = v.parse().unwrap(), "--limit" => limit = v.parse().unwrap(), "--period" => period = v.parse().unwrap(), "--by" => by = v.parse().unwrap(), "--out" => out = v, "--seed" => seed = v.parse().unwrap(), _ => panic!("{a}?") }
    }
    std::fs::create_dir_all(&out).expect("the folder");
    let start = std::time::Instant::now();
    let end = std::time::Duration::from_secs(seconds);
    let want = f64::from(by) / f64::from(period);
    let target = 20.0 * want;
    // For each speed (gt, blocks), the fewest blocks seen.
    let best: std::sync::Mutex<BTreeMap<(i32, i32), usize>> = std::sync::Mutex::default();
    let count = std::sync::atomic::AtomicU64::new(0);
    std::thread::scope(|scope| {
        for t in 0..threads {
            let (best, count, out) = (&best, &count, &out);
            scope.spawn(move || {
                let mut rng = Rng(0x2545_f491_4f6c_dd1d_u64.wrapping_mul((t as u64 + seed * 64) * 2 + 1));
                for _ in 0..20 { rng.next(); }
                let mut sim = Sim::new();
                let mut judged = std::collections::HashSet::new();
                while start.elapsed() < end {
                    let mut now = random(&mut rng);
                    let (mut score, mut stale) = (0u64, 0);
                    while stale < 20_000 && start.elapsed() < end {
                        let mut next = now.clone();
                        for _ in 0..=rng.of(&[0, 0, 1, 2, 4]) { change(&mut rng, &mut next, 30); }
                        count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        stale += 1;
                        // One starter, each in turn by chance: all of them would cost too much.
                        let all: Vec<Pos> = starters(&next).collect();
                        let mut s = (0u64, 0u32, [0; 3]);
                        for _ in 0..3.min(all.len()) {
                            let p = rng.of(&all);
                            let (n, last) = run(&mut sim, &next, p, limit);
                            // Strokes first, then how fast they come, then fewer blocks.
                            let pace = if n < 2 { 0 } else { u64::from(n) * 100 / last.max(1) as u64 };
                            let v = u64::from(n.min(12)) * 10_000 + pace.min(99) * 100 + (99 - next.blocks.len() as u64);
                            if v > s.0 { s = (v, n, p); }
                            if n >= 8 { break; }
                        }
                        if s.1 >= 8 {
                            let mut key: Vec<(Pos, u32)> = next.blocks.iter().map(|b| (b.0, b.1.code())).collect();
                            key.sort_unstable();
                            if judged.len() < 300_000 && judged.insert(key) {
                                if let Fate::Flies { by, period, .. } = fate(&mut sim, &with(&next, &[(0, Trigger::Update(s.2))]), limit, 900, 12) {
                                    let dist = by[0].abs() + by[2].abs();
                                    let mut b = best.lock().unwrap();
                                    if by[1] == 0 && dist > 0 && b.get(&(period, dist)).is_none_or(|&n| next.blocks.len() < n) {
                                        b.insert((period, dist), next.blocks.len());
                                        let speed = 20.0 * f64::from(dist) / f64::from(period);
                                        std::fs::write(format!("{out}/{dist}in{period}_{}b.txt", next.blocks.len()), format!("# flies {by:?} in {period} gt from update {:?}, push limit {limit}\n{}", s.2, next.write())).expect("write");
                                        println!("{:6.0} s  {dist} in {period} ({speed:.3} b/s), {} blocks", start.elapsed().as_secs_f64(), next.blocks.len());
                                    }
                                    drop(b);
                                    // Smaller versions of a flyer: start from it.
                                    stale = 0;
                                }
                            }
                        }
                        if s.0 >= score { if s.0 / 100 > score / 100 { stale = 0; } score = s.0; now = next; }
                    }
                }
            });
        }
    });
    println!("recover: {} candidates in {:.0} s, wanted {target:.3} b/s", count.into_inner(), start.elapsed().as_secs_f64());
    for ((period, dist), blocks) in best.into_inner().unwrap() { println!("  {dist} in {period}: {blocks} blocks"); }
}
