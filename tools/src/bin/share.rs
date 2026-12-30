//! Makes a flyer lighter without segments: `share FLYER.txt SECONDS OUTDIR [--over BPS] [--seed N] [--jobs N] [--heat H] [--blocks W]`.
//!
//! The builder gives every piston, every glue and every power block to one segment for good. Here nothing belongs to anything. It changes single blocks of a
//! machine that flies (moves, adds, removes, swaps kinds), runs what comes out in the engine, and keeps it if it still flies faster than --over. So one
//! piston can move several parts, a power block can ride with one part now and with another then, and two parts can share a stroke, whenever the game does it.
//!
//! What it looks at: how many blocks each stroke moves, from the very start on. All blocks have to make every move, so
//! (strokes per cycle) * PL >= (moves per cycle) * (blocks): a machine whose average stroke is far below its push limit is only badly balanced.
use jsim::{fate, step, Block, Fate, Machine, Pos, Sim, Trigger};
use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Mutex;
use std::time::Instant;

/// The push limit of the game. Some flyers live by strokes that are too heavy and fail, so the engine always has the limit that the flyer is meant for.
const GAME: usize = 12;

struct Dice(u64);
impl Dice {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let z = (self.0 ^ self.0 >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let z = (z ^ z >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ z >> 31
    }
    fn below(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
    fn part(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
}

/// What a machine does once it repeats itself.
#[derive(Clone, Debug)]
struct Run { period: i32, x: i32, sizes: Vec<usize>, peak: usize }
impl Run {
    fn speed(&self) -> f64 { 20.0 * f64::from(self.x) / f64::from(self.period) }
}

fn run(sim: &mut Sim, machine: &Machine, limit: usize, ticks: i32, over: f64) -> Option<Run> {
    sim.start(machine, limit).ok()?;
    let (mut seen, mut sizes, mut peak) = (HashMap::<u64, (i32, i32, usize)>::new(), vec![], 0);
    let west = machine.blocks.iter().map(|b| b.0[0]).min()?;
    for t in 1..=ticks {
        sim.tick().ok()?;
        for s in sim.strokes() {
            if !s.blocks.is_empty() { sizes.push(s.blocks.len()); peak = peak.max(s.blocks.len()); }
        }
        if t < 6 { continue; }
        if sim.quiet() { return None; }
        if sim.starting() || !sim.events().is_empty() { continue; }
        let mut cells = sim.cells();
        let low = cells.iter().map(|c| c.at[0]).min()?;
        // Something stays behind.
        if t >= 30 && f64::from(low - west) * 20.0 < f64::from(t - 20) * over { return None; }
        cells.sort_unstable();
        let mut hash = DefaultHasher::new();
        for c in &cells { ([c.at[0] - low, c.at[1], c.at[2]], c.block, c.moving).hash(&mut hash); }
        for (p, wait) in sim.ticks() { ([p[0] - low, p[1], p[2]], wait).hash(&mut hash); }
        if let Some(&(from, was, strokes)) = seen.get(&hash.finish()) {
            let there = cells.iter().filter(|c| !matches!(c.block, Block::Head { .. }) && !c.moving.is_some_and(|g| matches!(g.block, Block::Head { .. }) || g.source && !g.extending && false)).count();
            let out = Run { period: t - from, x: low - was, sizes: sizes.split_off(strokes), peak };
            return (there >= machine.blocks.len() && out.x > 0 && out.speed() > over + 1e-9).then_some(out);
        }
        seen.insert(hash.finish(), (t, low, sizes.len()));
    }
    None
}

/// How much each block weighs in the heaviest strokes: which blocks are worth changing. Follows every block from where it was placed.
fn blame(sim: &mut Sim, m: &Machine, limit: usize, ticks: i32, peak: usize) -> Vec<f64> {
    let mut who: HashMap<Pos, usize> = m.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    let mut out = vec![0.0; m.blocks.len()];
    if sim.start(m, limit).is_err() { return out; }
    for _ in 0..ticks {
        if sim.tick().is_err() { break; }
        for s in sim.strokes() {
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let moved: Vec<(Pos, usize)> = s.blocks.iter().filter_map(|p| who.remove(p).map(|i| (step(*p, way), i))).collect();
            for &(p, i) in &moved { out[i] += (s.blocks.len() as f64 - peak as f64).exp(); who.insert(p, i); }
        }
    }
    out
}

/// Power that no segment owns: redstone blocks that do not move like any glue, so one segment takes them along now and another then.
fn shared(sim: &mut Sim, m: &Machine, limit: usize, what: &Run) -> usize {
    let mut who: HashMap<Pos, usize> = m.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    let mut words = vec![vec![]; m.blocks.len()];
    if sim.start(m, limit).is_err() { return 0; }
    for t in 0..4 * what.period {
        if sim.tick().is_err() { return 0; }
        for s in sim.strokes() {
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let moved: Vec<(Pos, usize)> = s.blocks.iter().filter_map(|p| who.remove(p).map(|i| (step(*p, way), i))).collect();
            for (p, i) in moved { if t >= 2 * what.period { words[i].push(t); } who.insert(p, i); }
        }
    }
    let glue = |b: Block| matches!(b, Block::Slime | Block::Honey);
    let own: HashSet<&Vec<i32>> = m.blocks.iter().zip(&words).filter(|(b, _)| glue(b.1)).map(|(_, w)| w).collect();
    m.blocks.iter().zip(&words).filter(|(b, w)| b.1 == Block::Redstone && !own.contains(w)).count()
}

/// Smooth push limit: one stroke more at the top counts, but so does every other one that is nearly as heavy.
fn energy(run: &Run, blocks: usize, weight: f64) -> f64 {
    let sum: f64 = run.sizes.iter().map(|&s| (s as f64).exp()).sum::<f64>() / f64::from(run.x) * 4.0;
    sum.ln().max(run.peak as f64) + weight * blocks as f64
}

fn solid(dice: &mut Dice) -> Block {
    match dice.below(12) { 0..=4 => Block::Slime, 5..=8 => Block::Honey, 9 | 10 => Block::Redstone, _ => Block::Glass }
}
fn piston(dice: &mut Dice) -> Block {
    let sticky = dice.below(2) == 0;
    // Mostly the two that make sense: pushers look ahead, pullers back.
    let face = match dice.below(12) { 0 => dice.below(6) as u8, 1 => if sticky { 5 } else { 4 }, _ => if sticky { 4 } else { 5 } };
    Block::Piston { sticky, face, extended: false }
}

fn change(m: &Machine, blame: &[f64], dice: &mut Dice) -> Option<Machine> {
    let mut m = m.clone();
    let mut there: HashSet<Pos> = m.blocks.iter().map(|b| b.0).collect();
    let mut focus = m.blocks[dice.below(m.blocks.len())].0;
    let all: f64 = blame.iter().sum();
    if all > 0.0 && dice.below(3) > 0 {
        let mut left = all * dice.part();
        let i = blame.iter().position(|w| { left -= w; left <= 0.0 }).unwrap_or(0).min(m.blocks.len() - 1);
        focus = m.blocks[i].0;
        // Take one out of a heavy stroke right away. What follows may repair that.
        if dice.below(2) == 0 && !matches!(m.blocks[i].1, Block::Piston { .. }) { there.remove(&focus); m.blocks.swap_remove(i); }
    }
    match dice.below(5) {
        // A new piston with what it needs: glue or power on some of its sides. Often an old one that did the same goes.
        0 => {
            let pistons: Vec<usize> = (0..m.blocks.len()).filter(|&i| matches!(m.blocks[i].1, Block::Piston { .. })).collect();
            if dice.below(3) > 0 && !pistons.is_empty() { there.remove(&m.blocks.swap_remove(pistons[dice.below(pistons.len())]).0); }
            let by = m.blocks[dice.below(m.blocks.len())].0;
            let p = [step(by, dice.below(6) as u8), step(step(by, dice.below(6) as u8), dice.below(6) as u8)].into_iter().find(|p| !there.contains(p))?;
            m.blocks.push((p, piston(dice))); there.insert(p);
            for _ in 0..dice.below(4) {
                let q = step(p, dice.below(6) as u8);
                let b = if dice.below(4) == 0 { Block::Redstone } else { solid(dice) };
                if there.insert(q) { m.blocks.push((q, b)); }
            }
            if !m.blocks.iter().any(|b| m.start.iter().any(|t| matches!(t, Trigger::Update(q) if *q == b.0))) { m.start = vec![Trigger::Update(p)]; }
            return Some(m);
        }
        // Some blocks that are close together move by one, all the same way.
        1 => {
            let (reach, way) = (1 + dice.below(2) as i32, dice.below(6) as u8);
            let mut picked: Vec<usize> = (0..m.blocks.len()).filter(|&i| (0..3).map(|a| (m.blocks[i].0[a] - focus[a]).abs()).sum::<i32>() <= reach).collect();
            if picked.is_empty() { return None; }
            if dice.below(2) == 0 { let kind = std::mem::discriminant(&m.blocks[picked[0]].1); picked.retain(|&i| std::mem::discriminant(&m.blocks[i].1) == kind); }
            for &i in &picked { there.remove(&m.blocks[i].0); }
            for &i in &picked {
                let (old, new) = (m.blocks[i].0, step(m.blocks[i].0, way));
                if !there.insert(new) { return None; }
                m.blocks[i].0 = new;
                for t in &mut m.start { if let Trigger::Update(q) = t { if *q == old { *q = new; } } }
            }
            return Some(m);
        }
        _ => {}
    }
    for _ in 0..match dice.below(10) { 0..=3 => 1, 4..=6 => 2, 7 | 8 => 3, _ => 5 } {
        let n = m.blocks.len();
        // Changes that belong together are near each other.
        let near: Vec<usize> = (0..n).filter(|&i| (0..3).map(|a| (m.blocks[i].0[a] - focus[a]).abs()).sum::<i32>() <= 3).collect();
        let i = if near.is_empty() || dice.below(5) == 0 { dice.below(n) } else { near[dice.below(near.len())] };
        let free = |dice: &mut Dice, there: &HashSet<Pos>, by: Pos| {
            let (a, b) = (step(by, dice.below(6) as u8), dice.below(6) as u8);
            [a, step(a, b)].into_iter().find(|p| !there.contains(p))
        };
        match dice.below(16) {
            0..=2 if n > 6 => { there.remove(&m.blocks[i].0); focus = m.blocks.swap_remove(i).0; }
            3..=5 => { let p = free(dice, &there, m.blocks[i].0)?; let b = solid(dice); m.blocks.push((p, b)); there.insert(p); focus = p; }
            6..=10 => {
                let j = if near.is_empty() || dice.below(4) == 0 { dice.below(n) } else { near[dice.below(near.len())] };
                let (p, old) = (free(dice, &there, m.blocks[j].0)?, m.blocks[i].0);
                m.blocks[i].0 = p; there.remove(&old); there.insert(p); focus = p;
                for t in &mut m.start { if let Trigger::Update(q) = t { if *q == old { *q = p; } } }
            }
            11 | 12 => { if !matches!(m.blocks[i].1, Block::Piston { .. }) { m.blocks[i].1 = solid(dice); } focus = m.blocks[i].0; }
            13 => { let b = piston(dice); if matches!(m.blocks[i].1, Block::Piston { .. }) { m.blocks[i].1 = b; } else { m.blocks[i].1 = b; } focus = m.blocks[i].0; }
            14 if !near.is_empty() => { let j = near[dice.below(near.len().max(1)).min(near.len().checked_sub(1)?)]; let b = m.blocks[i].1; m.blocks[i].1 = m.blocks[j].1; m.blocks[j].1 = b; }
            _ => if dice.below(3) == 0 {
                let all: Vec<Pos> = m.blocks.iter().filter(|b| matches!(b.1, Block::Piston { .. })).map(|b| b.0).collect();
                m.start = vec![Trigger::Update(*all.get(dice.below(all.len().max(1)))?)];
            } else { let p = free(dice, &there, m.blocks[i].0)?; let b = piston(dice); m.blocks.push((p, b)); there.insert(p); focus = p; },
        }
    }
    Some(m)
}

/// Does it fly with this push limit at many places? The game gives some orders by the place.
fn sure(sim: &mut Sim, m: &Machine, limit: usize, run: &Run) -> bool {
    [[0, 0, 0], [1000, 7, -350], [-513, -41, 222], [77, 90, 1001], [-2048, 3, -999], [5, 1, 2], [-300, -7, 13], [9, 60, -4]].into_iter().all(|by| {
        matches!(fate(sim, &m.moved(by), limit, 300, 6), Fate::Flies { period, by: [x, 0, 0], .. } if x > 0 && x * run.period == run.x * period)
    })
}

/// One block less, one more, or one that goes elsewhere or becomes another.
#[derive(Clone, Copy)]
struct Edit { off: Option<usize>, on: Option<(Pos, Block)>, at: Pos }

fn edits(m: &Machine) -> Vec<Edit> {
    let there: HashSet<Pos> = m.blocks.iter().map(|b| b.0).collect();
    let mut free: Vec<Pos> = there.iter().flat_map(|&p| (0..6).map(move |d| step(p, d))).filter(|p| !there.contains(p)).collect();
    free.sort_unstable();
    free.dedup();
    let plain = [Block::Slime, Block::Honey, Block::Redstone, Block::Glass];
    let [push, pull] = [(false, 5), (true, 4)].map(|(sticky, face)| Block::Piston { sticky, face, extended: false });
    let mut out = vec![];
    for (i, &(at, b)) in m.blocks.iter().enumerate() {
        out.push(Edit { off: Some(i), on: None, at });
        let is_piston = matches!(b, Block::Piston { .. });
        out.extend([&plain[..], &[push, pull][..]].concat().into_iter().filter(|&k| k != b && (is_piston || !matches!(k, Block::Piston { .. }))).map(|k| Edit { off: Some(i), on: Some((at, k)), at }));
        out.extend(free.iter().map(|&p| Edit { off: Some(i), on: Some((p, b)), at: p }));
    }
    out.extend(free.iter().flat_map(|&p| plain.into_iter().chain([push, pull]).map(move |b| Edit { off: None, on: Some((p, b)), at: p })));
    out
}
fn apply(m: &Machine, edits: &[Edit]) -> Option<Machine> {
    let gone: Vec<usize> = edits.iter().filter_map(|e| e.off).collect();
    if gone.len() == 2 && gone[0] == gone[1] { return None; }
    let mut out = Machine { blocks: m.blocks.iter().enumerate().filter(|(i, _)| !gone.contains(i)).map(|b| *b.1).collect(), ..m.clone() };
    for (p, b) in edits.iter().filter_map(|e| e.on) {
        if out.blocks.iter().any(|o| o.0 == p) { return None; }
        out.blocks.push((p, b));
    }
    // The piston that starts it may have moved.
    for e in edits {
        if let (Some(i), Some((p, _))) = (e.off, e.on) { for t in &mut out.start { if let Trigger::Update(q) = t { if *q == m.blocks[i].0 { *q = p; } } } }
    }
    Some(out)
}

/// Every one or two changes that are at most `reach` apart: which of them fly with a lower push limit?
fn pairs(m: &Machine, limit: usize, parts: usize, below: usize, reach: i32, over: f64, jobs: usize, seconds: f64, out: &str) {
    let (all, clock, next) = (edits(m), Instant::now(), std::sync::atomic::AtomicUsize::new(0));
    let (tried, found) = (std::sync::atomic::AtomicUsize::new(0), Mutex::new(Vec::<(f64, Run, Machine)>::new()));
    let order = std::sync::atomic::Ordering::Relaxed;
    std::thread::scope(|scope| for _ in 0..jobs { scope.spawn(|| {
        let mut sim = Sim::new();
        loop {
            let i = next.fetch_add(1, order);
            if i >= all.len() || clock.elapsed().as_secs_f64() > seconds { break; }
            for j in i..all.len() {
                let (a, b) = (all[i], all[j]);
                if (0..3).map(|k| (a.at[k] - b.at[k]).abs()).sum::<i32>() > reach { continue; }
                let Some(new) = (if i == j { apply(m, &[a]) } else { apply(m, &[a, b]) }) else { continue };
                tried.fetch_add(1, order);
                let Some(r) = run(&mut sim, &new, below, 150, over) else { continue };
                // Looking for flyers that are no lighter: only those with a shared part.
                if below >= limit {
                    if shared(&mut sim, &new, below, &r) <= parts { continue; }
                    // And only if it needs all its power.
                    let idle = (0..new.blocks.len()).filter(|&i| new.blocks[i].1 == Block::Redstone).any(|i| {
                        let less = Machine { blocks: [&new.blocks[..i], &new.blocks[i + 1..]].concat(), ..new.clone() };
                        run(&mut sim, &less, below, 150, over).is_some()
                    });
                    if idle { continue; }
                }
                if sure(&mut sim, &new, below, &r) { found.lock().unwrap().push((energy(&r, new.blocks.len(), 0.03), r, new)); }
            }
        }
    }); });
    let mut found = found.into_inner().unwrap();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!("{} single changes, first ones done {}, tried {}, {} fly with push limit {below}, {:.0} s", all.len(), next.load(order).min(all.len()), tried.load(order), found.len(), clock.elapsed().as_secs_f64());
    for (k, (_, r, new)) in found.iter().take(5).enumerate() {
        println!("  {:.3} b/s, peak {}, {} blocks, {} shared, strokes {:?}", r.speed(), r.peak, new.blocks.len(), shared(&mut Sim::new(), new, below, r), r.sizes);
        std::fs::write(format!("{out}/pair_pl{:02}_{k}.txt", r.peak), new.write()).expect("written");
    }
}

struct Best { energy: f64, peak: usize, limit: usize, machine: Machine }

fn main() {
    let all: Vec<String> = std::env::args().skip(1).collect();
    let value = |name: &str, or: f64| all.iter().position(|a| a == name).and_then(|i| all.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(or);
    let (over, seed, jobs, heat, weight) = (value("--over", 5.0), value("--seed", 1.0) as u64, value("--jobs", 10.0) as usize, value("--heat", 0.5), value("--blocks", 0.03));
    let first = Machine::load(&all[0]).expect("a machine");
    let (seconds, out): (f64, &str) = (all[1].parse().expect("seconds"), &all[2]);
    let mut sim = Sim::new();
    let Some((limit, now)) = (GAME..60).find_map(|limit| run(&mut sim, &first, limit, 150, over).map(|r| (limit, r))) else { println!("{}: does not fly faster than {over}", all[0]); return };
    println!("{}: {:.3} b/s ({} in {}), peak {}, {} blocks, {} shared, strokes {:?}, sure {}", all[0], now.speed(), now.x, now.period, now.peak, first.blocks.len(), shared(&mut Sim::new(), &first, limit, &now), now.sizes, sure(&mut sim, &first, limit, &now));
    std::fs::create_dir_all(out).expect("a folder");
    if value("--pairs", 0.0) > 0.0 {
        pairs(&first, limit, shared(&mut Sim::new(), &first, limit, &now), value("--below", (limit - 1) as f64) as usize, value("--pairs", 0.0) as i32, over, jobs, seconds, out);
        return;
    }
    let best = Mutex::new(Best { energy: energy(&now, first.blocks.len(), weight), peak: now.peak, limit, machine: first.clone() });
    let (clock, counts) = (Instant::now(), Mutex::new([0usize; 4]));
    std::thread::scope(|scope| for job in 0..jobs {
        let (best, counts, first, clock) = (&best, &counts, &first, &clock);
        scope.spawn(move || {
            let (mut dice, mut sim) = (Dice(seed * 1000 + job as u64), Sim::new());
            let (mut here, mut most, mut goal) = (first.clone(), limit, limit - 1);
            let mut mine = f64::INFINITY;
            let (mut heavy, mut top): (Vec<f64>, usize) = (vec![], limit);
            let (mut tried, mut flew, mut took) = (0, 0, 0);
            // Heats up and cools down again and again, each time from the best one of all.
            let round = (seconds / 6.0).clamp(4.0, 40.0);
            let mut last = -1;
            loop {
                let t = clock.elapsed().as_secs_f64();
                if t > seconds { break; }
                let k = (t / round) as i32;
                if k != last {
                    last = k;
                    let b = best.lock().unwrap();
                    if job % 3 != 0 || k == 0 { (here, mine, heavy, top) = (b.machine.clone(), b.energy, vec![], b.peak); }
                    // Some try with less right away, the others may get a little heavier on the way.
                    most = (b.limit + [0, 0, 1, 2][job % 4]).max(GAME);
                    goal = b.limit - 1;
                }
                let warm = heat * (1.0 - (t / round).fract()).powi(2) * [0.4, 1.0, 1.8][job % 3] + 0.01;
                for _ in 0..50 {
                    if heavy.is_empty() { heavy = blame(&mut sim, &here, most, 45, top); }
                    let Some(next) = change(&here, &heavy, &mut dice) else { continue };
                    tried += 1;
                    // With less first: most fail at once, so that is quick. Only some go on as they are, to get about.
                    let less = if goal >= GAME { run(&mut sim, &next, goal, 150, over) } else { None };
                    if less.is_none() && goal >= GAME && dice.below(4) > 0 { continue; }
                    let Some(r) = less.or_else(|| run(&mut sim, &next, most, 150, over)) else { continue };
                    flew += 1;
                    let e = energy(&r, next.blocks.len(), weight);
                    if e > mine - warm * dice.part().max(1e-12).ln() { continue; }
                    took += 1;
                    (here, mine) = (next, e);
                    (heavy, top) = (vec![], r.peak);
                    let worth = { let b = best.lock().unwrap(); e < b.energy - 1e-9 };
                    if worth { counts.lock().unwrap()[3] += 1; }
                    if worth && sure(&mut sim, &here, r.peak.max(GAME), &r) {
                        let mut b = best.lock().unwrap();
                        if e < b.energy {
                            if r.peak < b.peak {
                                println!("{:6.1} s: PL{} at {:.3} b/s ({} in {}), {} blocks, strokes {:?}", clock.elapsed().as_secs_f64(), r.peak, r.speed(), r.x, r.period, here.blocks.len(), r.sizes);
                            }
                            *b = Best { energy: e, peak: r.peak, limit: r.peak.max(GAME), machine: here.clone() };
                            std::fs::write(format!("{out}/pl{:02}_s{seed}.txt", r.peak), here.write()).expect("written");
                        }
                    }
                }
            }
            let mut c = counts.lock().unwrap();
            c[0] += tried; c[1] += flew; c[2] += took;
        });
    });
    let b = best.lock().unwrap();
    let r = run(&mut sim, &b.machine, b.limit, 150, over).expect("it flew");
    let c = counts.lock().unwrap();
    println!("best: PL{} at {:.3} b/s ({} in {}), {} blocks, {} shared, strokes {:?}; tried {}, {} flew, {} taken, {} better before the last check", r.peak, r.speed(), r.x, r.period, b.machine.blocks.len(), shared(&mut Sim::new(), &b.machine, b.limit, &r), r.sizes, c[0], c[1], c[2], c[3]);
}
