//! pad A B: hybrid bodies (glue from both, B's redstone) of every size, with fillers so that the weight is right.
use sj::{edit::*, hyb::{add, body, connected}, join::*, norm::*, *};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let ch = vec![Norm::load(&a[0]), Norm::load(&a[1])]; let codes = codes(); let (k, lo, hi) = (17, 1, 27);
    let secs: u64 = a[2].parse().unwrap(); let t0 = std::time::Instant::now(); let mut places = vec![]; for d in 0..12i32 { for ob in 0..2 { for dx in -3..=3i32 { for dy in -4..=4i32 { for dz in -1..=1i32 { if dx.abs() + dy.abs() + 3 * dz.abs() == d { places.push((ob, [dx, dy, dz])); } } } } } }
    let next = std::sync::atomic::AtomicUsize::new(0); let best = std::sync::Mutex::new(0);
    std::thread::scope(|s| { for _ in 0..2 { s.spawn(|| { let mut sim = Sim::new(); loop { let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if n >= places.len() || t0.elapsed().as_secs() > secs { break; } let (ob, off) = places[n];
        let to = |v: Vec<Pos>| v.into_iter().map(|p| add(orient(ob, p), off)).collect::<Vec<_>>(); let red = to(body(&ch[1], true)); let ga = body(&ch[0], false); let gb = to(body(&ch[1], false)); let mut pool = ga.clone(); for &p in &gb { if !pool.contains(&p) { pool.push(p); } } pool.retain(|p| !red.contains(p));
        let mut j = Joint { ob, off, first: vec![], body: vec![([500, 0, 0], b'g')], front: native_sticky(&ch[0]).map(|s| ([0; 3], s)), back: native_sticky(&ch[1]).map(|s| ([0; 3], s)), start: (0, 0, 2) };
        let Some(c) = build(&ch[0], &ch[1], &j, k, lo, hi) else { continue }; let used: std::collections::HashSet<Pos> = c.iter().map(|c| c.at).collect(); if red.iter().any(|p| used.contains(p)) { continue; } pool.retain(|p| !used.contains(p));
        let mut top: Vec<(usize, usize, Joint)> = vec![];
        for m in 1u32..1 << pool.len() { let g = m.count_ones() as usize; if !(4..=8).contains(&g) { continue; } let glue: Vec<Pos> = (0..pool.len()).filter(|i| m >> i & 1 == 1).map(|i| pool[i]).collect(); if !connected(&glue) || !red.iter().all(|&r| (0..6).any(|d| glue.contains(&jsim::step(r, d)))) { continue; }
            // Fillers hang on the glue and touch no other glue, piston or redstone if possible.
            let mut fill: Vec<(usize, Pos)> = vec![]; for &q in &glue { for d in [4u8, 5, 1, 0, 3, 2] { let p = jsim::step(q, d); if glue.contains(&p) || red.contains(&p) || used.contains(&p) || fill.iter().any(|f| f.1 == p) { continue; } let near = (0..6).filter(|&d| used.contains(&jsim::step(p, d))).count() * 4 + if d == 2 || d == 3 { 1 } else { 0 }; fill.push((near, p)); } } fill.sort();
            for f in 0..=4usize.min(10 - g) { if f > fill.len() { break; } j.body = glue.iter().map(|&p| (p, b'g')).chain(red.iter().map(|&p| (p, b'r'))).chain(fill.iter().take(f).map(|x| (x.1, b'f'))).collect();
                for start in [(0, 0, 2), (0, 0, 0)] { j.start = start; if let Some((s, all)) = judge(&mut sim, codes, &ch, &j, k, lo, hi, 36, 3) { if top.len() < 3 || s > top[2].0 { top.push((s, all, j.clone())); top.sort_by_key(|t| std::cmp::Reverse(t.0)); top.truncate(3); } } } } }
        let mut b = best.lock().unwrap(); for t in &top { if t.0 + 3 >= *b { *b = t.0.max(*b); println!("{} -> {} {}/{} J {}", a[0], a[1], t.0, t.1, text(&t.2)); } }
    } }); } });
    println!("{} of {} places, {:?}", next.load(std::sync::atomic::Ordering::Relaxed).min(places.len()), places.len(), t0.elapsed());
}
