//! gated4: gated2 and the third gate: in slot 1 the glue of a body touches a U piston of the seam in front, else its own U pistons fire too early.
//! gated2 A B SECONDS SEED K THREADS CAP: the seam's P pistons have B's timing, its U pistons A's; power is asked for in the slot in which each one fires.
//! gated A B SECONDS SEED: as wide, and every body drags two blocks of the body in front when it is pushed back in its rest slot (the limit then refuses).
//! as two, but the new seam's pistons only need power in the slot in which they fire.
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
/// How many of these blocks (frame of the front body) hang on the glue of the body behind, whose origin is at d.
fn held(blocks: &[Pos], glue: &[Pos], d: Pos) -> usize { blocks.iter().filter(|&&b| { let q = sub(b, d); (0..6).any(|e| glue.contains(&jsim::step(q, e))) }).count() }
/// The gate is right: two (or more) at the rest slot, none one block further.
fn gate(blocks: &[Pos], glue: &[Pos], d: Pos) -> bool { held(blocks, glue, d) >= 2 && held(blocks, glue, [d[0], d[1], d[2] - 1]) == 0 }
/// Ballast (glass) for a body so that the body behind holds two: every way.
fn gates(cells: &[(Pos, u8)], glue: &[Pos], d: Pos, bad: &HashSet<Pos>) -> Vec<Vec<(Pos, u8)>> {
    let hard: Vec<Pos> = cells.iter().filter(|c| c.1 != b'g').map(|c| c.0).collect(); let far = [d[0], d[1], d[2] - 1]; if held(&hard, glue, far) > 0 { return vec![]; } let have = held(&hard, glue, d); let room = 8 - cells.len();
    let mut spots: Vec<Pos> = cells.iter().filter(|c| c.1 == b'g').flat_map(|c| (0..6).map(move |e| jsim::step(c.0, e))).filter(|p| !cells.iter().any(|c| c.0 == *p) && !bad.contains(p) && !glue.contains(&sub(*p, d)) && !glue.contains(&sub(*p, far))).collect(); spots.sort(); spots.dedup();
    let good: Vec<Pos> = spots.iter().copied().filter(|&p| held(&[p], glue, d) == 1 && held(&[p], glue, far) == 0).collect(); let need = 2usize.saturating_sub(have); if need > room { return vec![]; }
    let mut out: Vec<Vec<(Pos, u8)>> = vec![]; let with = |e: &[(Pos, u8)]| { let mut c = cells.to_vec(); c.extend_from_slice(e); c };
    let any: Vec<(Pos, u8)> = spots.iter().filter(|&&p| held(&[p], glue, far) == 0).flat_map(|&p| [(p, b'f'), (p, b'g')]).collect();
    match (need, room) { (0, 0) => out.push(cells.to_vec()), (0, 1) => for &x in &any { out.push(with(&[x])); }, (0, _) => for (i, &x) in any.iter().enumerate() { for &y in &any[i + 1..] { if x.0 != y.0 { out.push(with(&[x, y])); } } },
        (1, 1) => for &x in &good { out.push(with(&[(x, b'f')])); }, (1, _) => for &x in &good { for &y in &any { if x != y.0 { out.push(with(&[(x, b'f'), y])); } } }, (_, _) => for (i, &x) in good.iter().enumerate() { for &y in &good[i + 1..] { out.push(with(&[(x, b'f'), (y, b'f')])); } } }
    out
}
fn row(m: u32, i: usize) -> u32 { m >> (5 * i) & 31 }
#[derive(Clone, Debug)] struct Half { cells: Vec<(Pos, u8)>, u: [Pos; 2], p: [Pos; 2], kind: usize }
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let ch = vec![Norm::load(&a[0]), Norm::load(&a[1])]; let secs: u64 = a[2].parse().unwrap(); let codes = codes(); let kk: i32 = a.get(4).map_or(17, |x| x.parse().unwrap());
    let threads: usize = a.get(5).map_or(6, |x| x.parse().unwrap()); let cap: usize = a.get(6).map_or(4, |x| x.parse().unwrap());
    let face = |d: &Duty, r: &str| d.face.iter().find(|f| f.0.starts_with(r)).unwrap().1; let fires = |d: &Duty, r: &str| d.face.iter().find(|f| f.0.starts_with(r)).unwrap().0.chars().last().unwrap() as usize - 48;
    let ((fa0, ba0), (fb0, bb0)) = (duties(&ch[0]), duties(&ch[1])); let step = |f: &Duty, b: &Duty| sub(b.at[0][1], f.at[0][0]); let (sa, sb0) = (step(&fa0, &ba0), step(&fb0, &bb0));
    let pat = |d: &Duty, i: usize, base: Pos| [0, 1, 2, 3, 4].map(|s| sub(d.at[i][s], base)); const PN: [&str; 2] = ["P1", "P2"]; const UN: [&str; 2] = ["U1", "U2"];
    let u_b = [0, 1].map(|i| pat(&ba0, 2 + i, face(&ba0, UN[i]))); let u_f = [0, 1].map(|i| pat(&fa0, 2 + i, sub(face(&ba0, UN[i]), sa)));
    let p_f = [0, 1].map(|i| pat(&fb0, i, face(&fb0, PN[i]))); let p_b = [0, 1].map(|i| pat(&bb0, i, add(face(&fb0, PN[i]), sb0)));
    let slots = |d: &Duty, who: String| -> Vec<usize> { (1..5).filter(|s| d.touch.iter().any(|t| t.0 == format!("{who} s{s}"))).collect() };
    let hang_p = [0, 1].map(|i| slots(&bb0, format!("{}(+0)", PN[i]))); let hang_u = [0, 1].map(|i| slots(&fa0, format!("{}(-1)", UN[i])));
    let want = [fires(&fb0, "P1") + 1, fires(&fb0, "P2") + 1, fires(&ba0, "U1"), fires(&ba0, "U2")].map(|x| x as u32 % 5); println!("steps {sa:?} {sb0:?}; power in the front body's slots {want:?}; P hangs on the front body in {hang_p:?}, U on the back body in {hang_u:?}");
    // Every power table that a chain with B's seam has.
    let hard = |c: &Norm| -> Vec<Pos> { (0..c.items.len()).filter(|&i| c.is_body(i) && c.items[i].class.kind[0] != b'G').map(|i| c.rel(i, 0, 0)).collect() };
    let same: Vec<&str> = if ["0", "7", "9"].contains(&a[1].as_str()) { vec!["0", "7", "9"] } else { vec![&a[1]] }; let needs: Vec<u32> = same.iter().map(|n| { let c = Norm::load(n); let b = duties(&c).1; body(&c, true).iter().fold(0, |m, &r| m | power(r, &b.at)) }).collect();
    // Front halves: A's front duties in their own frame, any back.
    let (fa, _) = duties(&ch[0]); let must: Vec<Pos> = fa.face.iter().map(|x| x.1).collect(); let touch: Vec<Vec<Pos>> = fa.touch.iter().map(|t| t.1.clone()).collect();
    let mut fronts: HashMap<[Pos; 4], Vec<Half>> = HashMap::new(); let mut nf = 0; let (fa1, ba1) = duties(&ch[0]); let step_front = sub(ba1.at[0][1], fa1.at[0][0]); let red_a = hard(&ch[0]); let mut gs = bodies(&must, &touch, &fa.busy, 7); println!("gate of the pure chain {}", gate(&red_a, &body(&ch[0], false), step_front)); gs.retain(|g| gate(&red_a, g, step_front)); println!("front bodies {}", gs.len()); let near = |g: &[Pos], p: Pos| (0..6).any(|d| g.contains(&jsim::step(p, d))); gs.retain(|g| near(g, fa.at[2][1]) || near(g, fa.at[3][1])); println!("front bodies with gate 3 {}; the pure chain {}", gs.len(), { let g = body(&ch[0], false); near(&g, fa.at[2][1]) || near(&g, fa.at[3][1]) }); let mut third = 0u64;
    for g in &gs { let mut round: Vec<Pos> = g.iter().flat_map(|&p| (0..6).map(move |d| jsim::step(p, d))).filter(|p| !g.contains(p) && !fa.busy.contains(p)).collect(); round.sort(); round.dedup();
        let at = |pt: &[Pos; 5], c: Pos| pt.map(|p| add(p, c)); let free = |t: &[Pos; 5]| t.iter().all(|p| !g.contains(p) && !fa.busy.contains(p));
        let us: Vec<Vec<(Pos, [Pos; 5])>> = (0..2).map(|i| g.iter().map(|&c| (c, at(&u_b[i], c))).filter(|(_, t)| free(t)).collect()).collect();
        let hangs = |p: Pos| (0..6).any(|d| g.contains(&jsim::step(p, d))); let ps: Vec<Vec<(Pos, [Pos; 5])>> = (0..2).map(|i| { let mut v: Vec<Pos> = round.iter().map(|&q| sub(q, p_b[i][1])).collect(); v.sort(); v.dedup(); v.into_iter().map(|c| (c, at(&p_b[i], c))).filter(|(_, t)| free(t) && hang_p[i].iter().all(|&s| hangs(t[s]))).collect() }).collect();
        let mut sets: Vec<Vec<Pos>> = round.iter().map(|&r| vec![r]).collect(); for i in 0..round.len() { for j in i + 1..round.len() { sets.push(vec![round[i], round[j]]); if g.len() == 5 { for k in j + 1..round.len() { sets.push(vec![round[i], round[j], round[k]]); } } } }
        for red in &sets { if g.len() + red.len() > 8 { continue; } { let kind = 0;
            let good = |i: usize, t: &[Pos; 5]| { if t.iter().any(|p| red.contains(p)) { return false; } let mut all = [[[99; 3]; 5]; 4]; all[i] = *t; { let m = row(red.iter().fold(0, |m, &r| m | power(r, &all)), i); m >> want[i] & 1 == 1 } };
            let l: Vec<Vec<&(Pos, [Pos; 5])>> = (0..4).map(|i| if i < 2 { &ps[i] } else { &us[i - 2] }.iter().filter(|x| good(i, &x.1)).collect()).collect(); if l.iter().any(|v| v.is_empty()) { continue; }
            for p1 in &l[0] { for p2 in &l[1] { for u1 in &l[2] { for u2 in &l[3] { let v = [p1.1, p2.1, u1.1, u2.1]; if (0..4).any(|i| (0..i).any(|j| (0..5).any(|s| v[i][s] == v[j][s]))) { continue; }
                // Each redstone has to be of use.
                let o = u1.0; nf += 1; fronts.entry([sub(u2.0, o), sub(p1.0, o), sub(p2.0, o), [kind as i32, 0, 0]]).or_default().push(Half { cells: g.iter().map(|&p| (p, b'g')).chain(red.iter().map(|&p| (p, b'r'))).collect(), u: [u1.0, u2.0], p: [p1.0, p2.0], kind }); } } } } } } }
    println!("front halves {nf}, seams {}", fronts.len());
    let (_, bb) = duties(&ch[1]); let red0 = body(&ch[1], true); let _ = red0; let mut cases: Vec<(usize, Joint)> = vec![]; let mut hits = HashSet::new(); let mut nb = 0; let mut total = 0u64; let mut rng = 0x2545_F491_4F6C_DD1Du64 ^ (a[3].parse::<u64>().unwrap() * 7919);
    let (faa, baa) = duties(&ch[0]); let step_a = sub(baa.at[0][1], faa.at[0][0]);
    let (fb1, bb1) = duties(&ch[1]); let step_b0 = sub(bb1.at[0][1], fb1.at[0][0]);
    for ob in 0..2 { let to = |p: Pos| orient(ob, p); let step_b = to(step_b0); let next_b: Vec<Pos> = body(&ch[1], false).into_iter().map(to).collect(); let busy: HashSet<Pos> = bb.busy.iter().map(|&p| to(p)).collect(); let at_b = bb.at.map(|r| r.map(to)); let must: Vec<Pos> = bb.face.iter().map(|x| to(x.1)).collect(); let touch: Vec<Vec<Pos>> = bb.touch.iter().map(|t| t.1.iter().map(|&p| to(p)).collect()).collect();
        for g in bodies(&must, &touch, &busy, 7) { let mut round: Vec<Pos> = g.iter().flat_map(|&p| (0..6).map(move |d| jsim::step(p, d))).filter(|p| !g.contains(p) && !busy.contains(p)).collect(); round.sort(); round.dedup();
            let mut reds: Vec<Vec<Pos>> = vec![]; let ms: Vec<u32> = round.iter().map(|&r| power(r, &at_b)).collect(); for i in 0..round.len() { if needs.contains(&ms[i]) && ms[i] != 0 { reds.push(vec![round[i]]); } for j in i + 1..round.len() { if ms[i] != 0 && ms[j] != 0 && needs.contains(&(ms[i] | ms[j])) { reds.push(vec![round[i], round[j]]); } } }
            let at = |pt: &[Pos; 5], c: Pos| pt.map(|p| add(p, c)); let hangs = |p: Pos| (0..6).any(|d| g.contains(&jsim::step(p, d))); let free = |t: &[Pos; 5]| t.iter().all(|p| !g.contains(p) && !busy.contains(p));
            let ps: Vec<Vec<(Pos, [Pos; 5])>> = (0..2).map(|i| g.iter().map(|&c| (c, at(&p_f[i], c))).filter(|(_, t)| free(t)).collect()).collect();
            let us: Vec<Vec<(Pos, [Pos; 5])>> = (0..2).map(|i| { let mut v: Vec<Pos> = round.iter().map(|&q| sub(q, u_f[i][*hang_u[i].last().unwrap()])).collect(); v.sort(); v.dedup(); v.into_iter().map(|c| (c, at(&u_f[i], c))).filter(|(_, t)| free(t) && hang_u[i].iter().all(|&s| hangs(t[s]))).collect() }).collect();
            for red in &reds { if g.len() + red.len() > 8 { continue; } let pass_b = held(red, &next_b, [step_b[0], step_b[1], step_b[2] - 1]) == 0 && held(red, &next_b, step_b) + 8 - g.len() - red.len() >= 2; for p1 in &ps[0] { for p2 in &ps[1] { for u1 in &us[0] { for u2 in &us[1] { let v = [p1.1, p2.1, u1.1, u2.1]; if v.iter().any(|t| t.iter().any(|p| red.contains(p))) || (0..4).any(|i| (0..i).any(|j| (0..5).any(|s| v[i][s] == v[j][s]))) { continue; }
                if !near(&g, u1.1[1]) && !near(&g, u2.1[1]) { third += 1; continue; } nb += 1; for kind in 0..1 { let o = u1.0; let key = [sub(u2.0, o), sub(p1.0, o), sub(p2.0, o), [kind, 0, 0]]; let Some(fr) = fronts.get(&key) else { continue }; hits.insert(key);
                    for h in fr { // The back body's frame starts at d in the front body's frame.
                        let d = sub(h.u[0], u1.0); let fa0 = &faa; let fr0 = [sub(h.p[0], add(face(fa0, "P1"), step_a)), sub(h.p[1], add(face(fa0, "P2"), step_a)), sub(h.u[0], face(&baa, "U1")), sub(h.u[1], face(&baa, "U2"))];
                        let off = sub(d, step_a); { let hard: Vec<Pos> = h.cells.iter().filter(|c| c.1 != b'g').map(|c| c.0).collect(); let far = [d[0], d[1], d[2] - 1]; if held(&hard, &g, far) > 0 || held(&hard, &g, d) + 8 - h.cells.len() < 2 { continue; } if !pass_b { continue; } } let mut front = native_sticky(&ch[0]).map(|s| ([0; 3], s)); for i in 0..4 { front[i].0 = fr0[i]; }
                        let early = h.kind; total += 1; let _ = early; rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; let slot = if cases.len() < 400_000 { cases.push((0, Joint { ob, off, first: vec![], body: vec![], front, back: front, start: (0, 0, 2) })); cases.len() - 1 } else { let x = (rng % total) as usize; if x >= 400_000 { continue; } x };
                        cases[slot] = (h.cells.len() + g.len() + red.len(), Joint { ob, off, body: g.iter().map(|&p| (add(p, off), b'g')).chain(red.iter().map(|&p| (add(p, off), b'r'))).collect(), first: h.cells.clone(), front, back: native_sticky(&ch[1]).map(|s| ([0; 3], s)), start: (0, 0, 2) }); let _ = h.kind; } } } } } } } } }
    println!("back halves without gate 3 {third}"); println!("back halves {nb}; seams that both can serve {}; joints {total}", hits.len()); cases.sort_by_key(|c| c.0); let mut r = 88172645463325252u64; for i in (1..cases.len()).rev() { r ^= r << 13; r ^= r >> 7; r ^= r << 17; cases.swap(i, r as usize % (i + 1)); }
    let next = std::sync::atomic::AtomicUsize::new(0); let t0 = std::time::Instant::now(); let runs = std::sync::atomic::AtomicUsize::new(0);
    let mut res: Vec<(usize, usize, Joint)> = std::thread::scope(|s| { let v: Vec<_> = (0..threads).map(|_| s.spawn(|| { let mut sim = Sim::new(); let mut res = vec![]; loop { let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if i >= cases.len() || t0.elapsed().as_secs() > secs { break; } let base = &cases[i].1; let mut best = 0;
        if build(&ch[0], &ch[1], base, kk, kk - 16, kk + 10).is_none() { continue; }
        let glue2: Vec<Pos> = base.body.iter().filter(|c| c.1 == b'g').map(|c| sub(c.0, base.off)).collect(); let d = add(base.off, step_front); let sb = orient(base.ob, step_b0); let nb: Vec<Pos> = body(&ch[1], false).into_iter().map(|p| orient(base.ob, p)).collect(); let none = HashSet::new();
        let w1 = gates(&base.first, &glue2, d, &none); let own: Vec<(Pos, u8)> = base.body.iter().map(|c| (sub(c.0, base.off), c.1)).collect(); let w2: Vec<Vec<(Pos, u8)>> = gates(&own, &nb, sb, &none).into_iter().map(|v| v.into_iter().map(|c| (add(c.0, base.off), c.1)).collect()).collect(); if w1.is_empty() || w2.is_empty() { continue; }
        let total = w1.len() * w2.len(); let stride = (total / cap).max(1) | 1;
        for n in (0..total).step_by(stride) { let mut j = base.clone(); j.first = w1[n % w1.len()].clone(); j.body = w2[n / w1.len()].clone(); for v in 0..12usize { let mut j = j.clone(); j.front[2].1 = v & 1 == 1; j.front[3].1 = v & 2 == 2; j.start.2 = v / 4; runs.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if let Some((s, all)) = judge(&mut sim, codes, &ch, &j, kk, kk - 16, kk + 10, 3 * kk - 15, 3) { if s > best || s == all { best = s; res.push((s, all, j)); } } } }
    } res })).collect(); v.into_iter().flat_map(|h| h.join().unwrap()).collect() });
    // The best ones again with every ballast that fits and other starts.
    res.sort_by_key(|r| std::cmp::Reverse(r.0)); res.truncate(300); { let mut sim = Sim::new(); let t1 = std::time::Instant::now(); for x in 0..res.len() { if res[x].0 == res[x].1 { continue; } if t1.elapsed().as_secs() > secs / 4 { break; } let base = res[x].2.clone();
        for which in 0..2 { let list = if which == 0 { &base.first } else { &base.body }; for n in 0..list.len() { let mut cells: Vec<(Pos, u8)> = vec![]; for y in list.iter().filter(|y| y.1 == b'g') { for d in 0..6 { let p = jsim::step(y.0, d); if !list.iter().any(|z| z.0 == p) { cells.push((p, b'g')); cells.push((p, b'f')); cells.push((p, b'r')); } } } cells.sort(); cells.dedup();
            for c in cells { let mut l = list.clone(); if n > 0 { l[n] = c; } else { l.push(c); } let mut j = base.clone(); if which == 0 { j.first = l; } else { j.body = l; } if let Some((s, all)) = judge(&mut sim, codes, &ch, &j, kk, kk - 16, kk + 10, 3 * kk - 15, 3) { if s > res[x].0 { res[x] = (s, all, j); } } } } } } }
    res.sort_by_key(|r| std::cmp::Reverse(r.0)); println!("{} -> {} k {kk}: tried {} of {} joints, {} runs, {:?}, full {}", a[0], a[1], next.load(std::sync::atomic::Ordering::Relaxed).min(cases.len()), cases.len(), runs.load(std::sync::atomic::Ordering::Relaxed), t0.elapsed(), res.iter().filter(|r| r.0 == r.1).count());
    for r in res.iter().take(if res.first().is_some_and(|r| r.0 == r.1) { 400 } else { 60 }) { println!("{}/{} J {}", r.0, r.1, text(&r.2)); }
}
