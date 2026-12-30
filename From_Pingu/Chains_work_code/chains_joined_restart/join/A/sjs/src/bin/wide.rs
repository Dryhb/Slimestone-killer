//! wide A B SECONDS SEED: as two, but the new seam's pistons only need power in the slot in which they fire.
//! body k-1 does A's front duties, body k does B's back duties, and the seam between them is any four pistons that both can serve.
use sj::{csp::*, edit::*, hyb::{add, body, connected}, join::*, norm::*, *};
use std::collections::{HashMap, HashSet};
fn sub(a: Pos, b: Pos) -> Pos { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
/// All connected sets of at most `max` cells that hold `must` and touch one cell of each list.
fn bodies(must: &[Pos], touch: &[Vec<Pos>], bad: &HashSet<Pos>, max: usize) -> Vec<Vec<Pos>> {
    let mut out = HashSet::new(); let mut seen = HashSet::new(); let mut todo = vec![{ let mut m = must.to_vec(); m.sort(); m.dedup(); m }];
    while let Some(g) = todo.pop() { if g.len() > max || !seen.insert(g.clone()) { continue; }
        let mut put = |p: Pos, todo: &mut Vec<Vec<Pos>>| if !bad.contains(&p) && !g.contains(&p) && g.len() < max { let mut n = g.clone(); n.push(p); n.sort(); todo.push(n); };
        if let Some(t) = touch.iter().find(|t| !t.iter().any(|p| g.contains(p))) { for &p in t { put(p, &mut todo); } continue; }
        let mut part = vec![g[0]]; let mut i = 0; while i < part.len() { for d in 0..6 { let q = jsim::step(part[i], d); if g.contains(&q) && !part.contains(&q) { part.push(q); } } i += 1; }
        let whole = connected(&g); if !whole { let dist = |a: &Pos, b: &Pos| (0..3).map(|i| (a[i] - b[i]).abs()).sum::<i32>(); let near = part.iter().flat_map(|a| g.iter().filter(|p| !part.contains(p)).map(move |b| dist(a, b))).min().unwrap(); if g.len() + near as usize - 1 > max { continue; } }
        for &p in &part { for d in 0..6 { put(jsim::step(p, d), &mut todo); } } if whole { out.insert(g); } }
    let mut v: Vec<_> = out.into_iter().collect(); v.sort_by_key(|g| (g.len(), g.clone())); v
}
fn row(m: u32, i: usize) -> u32 { m >> (5 * i) & 31 }
#[derive(Clone, Debug)] struct Half { cells: Vec<(Pos, u8)>, u: [Pos; 2], p: [Pos; 2], kind: usize }
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let ch = vec![Norm::load(&a[0]), Norm::load(&a[1])]; let secs: u64 = a[2].parse().unwrap(); let codes = codes();
    // The seams that we know: 0 as in the flat chains, 1 as in chain 1. Both have the same timing.
    let known: Vec<(Duty, Duty, u32)> = ["0", "1"].iter().map(|n| { let c = Norm::load(n); let (f, b) = duties(&c); let m = body(&c, true).iter().fold(0, |m, &r| m | power(r, &b.at)); (f, b, m) }).collect();
    let face = |d: &Duty, r: &str| d.face.iter().find(|f| f.0.starts_with(r)).unwrap().1;
    // Where a piston is, slot by slot, from the place of its glue: in the frame of the body in front (b) and of the body behind (f). The same in every seam.
    let (f0, b0) = (&known[0].0, &known[0].1); let step0 = sub(b0.at[0][1], f0.at[0][0]); println!("step of the flat chain {step0:?}");
    let pat = |d: &Duty, i: usize, base: Pos| [0, 1, 2, 3, 4].map(|s| sub(d.at[i][s], base));
    let (u_b, p_f) = ([pat(b0, 2, face(b0, "U1")), pat(b0, 3, face(b0, "U2"))], [pat(f0, 0, face(f0, "P1")), pat(f0, 1, face(f0, "P2"))]);
    // P in the front body's frame: from its glue plus the step; U in the back body's frame: from its glue minus the step.
    let p_b = [pat(b0, 0, add(face(f0, "P1"), step0)), pat(b0, 1, add(face(f0, "P2"), step0))]; let u_f = [pat(f0, 2, sub(face(b0, "U1"), step0)), pat(f0, 3, sub(face(b0, "U2"), step0))];
    for (n, (f, b, m)) in known.iter().enumerate() { let st = sub(b.at[0][1], f.at[0][0]); println!("seam {n} step {st:?} same patterns {} power {:05b} {:05b} {:05b} {:05b}", (0..2).all(|i| pat(b, 2 + i, face(b, ["U1", "U2"][i])) == u_b[i] && pat(f, i, face(f, ["P1", "P2"][i])) == p_f[i] && pat(b, i, add(face(f, ["P1", "P2"][i]), st)) == p_b[i] && pat(f, 2 + i, sub(face(b, ["U1", "U2"][i]), st)) == u_f[i]), row(*m, 0), row(*m, 1), row(*m, 2), row(*m, 3)); }
    // Front halves: A's front duties in their own frame, any back.
    let (fa, _) = duties(&ch[0]); let must: Vec<Pos> = fa.face.iter().map(|x| x.1).collect(); let touch: Vec<Vec<Pos>> = fa.touch.iter().map(|t| t.1.clone()).collect();
    let mut fronts: HashMap<[Pos; 4], Vec<Half>> = HashMap::new(); let mut nf = 0; let gs = bodies(&must, &touch, &fa.busy, 6); println!("front bodies {}", gs.len());
    for g in &gs { let mut round: Vec<Pos> = g.iter().flat_map(|&p| (0..6).map(move |d| jsim::step(p, d))).filter(|p| !g.contains(p) && !fa.busy.contains(p)).collect(); round.sort(); round.dedup();
        let at = |pt: &[Pos; 5], c: Pos| pt.map(|p| add(p, c)); let free = |t: &[Pos; 5]| t.iter().all(|p| !g.contains(p) && !fa.busy.contains(p));
        let us: Vec<Vec<(Pos, [Pos; 5])>> = (0..2).map(|i| g.iter().map(|&c| (c, at(&u_b[i], c))).filter(|(_, t)| free(t)).collect()).collect();
        let hangs = |p: Pos| (0..6).any(|d| g.contains(&jsim::step(p, d))); let ps: Vec<Vec<(Pos, [Pos; 5])>> = (0..2).map(|i| { let mut v: Vec<Pos> = round.iter().map(|&q| sub(q, p_b[i][1])).collect(); v.sort(); v.dedup(); v.into_iter().map(|c| (c, at(&p_b[i], c))).filter(|(_, t)| free(t) && hangs(t[1]) && (i == 0 || hangs(t[2]))).collect() }).collect();
        let mut sets: Vec<Vec<Pos>> = round.iter().map(|&r| vec![r]).collect(); for i in 0..round.len() { for j in i + 1..round.len() { sets.push(vec![round[i], round[j]]); } }
        for red in &sets { if g.len() + red.len() > 8 { continue; } { let kind = 0; let want = [1u32, 2, 3, 4];
            let good = |i: usize, t: &[Pos; 5]| { if t.iter().any(|p| red.contains(p)) { return false; } let mut all = [[[99; 3]; 5]; 4]; all[i] = *t; { let m = row(red.iter().fold(0, |m, &r| m | power(r, &all)), i); m >> want[i] & 1 == 1 } };
            let l: Vec<Vec<&(Pos, [Pos; 5])>> = (0..4).map(|i| if i < 2 { &ps[i] } else { &us[i - 2] }.iter().filter(|x| good(i, &x.1)).collect()).collect(); if l.iter().any(|v| v.is_empty()) { continue; }
            for p1 in &l[0] { for p2 in &l[1] { for u1 in &l[2] { for u2 in &l[3] { let v = [p1.1, p2.1, u1.1, u2.1]; if (0..4).any(|i| (0..i).any(|j| (0..5).any(|s| v[i][s] == v[j][s]))) { continue; }
                // Each redstone has to be of use.
                let o = u1.0; nf += 1; fronts.entry([sub(u2.0, o), sub(p1.0, o), sub(p2.0, o), [kind as i32, 0, 0]]).or_default().push(Half { cells: g.iter().map(|&p| (p, b'g')).chain(red.iter().map(|&p| (p, b'r'))).collect(), u: [u1.0, u2.0], p: [p1.0, p2.0], kind }); } } } } } } }
    println!("front halves {nf}, seams {}", fronts.len());
    let (_, bb) = duties(&ch[1]); let red0 = body(&ch[1], true); let need = red0.iter().fold(0, |m, &r| m | power(r, &bb.at)); let mut cases: Vec<(usize, Joint)> = vec![]; let mut hits = HashSet::new(); let mut nb = 0; let mut total = 0u64; let mut rng = 0x2545_F491_4F6C_DD1Du64 ^ (a[3].parse::<u64>().unwrap() * 7919);
    let da = step0; let _ = da; let (faa, baa) = duties(&ch[0]); let step_a = sub(baa.at[0][1], faa.at[0][0]);
    for ob in 0..2 { let to = |p: Pos| orient(ob, p); let busy: HashSet<Pos> = bb.busy.iter().map(|&p| to(p)).collect(); let at_b = bb.at.map(|r| r.map(to)); let must: Vec<Pos> = bb.face.iter().map(|x| to(x.1)).collect(); let touch: Vec<Vec<Pos>> = bb.touch.iter().map(|t| t.1.iter().map(|&p| to(p)).collect()).collect();
        for g in bodies(&must, &touch, &busy, 6) { let mut round: Vec<Pos> = g.iter().flat_map(|&p| (0..6).map(move |d| jsim::step(p, d))).filter(|p| !g.contains(p) && !busy.contains(p)).collect(); round.sort(); round.dedup();
            let mut reds: Vec<Vec<Pos>> = vec![]; let ms: Vec<u32> = round.iter().map(|&r| power(r, &at_b)).collect(); for i in 0..round.len() { if ms[i] == need && ms[i] != 0 { reds.push(vec![round[i]]); } for j in i + 1..round.len() { if ms[i] != 0 && ms[j] != 0 && ms[i] | ms[j] == need { reds.push(vec![round[i], round[j]]); } } }
            let at = |pt: &[Pos; 5], c: Pos| pt.map(|p| add(p, c)); let hangs = |p: Pos| (0..6).any(|d| g.contains(&jsim::step(p, d))); let free = |t: &[Pos; 5]| t.iter().all(|p| !g.contains(p) && !busy.contains(p));
            let ps: Vec<Vec<(Pos, [Pos; 5])>> = (0..2).map(|i| g.iter().map(|&c| (c, at(&p_f[i], c))).filter(|(_, t)| free(t)).collect()).collect();
            let us: Vec<Vec<(Pos, [Pos; 5])>> = (0..2).map(|i| { let mut v: Vec<Pos> = round.iter().map(|&q| sub(q, u_f[i][4])).collect(); v.sort(); v.dedup(); v.into_iter().map(|c| (c, at(&u_f[i], c))).filter(|(_, t)| free(t) && hangs(t[4]) && (i == 1 || hangs(t[3]))).collect() }).collect();
            for red in &reds { if g.len() + red.len() > 8 { continue; } for p1 in &ps[0] { for p2 in &ps[1] { for u1 in &us[0] { for u2 in &us[1] { let v = [p1.1, p2.1, u1.1, u2.1]; if v.iter().any(|t| t.iter().any(|p| red.contains(p))) || (0..4).any(|i| (0..i).any(|j| (0..5).any(|s| v[i][s] == v[j][s]))) { continue; }
                nb += 1; for kind in 0..1 { let o = u1.0; let key = [sub(u2.0, o), sub(p1.0, o), sub(p2.0, o), [kind, 0, 0]]; let Some(fr) = fronts.get(&key) else { continue }; hits.insert(key);
                    for h in fr { // The back body's frame starts at d in the front body's frame.
                        let d = sub(h.u[0], u1.0); let fa0 = &faa; let fr0 = [sub(h.p[0], add(face(fa0, "P1"), step_a)), sub(h.p[1], add(face(fa0, "P2"), step_a)), sub(h.u[0], face(&baa, "U1")), sub(h.u[1], face(&baa, "U2"))];
                        let off = sub(d, step_a); let mut front = native_sticky(&ch[0]).map(|s| ([0; 3], s)); for i in 0..4 { front[i].0 = fr0[i]; }
                        total += 1; rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; let slot = if cases.len() < 400_000 { cases.push((0, Joint { ob, off, first: vec![], body: vec![], front, back: front, start: (0, 0, 2) })); cases.len() - 1 } else { let x = (rng % total) as usize; if x >= 400_000 { continue; } x };
                        cases[slot] = (h.cells.len() + g.len() + red.len(), Joint { ob, off, body: g.iter().map(|&p| (add(p, off), b'g')).chain(red.iter().map(|&p| (add(p, off), b'r'))).collect(), first: h.cells.clone(), front, back: native_sticky(&ch[1]).map(|s| ([0; 3], s)), start: (0, 0, 2) }); let _ = h.kind; } } } } } } } } }
    println!("back halves {nb}; seams that both can serve {}; joints {total}", hits.len()); cases.sort_by_key(|c| c.0); let mut r = 88172645463325252u64; for i in (1..cases.len()).rev() { r ^= r << 13; r ^= r >> 7; r ^= r << 17; cases.swap(i, r as usize % (i + 1)); }
    let next = std::sync::atomic::AtomicUsize::new(0); let t0 = std::time::Instant::now(); let runs = std::sync::atomic::AtomicUsize::new(0);
    let mut res: Vec<(usize, usize, Joint)> = std::thread::scope(|s| { let v: Vec<_> = (0..2).map(|_| s.spawn(|| { let mut sim = Sim::new(); let mut res = vec![]; loop { let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if i >= cases.len() || t0.elapsed().as_secs() > secs { break; } let base = &cases[i].1; let mut best = 0;
        if build(&ch[0], &ch[1], base, 17, 1, 27).is_none() { continue; }
        // Ballast up to eight blocks a body.
        let ways = |b: &Vec<(Pos, u8)>| -> Vec<Vec<(Pos, u8)>> { let short = 8 - b.len().min(8); let mut fill: Vec<(Pos, u8)> = vec![]; for x in b.iter().filter(|x| x.1 == b'g') { for d in 0..6 { let p = jsim::step(x.0, d); if !b.iter().any(|y| y.0 == p) && !fill.iter().any(|y| y.0 == p) { fill.push((p, b'g')); fill.push((p, b'f')); } } }
            if short == 0 { return vec![b.clone()]; } let mut out = vec![]; if short == 1 { for &x in &fill { let mut c = b.clone(); c.push(x); out.push(c); } } else { for n in 0..60usize { let (x, y) = (fill[(n * 7 + 1) % fill.len()], fill[(n * 11 + 4) % fill.len()]); if x.0 != y.0 { let mut c = b.clone(); c.push(x); c.push(y); out.push(c); } } } out };
        let (w1, w2) = (ways(&base.first), ways(&base.body)); let cap = 8; let total = w1.len() * w2.len(); let stride = (total / cap).max(1);
        for n in (0..total).step_by(stride) { let mut j = base.clone(); j.first = w1[n % w1.len()].clone(); j.body = w2[n / w1.len()].clone(); runs.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if let Some((s, all)) = judge(&mut sim, codes, &ch, &j, 17, 1, 27, 36, 3) { if s > best || s == all { best = s; res.push((s, all, j)); } } }
    } res })).collect(); v.into_iter().flat_map(|h| h.join().unwrap()).collect() });
    // The best ones again with every ballast that fits and other starts.
    res.sort_by_key(|r| std::cmp::Reverse(r.0)); res.truncate(300); { let mut sim = Sim::new(); let t1 = std::time::Instant::now(); for x in 0..res.len() { if res[x].0 == res[x].1 { continue; } if t1.elapsed().as_secs() > secs / 4 { break; } let base = res[x].2.clone();
        for which in 0..2 { let list = if which == 0 { &base.first } else { &base.body }; for n in 0..list.len() { let mut cells: Vec<(Pos, u8)> = vec![]; for y in list.iter().filter(|y| y.1 == b'g') { for d in 0..6 { let p = jsim::step(y.0, d); if !list.iter().any(|z| z.0 == p) { cells.push((p, b'g')); cells.push((p, b'f')); cells.push((p, b'r')); } } } cells.sort(); cells.dedup();
            for c in cells { let mut l = list.clone(); if n > 0 { l[n] = c; } else { l.push(c); } let mut j = base.clone(); if which == 0 { j.first = l; } else { j.body = l; } if let Some((s, all)) = judge(&mut sim, codes, &ch, &j, 17, 1, 27, 36, 3) { if s > res[x].0 { res[x] = (s, all, j); } } } } } } }
    res.sort_by_key(|r| std::cmp::Reverse(r.0)); println!("{} -> {}: tried {} of {} joints, {} runs, {:?}, full {}", a[0], a[1], next.load(std::sync::atomic::Ordering::Relaxed).min(cases.len()), cases.len(), runs.load(std::sync::atomic::Ordering::Relaxed), t0.elapsed(), res.iter().filter(|r| r.0 == r.1).count());
    for r in res.iter().take(if res.first().is_some_and(|r| r.0 == r.1) { 40 } else { 8 }) { println!("{}/{} J {}", r.0, r.1, text(&r.2)); }
}
