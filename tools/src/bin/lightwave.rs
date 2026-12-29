//! Lighter layers for a wave: every layer is the one below it, one block up and one ahead, every other one mirrored. Only its neighbours move it, 4 blocks in 15 gt.
//! lightwave MOTIF.txt SECONDS OUTDIR [--limit N] [--pairs] [--jobs N] [--seed N] [--heat H]
//! MOTIF: lines "x z block.." of layer 0, "mirror M" (z becomes M-z), and "pull X Z AFTER": outside pistons that pull the front layer.
use jsim::{Block, Machine, Pos, Sim};
use std::collections::{BTreeMap, HashSet};
use std::sync::{Mutex, atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed}};
use std::time::{Duration, Instant};

const LAYERS: i32 = 9;
type Cell = ((i32, i32), Block);
#[derive(Clone)]
struct Motif { cells: Vec<Cell>, mirror: i32, pulls: Vec<(i32, i32, i32)> }

fn turned(b: Block) -> Block {
    let f = |d: u8| match d { 2 => 3, 3 => 2, d => d };
    match b { Block::Piston { sticky, face, extended } => Block::Piston { sticky, face: f(face), extended }, Block::Terracotta(d) => Block::Terracotta(f(d)), b => b }
}
/// The first cycle's strokes begin at tick 3.
const FIRST: i32 = 3;
struct Out { moves: [i32; 3], peak: usize, sum: f64, rest: usize }

fn build(m: &Motif) -> Vec<(Pos, Block)> {
    let mut out = vec![]; let mut seen = HashSet::new();
    let top = LAYERS - 1;
    for i in 0..LAYERS { for &((x, z), b) in &m.cells {
        // Nobody is there to pull the front layer: outside pistons do that, and nothing sticks out of it.
        if i == top && x > 1 { continue; }
        let (z, b) = if i % 2 == 0 { (z, b) } else { (m.mirror - z, turned(b)) };
        let p = [i + x, i, z];
        if seen.insert(p) { out.push((p, b)); }
    } }
    out
}
/// Runs the wave for `cycles`. None if a layer in the middle is not where it should be.
fn run(sim: &mut Sim, m: &Motif, limit: usize, cycles: i32) -> Option<Out> {
    let top = LAYERS - 1;
    let blocks = build(m);
    let base = Machine { blocks, ..Machine::default() };
    sim.start(&base, limit).ok()?;
    let glue = m.cells.iter().find(|c| c.1 == Block::Slime)?.0;
    // Three layers under the front one.
    let look = [top - 1, top - 2, top - 3];
    let lane = |i: i32| if i % 2 == 0 { glue.1 } else { m.mirror - glue.1 };
    let mut out = Out { moves: [0; 3], peak: 0, sum: 0.0, rest: 0 };
    let end = FIRST + 15 * (cycles - 1) + 9 + 3 * 3 + 3;
    let mut made = [0i32; LAYERS as usize];
    for t in 0..end {
        // Outside pistons: put in place already out, right before they come in, and gone when they are.
        let k = (t + 1 - FIRST).div_euclid(15); let w = (t + 1 - FIRST).rem_euclid(15);
        if k >= 0 { for &(x, z, after) in &m.pulls {
            let at = |dx: i32| [top + x + 4 * k + dx, top, z];
            if w == after { sim.set(at(0), Some(Block::Piston { sticky: true, face: 4, extended: true })).ok()?; sim.set(at(-1), Some(Block::Head { sticky: true, face: 4 })).ok()?; sim.update(at(0)).ok()?; }
            if w == after + 3 { sim.set(at(0), None).ok()?; }
        } }
        sim.tick().ok()?;
        for s in sim.strokes() {
            if s.blocks.is_empty() { continue; }
            let way = if s.extends { s.face } else { s.face ^ 1 };
            if way != 5 { return None; }
            // Which layers moved: those whose marked slime is in it.
            let mut whose = None;
            for i in 0..LAYERS { let p = [i + glue.0 + made[i as usize], i, lane(i)]; if s.blocks.contains(&p) { if whose.is_some() { return None; } whose = Some(i); } }
            let Some(i) = whose else { if s.blocks.iter().any(|b| b[1] >= look[2] && b[1] < top) { return None; } continue };
            made[i as usize] += 1;
            if let Some(q) = look.iter().position(|&l| l == i) {
                out.moves[q] += 1;
                out.peak = out.peak.max(s.blocks.len()); out.sum += (s.blocks.len() as f64).exp();
            }
        }
        // Layer top-1-q has to move at FIRST + 3 (q+1) + 3 j for j in 0..4.
        if (t - FIRST).rem_euclid(3) == 1 { for q in 0..3 {
            let since = t - 1 - FIRST - 3 * (q + 1);
            let want = if since < 0 { 0 } else { (since / 15) * 4 + ((since % 15) / 3 + 1).min(4) };
            if (made[look[q as usize] as usize] - want).abs() > 0 { return None; }
        } }
    }
    out.rest = m.cells.len();
    Some(out)
}
fn energy(o: &Out) -> f64 { o.sum.ln().max(o.peak as f64) + 0.02 * o.rest as f64 }

