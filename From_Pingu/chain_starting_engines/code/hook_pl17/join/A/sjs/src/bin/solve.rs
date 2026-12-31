//! solve A B MAXBODY: bodies that do A's duties in front and B's behind, with redstone that gives the same power; the engine then tries them.
use sj::{csp::*, edit::*, hyb::{add, body, connected}, join::*, norm::*, *};
use std::collections::HashSet;
struct W<'a> { touch: Vec<&'a Vec<Pos>>, red: Vec<Pos>, bad: &'a HashSet<Pos>, max: usize, out: Vec<Vec<Pos>>, seen: HashSet<Vec<Pos>> }
fn grow(w: &mut W, g: &mut Vec<Pos>) {
    let mut key = g.clone(); key.sort(); if !w.seen.insert(key) || w.out.len() > 4000 { return; }
    let open: Option<Vec<Pos>> = w.touch.iter().find(|t| !t.iter().any(|p| g.contains(p))).map(|t| (*t).clone()).or_else(|| w.red.iter().find(|&&r| !(0..6).any(|d| g.contains(&jsim::step(r, d)))).map(|&r| (0..6).map(|d| jsim::step(r, d)).collect()));
    let next: Vec<Pos> = match open { Some(v) => v, None => { if connected(g) { w.out.push(g.clone()); return; }
        let mut part = vec![g[0]]; let mut i = 0; while i < part.len() { for d in 0..6 { let q = jsim::step(part[i], d); if g.contains(&q) && !part.contains(&q) { part.push(q); } } i += 1; } let far: Vec<Pos> = g.iter().filter(|p| !part.contains(p)).copied().collect();
        let dist = |a: &Pos, b: &Pos| (0..3).map(|i| (a[i] - b[i]).abs()).sum::<i32>(); let near = part.iter().flat_map(|a| far.iter().map(move |b| dist(a, b))).min().unwrap(); if g.len() + near as usize - 1 > w.max { return; }
        part.iter().flat_map(|&p| (0..6).map(move |d| jsim::step(p, d))).collect() } };
    if g.len() >= w.max { return; } let mut next = next; next.sort(); next.dedup();
    for p in next { if g.contains(&p) || w.bad.contains(&p) || w.red.contains(&p) { continue; } g.push(p); grow(w, g); g.pop(); }
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let ch = vec![Norm::load(&a[0]), Norm::load(&a[1])]; let most: usize = a[2].parse().unwrap(); let codes = codes(); let mut sim = Sim::new();
    let (f, _) = duties(&ch[0]); let (_, b) = duties(&ch[1]); let ra = body(&ch[0], true).iter().fold(0, |m, &r| m | power(r, &f.at)); let rb = body(&ch[1], true).iter().fold(0, |m, &r| m | power(r, &b.at));
    println!("power on the front seam {ra:020b}, on the back seam {rb:020b}"); let (mut places, mut found, mut tried) = (0, 0, 0); let mut res: Vec<(usize, usize, Joint)> = vec![];
    for ob in 0..2 { for dx in -4..=4 { for dy in -5..=5 { for dz in -3..=3 { let off = [dx, dy, dz]; let to = |p: Pos| add(orient(ob, p), off);
        let at = b.at.map(|r| r.map(to)); let bad: HashSet<Pos> = f.busy.iter().copied().chain(b.busy.iter().map(|&p| to(p))).collect();
        if f.at.iter().any(|r| (0..5).any(|s| at.iter().any(|q| q[s] == r[s]))) { continue; }
        let mut face: Vec<Pos> = f.face.iter().map(|x| x.1).chain(b.face.iter().map(|x| to(x.1))).collect(); face.sort(); face.dedup(); if face.iter().any(|p| bad.contains(p)) { continue; } places += 1;
        let tb: Vec<Vec<Pos>> = b.touch.iter().map(|t| t.1.iter().map(|&p| to(p)).collect()).collect(); let touch: Vec<&Vec<Pos>> = f.touch.iter().map(|t| &t.1).chain(tb.iter()).collect();
        // Redstone that gives the same power to both seams.
        let mut cand: Vec<(Pos, u32, u32)> = vec![]; for x in -7..=7 { for y in -8..=10 { for z in -6..=6 { let p = [x, y, z]; if bad.contains(&p) || face.contains(&p) { continue; } let (m, n) = (power(p, &f.at), power(p, &at)); if m & !ra == 0 && n & !rb == 0 && n != 0 { cand.push((p, m, n)); } } } }
        let mut reds: Vec<Vec<Pos>> = vec![]; for i in 0..cand.len() { if cand[i].2 == rb { reds.push(vec![cand[i].0]); } for j in i + 1..cand.len() { if cand[i].2 | cand[j].2 == rb { reds.push(vec![cand[i].0, cand[j].0]); } } }
        for red in reds { let max = most - red.len(); if face.len() > max { continue; } let mut w = W { touch: touch.clone(), red: red.clone(), bad: &bad, max, out: vec![], seen: HashSet::new() }; let mut g = face.clone(); grow(&mut w, &mut g);
            for glue in w.out { found += 1; let ballast = most - red.len() - glue.len(); let mut fill = vec![]; for &q in &glue { for d in [4u8, 5, 1, 0, 3, 2] { let p = jsim::step(q, d); if !glue.contains(&p) && !red.contains(&p) && !bad.contains(&p) && !fill.contains(&p) { fill.push(p); } } }
                for nf in [ballast, ballast + 1] { for shift in 0..if nf == 0 { 1 } else { 3 } { if fill.len() < nf + shift { continue; } let j = Joint { ob, off, first: vec![], body: glue.iter().map(|&p| (p, b'g')).chain(red.iter().map(|&p| (p, b'r'))).chain(fill[shift..shift + nf].iter().map(|&p| (p, b'f'))).collect(), front: native_sticky(&ch[0]).map(|s| ([0; 3], s)), back: native_sticky(&ch[1]).map(|s| ([0; 3], s)), start: (0, 0, 2) };
                    for start in [(0, 0, 2), (0, 0, 0), (0, 0, 1)] { let mut j = j.clone(); j.start = start; if let Some((s, all)) = judge(&mut sim, codes, &ch, &j, 17, 1, 27, 36, 3) { tried += 1; res.push((s, all, j)); } } } } } }
    } } } }
    res.sort_by_key(|r| std::cmp::Reverse(r.0)); println!("{} -> {}, body of {most}: {places} places fit, {found} bodies, {tried} runs, full {}", a[0], a[1], res.iter().filter(|r| r.0 == r.1).count());
    for r in res.iter().take(12) { println!("{}/{} J {}", r.0, r.1, text(&r.2)); }
}
