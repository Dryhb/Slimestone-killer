//! link SECONDS THREADS K TRIES FROM TO: one body with the front of a chain X and the back of a chain Y, for all pairs of the chains in pure_1.txt and pure_2.txt.
//! pure2 MODE SECONDS THREADS: every periodic chain with two pulls and two pushes, one body shape of up to 7 glue (8 blocks in all), any step.
//! (after path) three special bodies. k-1 has A's front duties, k+1 has B's back duties, k is any shape of up to 7 glue.
//! All seams are free; the gates are checked first: power in the firing slot, grip of two in the rest slot, a side contact with a U piston in slot 1.
use sj::{csp::*, edit::native_sticky, hyb::{add, body, connected}, join::*, norm::*, *};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
type Pat = [Pos; 5]; type Key = [Pos; 3];
fn sub(a: Pos, b: Pos) -> Pos { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn near(g: &[Pos], p: Pos) -> bool { (0..6).any(|d| g.contains(&jsim::step(p, d))) }
fn at(pt: &Pat, c: Pos) -> Pat { pt.map(|p| add(p, c)) }
fn row(m: u32, i: usize) -> u32 { m >> (5 * i) & 31 }
fn face(d: &Duty, r: &str) -> Pos { d.face.iter().find(|f| f.0.starts_with(r)).unwrap().1 }
fn fires(d: &Duty, r: &str) -> usize { d.face.iter().find(|f| f.0.starts_with(r)).unwrap().0.chars().last().unwrap() as usize - 48 }
const PN: [&str; 2] = ["P1", "P2"]; const UN: [&str; 2] = ["U1", "U2"];
/// A seam whose U pistons have the timing of chain a and whose P pistons that of chain b.
#[derive(Clone, Debug)] struct Tpl { u_b: [Pat; 2], u_f: [Pat; 2], p_f: [Pat; 2], p_b: [Pat; 2], hang_p: [Vec<usize>; 2], hang_u: [Vec<usize>; 2], want: [u32; 4] }
fn tpl(a: &Norm, b: &Norm) -> Tpl { let ((fa, ba), (fb, bb)) = (duties(a), duties(b)); let step = |f: &Duty, b: &Duty| sub(b.at[0][1], f.at[0][0]); let (sa, sb) = (step(&fa, &ba), step(&fb, &bb)); let pat = |d: &Duty, i: usize, base: Pos| [0, 1, 2, 3, 4].map(|s| sub(d.at[i][s], base));
    let slots = |d: &Duty, who: String| -> Vec<usize> { (1..5).filter(|s| d.touch.iter().any(|t| t.0 == format!("{who} s{s}"))).collect() };
    Tpl { u_b: [0, 1].map(|i| pat(&ba, 2 + i, face(&ba, UN[i]))), u_f: [0, 1].map(|i| pat(&fa, 2 + i, sub(face(&ba, UN[i]), sa))), p_f: [0, 1].map(|i| pat(&fb, i, face(&fb, PN[i]))), p_b: [0, 1].map(|i| pat(&bb, i, add(face(&fb, PN[i]), sb))),
        hang_p: [0, 1].map(|i| slots(&bb, format!("{}(+0)", PN[i]))), hang_u: [0, 1].map(|i| slots(&fa, format!("{}(-1)", UN[i]))), want: [fires(&fb, "P1") + 1, fires(&fb, "P2") + 1, fires(&ba, "U1"), fires(&ba, "U2")].map(|x| x as u32 % 5) } }
/// Four places in the order P1 P2 U1 U2; the glue cell that each one moves.
type Four = [Pos; 4];
fn key(v: &Four) -> Key { [sub(v[0], v[2]), sub(v[1], v[2]), sub(v[3], v[2])] }
fn apart(v: &[Pat]) -> bool { (0..v.len()).all(|i| (0..i).all(|j| (0..5).all(|s| v[i][s] != v[j][s]))) }
/// A seam behind body g (g is in front of it): pistons, all slots.
fn behind(t: &Tpl, v: &Four) -> [Pat; 4] { [at(&t.p_b[0], v[0]), at(&t.p_b[1], v[1]), at(&t.u_b[0], v[2]), at(&t.u_b[1], v[3])] }
fn before(t: &Tpl, v: &Four) -> [Pat; 4] { [at(&t.p_f[0], v[0]), at(&t.p_f[1], v[1]), at(&t.u_f[0], v[2]), at(&t.u_f[1], v[3])] }
fn clear(ps: &[Pat; 4], g: &[Pos], busy: &HashSet<Pos>) -> bool { ps.iter().all(|t| t.iter().all(|p| !g.contains(p) && !busy.contains(p))) }
fn hangs_behind(t: &Tpl, ps: &[Pat; 4], g: &[Pos]) -> bool { (0..2).all(|i| t.hang_p[i].iter().all(|&s| near(g, ps[i][s]))) }
fn hangs_before(t: &Tpl, ps: &[Pat; 4], g: &[Pos]) -> bool { (0..2).all(|i| t.hang_u[i].iter().all(|&s| near(g, ps[2 + i][s]))) && (near(g, ps[2][1]) || near(g, ps[3][1])) }
fn round(g: &[Pos]) -> Vec<Pos> { let mut r: Vec<Pos> = g.iter().flat_map(|&p| (0..6).map(move |d| jsim::step(p, d))).filter(|p| !g.contains(p)).collect(); r.sort(); r.dedup(); r }
/// Redstone sets (at most `most` blocks) that give every piston power in its slot.
fn reds(t: &Tpl, ps: &[Pat; 4], free: &[Pos], most: usize) -> Vec<Vec<Pos>> { let ms: Vec<(Pos, u32)> = free.iter().filter(|r| !ps.iter().any(|t| t.contains(r))).map(|&r| { let m = power(r, ps); (r, (0..4).map(|i| (row(m, i) >> t.want[i] & 1) << i).sum()) }).filter(|x| x.1 != 0).collect();
    let mut out = vec![]; for i in 0..ms.len() { if ms[i].1 == 15 { out.push(vec![ms[i].0]); } else { for j in i + 1..ms.len() { if ms[j].1 != 15 && ms[i].1 | ms[j].1 == 15 { out.push(vec![ms[i].0, ms[j].0]); } else if most > 2 && ms[j].1 != 15 { for l in j + 1..ms.len() { if ms[l].1 != 15 && ms[i].1 | ms[l].1 != 15 && ms[j].1 | ms[l].1 != 15 && ms[i].1 | ms[j].1 | ms[l].1 == 15 { out.push(vec![ms[i].0, ms[j].0, ms[l].0]); } } } } } }
    // As in every pure chain: of two P (two U) pistons one at most is touched by redstone in slots 1 and 2; the other has power only from the cell above, and so gets no update. Of the U exactly one is touched.
    let touched = |r: &[Pos], i: usize, s: usize| (0..6).any(|e| e != if i < 2 { 2 } else { 3 } && r.contains(&jsim::step(ps[i][s], e as u8))); out.retain(|r| [1, 2].iter().all(|&s| !(touched(r, 0, s) && touched(r, 1, s)) && touched(r, 2, s) != touched(r, 3, s))); out }
fn shapes(max: usize) -> Vec<Vec<Pos>> { let norm = |g: &[Pos]| { let lo = [0, 1, 2].map(|i| g.iter().map(|p| p[i]).min().unwrap()); let mut v: Vec<Pos> = g.iter().map(|&p| sub(p, lo)).collect(); v.sort(); v }; let mut last: HashSet<Vec<Pos>> = [vec![[0, 0, 0]]].into(); let mut out = vec![]; for _ in 1..max { let mut n = HashSet::new(); for g in &last { for p in round(g) { let mut h = g.clone(); h.push(p); n.insert(norm(&h)); } } out.extend(n.iter().filter(|g| g.len() > 2).cloned()); last = n; } out.sort(); out }
fn sets(must: &[Pos], touch: &[Vec<Pos>], bad: &HashSet<Pos>, max: usize) -> Vec<Vec<Pos>> { let mut out = HashSet::new(); let mut seen = HashSet::new(); let mut todo = vec![{ let mut m = must.to_vec(); m.sort(); m.dedup(); m }];
    while let Some(g) = todo.pop() { if g.len() > max || !seen.insert(g.clone()) { continue; } let mut put = |p: Pos, todo: &mut Vec<Vec<Pos>>| if !bad.contains(&p) && !g.contains(&p) && g.len() < max { let mut n = g.clone(); n.push(p); n.sort(); todo.push(n); };
        if let Some(t) = touch.iter().find(|t| !t.iter().any(|p| g.contains(p))) { for &p in t { put(p, &mut todo); } continue; } let mut part = vec![g[0]]; let mut i = 0; while i < part.len() { for d in 0..6 { let q = jsim::step(part[i], d); if g.contains(&q) && !part.contains(&q) { part.push(q); } } i += 1; }
        let whole = connected(&g); if !whole { let dist = |a: &Pos, b: &Pos| (0..3).map(|i| (a[i] - b[i]).abs()).sum::<i32>(); let n = part.iter().flat_map(|a| g.iter().filter(|p| !part.contains(p)).map(move |b| dist(a, b))).min().unwrap(); if g.len() + n as usize - 1 > max { continue; } } for &p in &part { for d in 0..6 { put(jsim::step(p, d), &mut todo); } } if whole { out.insert(g); } } out.into_iter().collect() }
fn held(hard: &[Pos], glue: &[Pos], d: Pos) -> usize { hard.iter().filter(|&&b| near(glue, sub(b, d))).count() }
struct Rng(u64); impl Rng { fn n(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as usize % n } }
#[derive(Clone, Debug)] struct Body3 { glue: Vec<Pos>, red: Vec<Pos>, v: Four }
/// Fills a body to 8 blocks so that the glue behind (its origin at d) holds two hard blocks in the rest slot and none later.
fn fill(b: &Body3, glue: &[Pos], d: Pos, taken: &dyn Fn(Pos) -> bool, r: &mut Rng) -> Option<Vec<Pos>> { let far = [d[0], d[1], d[2] - 1]; if held(&b.red, glue, far) > 0 { return None; } let room = 8usize.checked_sub(b.glue.len() + b.red.len())?; let mut have = held(&b.red, glue, d); if have + room < 2 { return None; }
    let spots: Vec<Pos> = round(&b.glue).into_iter().filter(|p| !b.red.contains(p) && !taken(*p) && !glue.contains(&sub(*p, d)) && !glue.contains(&sub(*p, far)) && !near(glue, sub(*p, far))).collect(); let good: Vec<Pos> = spots.iter().copied().filter(|&p| near(glue, sub(p, d))).collect();
    let mut out: Vec<Pos> = vec![]; for left in (0..room).rev() { let from = if have < 2 && 2 - have > left { &good } else { &spots }; let c: Vec<Pos> = from.iter().copied().filter(|p| !out.contains(p)).collect(); if c.is_empty() { return None; } let p = c[r.n(c.len())]; if near(glue, sub(p, d)) { have += 1; } out.push(p); } (have >= 2).then_some(out) }

fn slot(l: i32) -> usize { (-l - 4).rem_euclid(5) as usize }
/// Body, seam behind it, and the step to the next body (slot 1).
#[derive(Clone, Debug)] struct Pure { b: Body3, d: Pos, fill: Vec<Pos>, sticky: [bool; 2] }

fn ints(s: &str) -> Vec<Pos> { let v: Vec<i32> = s.split(|c: char| !(c.is_ascii_digit() || c == '-')).filter(|x| !x.is_empty()).map(|x| x.parse().unwrap()).collect(); v.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect() }
#[derive(Clone, Debug)] struct Chn { w: Pure, two: bool, fam: String }
fn catalog() -> Vec<Chn> { let mut out: Vec<Chn> = vec![]; for (file, two) in [("pure_1.txt", false), ("pure_2.txt", true)] { for l in std::fs::read_to_string(file).unwrap().lines().filter(|l| l.starts_with("FULL")) { let cut = |a: &str, b: &str| -> &str { let x = l.find(a).unwrap() + a.len(); &l[x..x + l[x..].find(b).unwrap()] };
            let v = ints(cut("v: ", " }, d:")); let w = Pure { b: Body3 { glue: ints(cut("glue: ", ", red:")), red: ints(cut("red: ", ", v:")), v: [v[0], v[1], v[2], v[3]] }, d: ints(cut(" d: ", ", fill:"))[0], fill: ints(cut("fill: ", ", sticky:")), sticky: { let s = cut("sticky: [", "]"); let mut i = s.split(", ").map(|x| x == "true"); [i.next().unwrap(), i.next().unwrap()] } };
            let mut p = [w.b.v[0], w.b.v[1]]; p.sort(); let mut u = [w.b.v[2], w.b.v[3]]; u.sort(); let fam = format!("{}{:?}{:?}{:?}{:?}", if two { "II" } else { "I" }, w.d, sub(p[1], p[0]), sub(u[0], p[0]), sub(u[1], p[0])).replace(' ', ""); out.push(Chn { w, two, fam }); } } out }
/// Layers of x before k, the body h at k, layers of y after it. eh: origin of h seen from the body in front (slot 1); ey: origin of the next body seen from h; ys: origin that y's own body would have at k, seen from h.
#[derive(Clone, Debug)] struct Link { x: usize, y: usize, glue: Vec<Pos>, red: Vec<Pos>, fill: Vec<Pos>, eh: Pos, ys: Pos, sticky: [bool; 2] }
fn cells(t: &[Tpl; 2], cat: &[Chn], h: &Link, k: i32, n: i32) -> Option<Vec<Cellx>> { let mut out = vec![]; let mut org = [0; 3]; let (x, y) = (&cat[h.x], &cat[h.y]);
    for l in 0..n { let s = slot(l); let gl = if l % 2 == 0 { Block::Honey } else { Block::Slime }; let c = if l < k { x } else { y }; let (g, r, f) = if l == k { (&h.glue, &h.red, &h.fill) } else { (&c.w.b.glue, &c.w.b.red, &c.w.fill) };
        for (m, &p) in g.iter().enumerate() { out.push(Cellx { at: add(p, org), block: gl, l, item: m, second: l >= k, anchor: m == 0, role: Role::Body }); } for (m, &p) in r.iter().chain(f).enumerate() { out.push(Cellx { at: add(p, org), block: if m < r.len() { Block::Redstone } else { Block::Glass }, l, item: 200 + m, second: l >= k, anchor: false, role: Role::Body }); }
        let o = if l == k { add(org, h.ys) } else { org }; let ps = behind(&t[c.two as usize], &c.w.b.v); for i in 0..4 { out.push(Cellx { at: add(ps[i][s], o), block: Block::Piston { sticky: i < 2 || if l == k { h.sticky[i - 2] } else { c.w.sticky[i - 2] }, face: if i < 2 { 2 } else { 3 }, extended: false }, l, item: 300 + i, second: l >= k, anchor: false, role: ROLES[i] }); }
        org = if l == k - 1 { add(org, h.eh) } else { add(o, c.w.d) }; if s != 1 { org[2] -= 1; } }
    let mut used = HashSet::with_capacity(out.len()); out.iter().all(|c| used.insert(c.at)).then_some(out) }
fn start(c: &[Cellx], two: [bool; 2]) -> Vec<Pos> { let mut v: Vec<(usize, Pos)> = c.iter().filter_map(|x| { let i = ROLES.iter().position(|&r| r == x.role)?; let (res, rank) = match (i, two[x.second as usize]) { (0, _) => (4, 0), (1, false) => (3, 2), (1, true) => (2, 2), (2, false) => (3, 3), (2, true) => (4, 1), (_, false) => (2, 1), _ => (2, 3) }; (x.l.rem_euclid(5) == res).then_some((rank, x.at)) }).collect(); v.sort_by_key(|x| x.0); v.into_iter().map(|x| x.1).collect() }
/// Layers k-3..k+4, until the wave of the open front end; stops at the first wrong move.
fn test(sim: &mut Sim, codes: [u8; 2], c: &[Cellx], two: [bool; 2], k: i32, until: i32) -> (usize, usize) { let m = Machine { blocks: c.iter().map(|c| (c.at, c.block)).collect(), ..Machine::default() }; if sim.start(&m, 12).is_err() { return (0, 1); } let mut at: HashMap<Pos, usize> = m.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    for p in &start(c, two) { if let Block::Piston { sticky, face, .. } = m.blocks[at[p]].1 { let _ = sim.push_event(Event { at: *p, block: codes[sticky as usize], data: [0, face] }); } } let (a, b) = (k - 3, k + 4); let ex: Vec<Vec<i32>> = (a..b).map(|l| expected(l, 0, until.min(3 * l - 9))).collect(); let all = ex.iter().map(|e| e.len()).sum(); let mut n = vec![0usize; ex.len()];
    for t in 0..until { if sim.tick().is_err() { break; } for s in sim.strokes() { let way = if s.extends { s.face } else { s.face ^ 1 }; let ids: Vec<(Pos, usize)> = s.blocks.iter().filter_map(|p| at.remove(p).map(|i| (jsim::step(*p, way), i))).collect(); for (p, i) in ids { at.insert(p, i); if c[i].anchor && (a..b).contains(&c[i].l) { let l = (c[i].l - a) as usize; if t < 3 * c[i].l - 9 { if ex[l].get(n[l]) == Some(&t) { n[l] += 1; } else { return (n.iter().sum(), all); } } } } } for l in 0..ex.len() { if ex[l].get(n[l]).is_some_and(|&x| x <= t) { return (n.iter().sum(), all); } } } (n.iter().sum(), all) }
fn main() { let a: Vec<String> = std::env::args().skip(1).collect(); let secs: u64 = a[0].parse().unwrap(); let threads: usize = a[1].parse().unwrap(); let ks: Vec<i32> = a[2].split(',').map(|x| x.parse().unwrap()).collect(); let tries: usize = a[3].parse().unwrap(); let codes = codes(); let cat = catalog(); let t = [tpl(&Norm::load("1"), &Norm::load("1")), tpl(&Norm::load("2"), &Norm::load("2"))];
    let mut fams: Vec<String> = cat.iter().map(|c| c.fam.clone()).collect(); fams.sort(); fams.dedup(); let fid = |c: usize| fams.iter().position(|f| *f == cat[c].fam).unwrap(); let reps: Vec<Vec<usize>> = (0..fams.len()).map(|f| (0..cat.len()).filter(|&c| fid(c) == f).collect()).collect(); for (i, f) in fams.iter().enumerate() { println!("family {i}: {f} bodies {}", reps[i].len()); }
    let sh = shapes(7); let (next, cand, runs) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0)); let t0 = std::time::Instant::now(); let none: HashSet<Pos> = HashSet::new(); let (t, sh, cat, reps, ks, next, cand, runs, none, fams) = (&t, &sh, &cat, &reps, &ks, &next, &cand, &runs, &none, &fams);
    let mut order: Vec<usize> = (0..sh.len()).collect(); let mut r = Rng(88172645463325252); for i in (1..order.len()).rev() { order.swap(i, r.n(i + 1)); } let order = &order;
    let res: Vec<(usize, usize, usize, usize, i32, Link)> = std::thread::scope(|s| { let v: Vec<_> = (0..threads).map(|th| s.spawn(move || { let mut r = Rng(7919 * (th as u64 + 3)); let mut sim = Sim::new(); let mut out = vec![];
        loop { let i = next.fetch_add(1, Relaxed); if i >= sh.len() || t0.elapsed().as_secs() > secs { break; } let g = &sh[order[i]]; let ring = round(g);
            // Which seams fit in front, which behind?
            let mut fr = vec![]; let mut bk = vec![]; for f in 0..fams.len() { let c = &cat[reps[f][0]]; let v = c.w.b.v; let tt = &t[c.two as usize];
                for &p1 in g { let e = sub(p1, v[0]); let u = v.map(|p| add(p, e)); if !g.contains(&u[1]) { continue; } let ps = before(tt, &u); if clear(&ps, g, none) && hangs_before(tt, &ps, g) { fr.push((f, ps, p1)); } }
                for &u1 in g { let e = sub(u1, v[2]); let u = v.map(|p| add(p, e)); if !g.contains(&u[3]) { continue; } let ps = behind(tt, &u); if !clear(&ps, g, none) || !hangs_behind(tt, &ps, g) { continue; } let rs = reds(tt, &ps, &ring, 8 - g.len()); if !rs.is_empty() { bk.push((f, ps, u1, rs)); } } }
            for (fx, fp, p1) in &fr { for (fy, bp, u1, rs) in &bk { if !fp.iter().all(|a| bp.iter().all(|c| (0..5).all(|s| a[s] != c[s]))) { continue; } for red in rs { if g.len() + red.len() > 8 || fp.iter().any(|t| t.iter().any(|p| red.contains(p))) { continue; } cand.fetch_add(1, Relaxed);
                let mut best: Option<(usize, usize, i32, Link)> = None; for n in 0..tries { let (x, y) = (reps[*fx][n % reps[*fx].len()], reps[*fy][(n / 2) % reps[*fy].len()]); // the first glue of a rep differs: use that body's own places
                    let (vx, vy) = (cat[x].w.b.v, cat[y].w.b.v); let same = |a: usize, b: usize| { let (p, q) = (cat[a].w.b.v, cat[b].w.b.v); key(&p) == key(&q) }; if !same(x, reps[*fx][0]) || !same(y, reps[*fy][0]) { continue; }
                    let eh = sub(vx[0], *p1); let ys = sub(*u1, vy[2]); let ey = add(ys, cat[y].w.d); let b = Body3 { glue: g.clone(), red: red.clone(), v: vy }; let Some(fl) = fill(&b, &cat[y].w.b.glue, ey, &|p| fp.iter().chain(bp).any(|t| t.contains(&p)), &mut r) else { continue }; let h = Link { x, y, glue: g.clone(), red: red.clone(), fill: fl, eh, ys, sticky: if n % 3 == 0 { cat[y].w.sticky } else { [n & 1 == 1, n & 2 == 2] } }; let two = [cat[x].two, cat[y].two];
                    for &k in ks { let Some(c) = cells(t, cat, &h, k, k + 9) else { continue }; runs.fetch_add(1, Relaxed); let q = test(&mut sim, codes, &c, two, k, 3 * k - 18); if best.as_ref().is_none_or(|b| q.0 * b.1 > b.0 * q.1) { best = Some((q.0, q.1, k, h.clone())); } if q.0 == q.1 { out.push((*fx, *fy, q.0, q.1, k, h.clone())); } } }
                if let Some(b) = best { out.push((*fx, *fy, b.0, b.1, b.2, b.3)); } } } } } out })).collect(); v.into_iter().flat_map(|h| h.join().unwrap()).collect() });
    println!("shapes {} of {}, candidates {}, runs {}, {:?}", next.load(Relaxed).min(sh.len()), sh.len(), cand.load(Relaxed), runs.load(Relaxed), t0.elapsed());
    let mut m: std::collections::BTreeMap<(usize, usize), (usize, usize, usize, HashSet<i32>)> = Default::default(); for r in &res { let e = m.entry((r.0, r.1)).or_default(); e.0 += 1; if e.2 == 0 || r.2 * e.2 > e.1 * r.3 { e.1 = r.2; e.2 = r.3; } if r.2 == r.3 { e.3.insert(r.4); } }
    for ((x, y), e) in &m { let mut p: Vec<_> = e.3.iter().collect(); p.sort(); println!("{x} -> {y}: {} tried, best {}/{} {}", e.0, e.1, e.2, if p.is_empty() { String::new() } else { format!("WORKS at k {p:?}") }); }
    let mut seen: HashMap<(usize, usize, i32), usize> = HashMap::new(); for r in res.iter().filter(|r| r.2 == r.3) { let e = seen.entry((r.0, r.1, r.4)).or_insert(0); *e += 1; if *e <= 3 { println!("LINK {} {} k {} {:?}", r.0, r.1, r.4, r.5); } }
}