fn read(text: &str) -> Motif {
    let mut m = Motif { cells: vec![], mirror: 0, pulls: vec![] };
    for l in text.lines() { let w: Vec<&str> = l.split_whitespace().collect(); let n = |i: usize| w[i].parse::<i32>().unwrap();
        match w.first() { None => {} Some(&"mirror") => m.mirror = n(1), Some(&"pull") => m.pulls.push((n(1), n(2), n(3))),
            _ => { let b = Machine::read(&format!("{} 0 {} {}", w[0], w[1], w[2..].join(" ")), "").unwrap().blocks[0].1; m.cells.push(((n(0), n(1)), b)); } } }
    m
}
fn write(m: &Motif) -> String {
    let b = Machine { blocks: m.cells.iter().map(|c| ([c.0.0, 0, c.0.1], c.1)).collect(), ..Machine::default() }.write();
    let mut out: String = b.lines().map(|l| { let w: Vec<&str> = l.split_whitespace().collect(); format!("{} {} {}\n", w[0], w[2], w[3..].join(" ")) }).collect();
    out += &format!("mirror {}\n", m.mirror); for p in &m.pulls { out += &format!("pull {} {} {}\n", p.0, p.1, p.2); } out
}
fn kinds() -> Vec<Block> {
    let p = |sticky, face| Block::Piston { sticky, face, extended: false };
    vec![Block::Slime, Block::Honey, Block::Redstone, Block::Glass, Block::Terracotta(5), p(false, 5), p(true, 4), p(false, 0), p(false, 1), p(false, 2), p(false, 3), p(false, 4), p(true, 5)]
}
/// All single changes: (gone, new).
fn singles(m: &Motif) -> Vec<(Vec<usize>, Vec<Cell>)> {
    let (mut out, all) = (vec![], kinds());
    let (z0, z1) = (m.cells.iter().map(|c| c.0.1).min().unwrap() - 1, m.cells.iter().map(|c| c.0.1).max().unwrap() + 1);
    let at = |p: (i32, i32)| m.cells.iter().position(|c| c.0 == p);
    for i in 0..m.cells.len() { out.push((vec![i], vec![])); }
    for x in -1..5 { for z in z0..=z1 { let i = at((x, z)); for &b in &all { if i.is_some_and(|i| m.cells[i].1 == b) { continue; } out.push((i.into_iter().collect(), vec![((x, z), b)])); }
        // Something moves there, or two change places.
        for (j, c) in m.cells.iter().enumerate() { if Some(j) == i { continue; } let mut gone = vec![j]; gone.extend(i); out.push((gone, vec![((x, z), c.1)])); if let Some(i) = i { if i < j { out.push((vec![i, j], vec![((x, z), c.1), (c.0, m.cells[i].1)])); } } } } }
    out
}
fn apply(m: &Motif, all: &[&(Vec<usize>, Vec<Cell>)]) -> Option<Motif> {
    let gone: Vec<usize> = all.iter().flat_map(|e| e.0.iter().copied()).collect();
    let mut cells: Vec<Cell> = m.cells.iter().enumerate().filter(|c| !gone.contains(&c.0)).map(|c| *c.1).collect();
    for e in all { for c in &e.1 { if cells.iter().any(|d| d.0 == c.0) { return None; } cells.push(*c); } }
    Some(Motif { cells, ..m.clone() })
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let get = |k: &str, d: f64| a.iter().position(|x| x == k).map_or(d, |i| a[i + 1].parse().unwrap());
    let m = read(&std::fs::read_to_string(&a[1]).unwrap()); let (secs, dir) = (a[2].parse::<f64>().unwrap(), &a[3]); std::fs::create_dir_all(dir).unwrap();
    let mut sim = Sim::new();
    let first = run(&mut sim, &m, 14.max(get("--at", 14.0) as usize), 2);
    let Some(o) = first else { println!("the wave does not run"); return; };
    println!("wave: PL {}, {} cells, energy {:.2}", o.peak, m.cells.len(), energy(&o));
    let (limit, jobs, start) = (get("--limit", o.peak as f64 - 1.0) as usize, get("--jobs", 11.0) as usize, Instant::now());
    let (tried, ran, stop, found) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicBool::new(false), Mutex::new(BTreeMap::<String, usize>::new()));
    let keep = |m: &Motif, o: &Out| { let mut m = m.clone(); m.cells.sort_by_key(|c| c.0); let text = write(&m); let mut f = found.lock().unwrap(); if f.insert(text.clone(), o.peak).is_none() && f.len() < 400 { std::fs::write(format!("{dir}/pl{:02}_{}.txt", o.peak, f.len()), text).unwrap(); if f.len() < 9 { println!("FOUND PL {} with {} cells after {:.0} s", o.peak, m.cells.len(), start.elapsed().as_secs_f64()); } } };
    if a.iter().any(|x| x == "--pairs") {
        let s = singles(&m); let next = AtomicUsize::new(0); println!("{} single changes", s.len());
        // A list in steps, so that what was not reached is spread out.
        std::thread::scope(|sc| { for _ in 0..jobs { sc.spawn(|| { let mut sim = Sim::new(); loop {
            let i = next.fetch_add(1, Relaxed); if i >= s.len() || start.elapsed().as_secs_f64() > secs { break; } let i = i * 7919 % s.len();
            for j in i..s.len() { let Some(n) = (if i == j { apply(&m, &[&s[i]]) } else { apply(&m, &[&s[i], &s[j]]) }) else { continue }; tried.fetch_add(1, Relaxed); if let Some(o) = run(&mut sim, &n, limit, 2) { ran.fetch_add(1, Relaxed); keep(&n, &o); } }
        } }); } });
        println!("tried {}, ran {}, {} of {} first ones, {:.0} s", tried.load(Relaxed), ran.load(Relaxed), next.load(Relaxed).min(s.len()), s.len(), start.elapsed().as_secs_f64());
        return;
    }
    if a.iter().any(|x| x == "--less") {
        // One block goes, and any two other changes. --also DIR: the same from the waves in there, for as long as there is time.
        let mut bases = vec![m.clone()];
        if let Some(i) = a.iter().position(|x| x == "--also") { let mut f: Vec<_> = std::fs::read_dir(&a[i + 1]).unwrap().map(|f| f.unwrap().path()).filter(|p| p.to_str().unwrap().contains("/pl")).collect(); f.sort(); bases = f.iter().map(|f| read(&std::fs::read_to_string(f).unwrap())).collect(); }
        let one = a.iter().any(|x| x == "--one");
        let mut done = 0;
        for m in &bases { if start.elapsed().as_secs_f64() > secs { break; }
            let s = singles(m); let n = m.cells.len(); let next = AtomicUsize::new(0);
            std::thread::scope(|sc| { for _ in 0..jobs { sc.spawn(|| { let mut sim = Sim::new(); loop {
                let k = next.fetch_add(1, Relaxed); if k >= n * s.len() || start.elapsed().as_secs_f64() > secs { break; } let (r, i) = (k % n, n + k / n); if i >= s.len() { continue; }
                for j in if one { i..i + 1 } else { i..s.len() } { let Some(c) = (if i == j { apply(m, &[&s[r], &s[i]]) } else { apply(m, &[&s[r], &s[i], &s[j]]) }) else { continue }; tried.fetch_add(1, Relaxed); if let Some(o) = run(&mut sim, &c, limit, 2) { ran.fetch_add(1, Relaxed); keep(&c, &o); } }
            } }); } });
            if start.elapsed().as_secs_f64() < secs { done += 1; }
        }
        println!("{done} of {} waves done, tried {}, ran {}, {:.0} s", bases.len(), tried.load(Relaxed), ran.load(Relaxed), start.elapsed().as_secs_f64());
        return;
    }
    let best = Mutex::new((energy(&o), m.clone(), o.peak));
    let heat0 = get("--heat", 0.4); let seed = get("--seed", 1.0) as u64;
    std::thread::scope(|sc| { for job in 0..jobs { let (best, tried, ran, keep, stop, m) = (&best, &tried, &ran, &keep, &stop, &m); sc.spawn(move || {
        let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (job as u64 + 1).wrapping_mul(0xD1B5_4A32_D192_ED03); let mut rnd = move |n: usize| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; ((x >> 11) % n as u64) as usize };
        let mut sim = Sim::new(); let mut here = m.clone(); let mut e = f64::INFINITY; let mut all = singles(&here); let mut last = Instant::now();
        while !stop.load(Relaxed) && start.elapsed() < Duration::from_secs_f64(secs) {
            if last.elapsed().as_secs_f64() > 12.0 { last = Instant::now(); if rnd(2) == 0 { let b = best.lock().unwrap(); here = b.1.clone(); e = b.0; all = singles(&here); } }
            let k = 1 + rnd(3); let pick: Vec<_> = (0..k).map(|_| &all[rnd(all.len())]).collect();
            let Some(n) = apply(&here, &pick) else { continue }; if n.cells.len() > m.cells.len() + 5 { continue; }
            tried.fetch_add(1, Relaxed);
            let lim = limit + [0, 1, 1, 2][job % 4]; let Some(o) = run(&mut sim, &n, lim, 1) else { continue };
            let new = energy(&o); let heat = heat0 * (1.0 - start.elapsed().as_secs_f64() / secs).max(0.02);
            if new > e && (rnd(1 << 20) as f64 / (1 << 20) as f64) >= ((e - new) / heat).exp() { continue; }
            let Some(o) = run(&mut sim, &n, lim, 2) else { continue }; ran.fetch_add(1, Relaxed);
            here = n; e = new; all = singles(&here); if o.peak <= limit { keep(&here, &o); }
            let mut b = best.lock().unwrap(); if energy(&o) < b.0 { if o.peak < b.2 { println!("PL {} with {} cells after {:.0} s", o.peak, here.cells.len(), start.elapsed().as_secs_f64()); } *b = (energy(&o), here.clone(), o.peak); }
        }
    }); } });
    let b = best.lock().unwrap(); println!("best PL {}, energy {:.2}, {} cells; tried {}, taken {}", b.2, b.0, b.1.cells.len(), tried.load(Relaxed), ran.load(Relaxed)); std::fs::write(format!("{dir}/best.txt"), write(&b.1)).unwrap();
}
