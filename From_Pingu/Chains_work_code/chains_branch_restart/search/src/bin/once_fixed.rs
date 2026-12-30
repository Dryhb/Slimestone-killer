#![allow(warnings)]
//! Fixed `once` search: fixes the two verified bugs in `once.rs`'s `wrong()`
//! (adds `must` filter and matches `most` thresholds from `f5.rs`).
//! Pass `CTRL` env var to run the 16-chain pure 2+2 control and exit.
//! args: SECONDS THREADS K LIM SEED OUTDIR
use sj::{*, csp::*, hyb::*, norm::*, lk::*, join::*, fork::*, f5::weigh};
use std::collections::{HashMap, HashSet, BTreeMap};
use std::sync::{Mutex, atomic::{AtomicUsize, Ordering::Relaxed}};

#[derive(Clone, Debug)] struct A1 { f: Vec<Pos>, g: Vec<Pos>, red: Vec<Pos>, p: [Pos; 2], u: [Pos; 3], m: usize }
#[derive(Clone, Debug)] struct A2 { f: Vec<Pos>, g: Vec<Pos>, red: Vec<Pos>, z: usize, ys: Pos }
#[derive(Clone, Debug)] struct H { x: usize, e: Pos, a: A1, o: Pos, b: A2 }
type C = (Cellx, u8);

fn build(t: &[Tpl; 2], cat: &[Chn], h: &H, k: i32, n: i32, lo: i32, keep_p2: bool, skip_extra_u: Option<usize>) -> Option<(Vec<C>, Vec<Pos>)> {
    let mut out: Vec<C> = vec![]; let mut kk: Vec<(usize, Pos)> = vec![]; let mut org = [0; 3];
    let gl = |l: i32| if l.rem_euclid(2) == 0 { Block::Honey } else { Block::Slime };
    let nxt = |o: Pos, d: Pos, l: i32| { let mut q = add(o, d); if slot(l) != 1 { q[2] -= 1; } q };
    let body = |out: &mut Vec<C>, g: &Vec<Pos>, r: &Vec<Pos>, f: &Vec<Pos>, l: i32, o: Pos, a: u8| {
        for (m, &p) in g.iter().enumerate() { out.push((Cellx { at: add(p, o), block: gl(l), l, item: m, second: l > k, anchor: m == 0, role: Role::Body }, a)); }
        for (m, &p) in r.iter().chain(f).enumerate() { out.push((Cellx { at: add(p, o), block: if m < r.len() { Block::Redstone } else { Block::Glass }, l, item: 200 + m, second: l > k, anchor: false, role: Role::Body }, a)); }
    };
    let mut pis = |out: &mut Vec<C>, pt: &Pat, o: Pos, i: usize, item: usize, st: bool, l: i32, a: u8, fire: usize, rank: usize| {
        let p = add(pt[slot(l)], o);
        out.push((Cellx { at: p, block: Block::Piston { sticky: i < 2 || st, face: if i < 2 { 2 } else { 3 }, extended: false }, l, item, second: l > k, anchor: false, role: ROLES[i] }, a));
        if slot(l) == fire { kk.push((rank, p)); }
    };
    let fr = |i: usize, two: bool| match (i, two) { (0, _) => (2, 0), (1, false) => (3, 2), (1, true) => (4, 2), (2, false) => (3, 3), (2, true) => (2, 1), (_, false) => (4, 1), _ => (4, 3) };
    let x = &cat[h.x];
    for l in lo..=k {
        body(&mut out, &x.w.b.glue, &x.w.b.red, &x.w.fill, l, org, 0);
        let ps = behind(&t[x.two as usize], &x.w.b.v);
        for i in 0..4 {
            if !keep_p2 && l == k && i == 1 { continue; }
            let (f, r) = fr(i, x.two);
            pis(&mut out, &ps[i], org, i, 300 + i, i < 2 || x.w.sticky[i - 2], l, if l == k && i == 0 { 1 } else { 0 }, f, r);
        }
        if l < k { org = nxt(org, x.w.d, l); }
    }
    let q = nxt(org, h.e, k); let l = k + 1;
    body(&mut out, &h.a.g, &h.a.red, &h.a.f, l, q, 1);
    for i in 0..2 { let (f, r) = fr(i, h.a.m == 1); pis(&mut out, &at(&t[h.a.m].p_b[i], h.a.p[i]), q, i, 300 + i, true, l, 1, f, r); }
    for (j, (tt, i)) in [(1, 0), (0, 0), (0, 1)].iter().enumerate() {
        if skip_extra_u == Some(j) { continue; }
        let (f, r) = fr(2 + i, *tt == 1);
        pis(&mut out, &at(&t[*tt].u_b[*i], h.a.u[j]), q, 2 + i, 302 + j, false, l, 1, f, r);
    }
    let q = nxt(q, h.o, l); let l = k + 2;
    body(&mut out, &h.b.g, &h.b.red, &h.b.f, l, q, 1);
    let z = &cat[h.b.z]; let mut o = add(q, h.b.ys);
    for l in k + 2..k + 1 + n {
        if l > k + 2 { body(&mut out, &z.w.b.glue, &z.w.b.red, &z.w.fill, l, o, 1); }
        let ps = behind(&t[z.two as usize], &z.w.b.v);
        for i in 0..4 { let (f, r) = fr(i, z.two); pis(&mut out, &ps[i], o, i, 300 + i, i < 2 || z.w.sticky[i - 2], l, 1, f, r); }
        o = nxt(o, z.w.d, l);
    }
    let mut used = HashSet::with_capacity(out.len());
    if !out.iter().all(|c| used.insert(c.0.at)) { return None; }
    kk.sort_by_key(|x| x.0);
    Some((out, kk.into_iter().map(|x| x.1).collect()))
}

fn wrong_fixed(t: &[Tpl; 2], cat: &[Chn], h: &H, k0: i32, lim: usize, keep_p2: bool, skip_extra_u: Option<usize>) -> Option<Vec<(i32, usize, usize, usize)>> {
    let mut bad = vec![];
    for k in k0..k0 + 5 {
        let (c, _) = build(t, cat, h, k, 4, k - 3, keep_p2, skip_extra_u)?;
        let m: HashMap<Pos, Block> = c.iter().map(|x| (x.0.at, x.0.block)).collect();
        let red = |r: Pos| m.get(&r) == Some(&Block::Redstone);
        for l in k..k + 3 {
            if slot(l + 1) != 0 { continue; }
            let gl: HashSet<Pos> = c.iter().filter(|x| x.0.l == l && matches!(x.0.block, Block::Slime | Block::Honey)).map(|x| x.0.at).collect();
            if c.iter().any(|x| x.0.l == l + 1 && x.0.role == Role::Body && !matches!(x.0.block, Block::Slime | Block::Honey) && (0..6).any(|d| gl.contains(&jsim::step(x.0.at, d)))) { return None; }
        }
        for (x, _) in &c {
            let Some(q) = ROLES.iter().position(|&r| r == x.role) else { continue };
            let d = x.l - k; if !(0..=2).contains(&d) { continue; }
            let s = slot(if q < 2 { x.l + 1 } else { x.l });
            let two = |c: usize| cat[c].two;
            let md = if d == 0 { two(h.x) } else if d == 1 { h.a.m == 1 } else { two(h.b.z) };
            let (must, most) = if d == 1 && q > 1 {
                match (x.item, s) {
                    (302, 1) => (true, 0),
                    (302, 2) => (false, 13),
                    (303, 1 | 2) => (true, 0),
                    (304, 1 | 2) => (true, 0),
                    (304, 4) => (false, if two(h.b.z) { 13 } else { 12 }),
                    _ => (false, 0),
                }
            } else {
                let mu = match (md, q, s) { (_, 0..=1, 0) => true, (false, 0, 2 | 3) => true, (false, 1, 3) => true, (true, 0, 2) => true, (true, 1, 4) => true, (false, 2..=3, 1 | 2) => true, (true, 2..=3, 1) => true, (true, 3, 2) => true, _ => false };
                let mo = if d == 0 { 0 } else { match (md, q, s) { (false, 3, 4) => 12, (true, 3, 4) | (true, 2, 2) => 13, _ => 0 } };
                (mu, mo)
            };
            if !must && most == 0 { continue; }
            let p = x.at; let face = if q < 2 { 2u8 } else { 3 }; let up = jsim::step(p, 1);
            let pow = (0..6u8).any(|e| e != face && red(jsim::step(p, e))) || (0..6u8).any(|e| jsim::step(up, e) != p && red(jsim::step(up, e)));
            if most > 0 {
                if !pow { bad.push((d, x.item, s + 20, 0)); continue; }
                let w = weigh(&m, p, face);
                if w > most + lim - 12 { bad.push((d, x.item, s + 10, w)); }
                continue;
            }
            if !pow { continue; }
            let w = weigh(&m, p, face);
            if w > 0 && w <= lim { bad.push((d, x.item, s, w)); }
        }
    }
    Some(bad)
}

fn main() {
    let cat = catalog();
    let t = [tpl(&Norm::load("1"), &Norm::load("1")), tpl(&Norm::load("2"), &Norm::load("2"))];
    if std::env::var("CTRL").is_ok() {
        let mut seen = vec![]; let mut ok = 0;
        for (i, c) in cat.iter().enumerate() {
            if seen.contains(&c.fam) { continue; }
            seen.push(c.fam.clone());
            let d = c.w.d; let v = c.w.b.v;
            let (u, skip) = if !c.two { ([[0, 40, 0], v[2], v[3]], Some(0)) } else { ([v[2], [0, 40, 0], v[3]], Some(1)) };
            let h = H { x: i, e: d, a: A1 { f: c.w.fill.clone(), g: c.w.b.glue.clone(), red: c.w.b.red.clone(), p: [v[0], v[1]], u, m: c.two as usize }, o: d, b: A2 { f: c.w.fill.clone(), g: c.w.b.glue.clone(), red: c.w.b.red.clone(), z: i, ys: [0, 0, 0] } };
            let w_keep = wrong_fixed(&t, &cat, &h, 17, 12, true, skip);
            let w_nop2 = wrong_fixed(&t, &cat, &h, 17, 12, false, skip);
            if w_keep == Some(vec![]) { ok += 1; }
            println!("{} (two={}) keep_p2={:?} no_p2={:?}", c.fam, c.two, w_keep, w_nop2);
        }
        println!("CTRL keep_p2 passed {ok}/16");
        return;
    }
    let a: Vec<String> = std::env::args().skip(1).collect();
    let secs: u64 = a[0].parse().unwrap(); let th: usize = a[1].parse().unwrap(); let k: i32 = a[2].parse().unwrap(); let lim: usize = a[3].parse().unwrap(); let seed: u64 = a[4].parse().unwrap(); let t0 = std::time::Instant::now();
    let mut fams: Vec<String> = cat.iter().map(|c| c.fam.clone()).collect(); fams.sort(); fams.dedup();
    let reps: Vec<Vec<usize>> = fams.iter().map(|f| (0..cat.len()).filter(|&i| cat[i].fam == *f).collect()).collect();
    let sh = shapes(6); let none = HashSet::new();
    let mut idx: HashMap<Pos, Vec<(usize, Pos)>> = HashMap::new(); let mut lib: Vec<A2> = vec![];
    for g in &sh { let ring = round(g); for (_f, rp) in reps.iter().enumerate() { let c = &cat[rp[0]]; let tt = &t[c.two as usize]; let v = c.w.b.v; for &u1 in g { let ys = sub(u1, v[2]); let u = v.map(|p| add(p, ys)); if !g.contains(&u[3]) { continue; } let bp = behind(tt, &u); if !clear(&bp, g, &none) || !hangs_behind(tt, &bp, g) { continue; } for red in reds(tt, &bp, &ring, 7 - g.len()) { if red.len() + g.len() > 7 { continue; } let id = lib.len(); lib.push(A2 { f: vec![], g: g.clone(), red, z: rp[0], ys }); for &p in g { for &q in g { if p != q { idx.entry(sub(q, p)).or_default().push((id, p)); } } } } } } }
    println!("A2 library {} {:?}", lib.len(), t0.elapsed());
    let nx = AtomicUsize::new(0); let (n1, n2, runs) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0));
    let mut ord: Vec<usize> = (0..sh.len()).collect(); let mut r = Rng(88172645463325252 ^ seed); for i in (1..ord.len()).rev() { ord.swap(i, r.n(i + 1)); }
    let cap: usize = std::env::var("CAP").map_or(40, |x| x.parse().unwrap()); let fills = std::env::var("FILL").is_ok(); let g3: usize = std::env::var("G3").map_or(0, |x| x.parse().unwrap());
    let tst = AtomicUsize::new(0); let why = Mutex::new(BTreeMap::<Vec<(i32, usize, usize, usize)>, usize>::new()); let hist = Mutex::new(BTreeMap::<usize, usize>::new());
    let codes = codes();
    let mut res: Vec<(usize, usize, usize, H)> = std::thread::scope(|s| {
        let v: Vec<_> = (0..th).map(|w| {
            let (nx, ord, sh, t, idx, lib, cat, reps, none, n1, n2, runs, hist, tst, why) = (&nx, &ord, &sh, &t, &idx, &lib, &cat, &reps, &none, &n1, &n2, &runs, &hist, &tst, &why);
            s.spawn(move || {
                let mut r = Rng((104729 * (w as u64 + 3)) ^ seed); let mut sim = Sim::new(); let mut out: Vec<(usize, usize, usize, H)> = vec![];
                loop {
                    let i = nx.fetch_add(1, Relaxed); if i >= ord.len() || t0.elapsed().as_secs() > secs { break; }
                    let g = &sh[ord[i]]; let gs: HashSet<Pos> = g.iter().copied().collect(); let ring = round(g); let free = |p: &Pat| p.iter().all(|x| !gs.contains(x));
                    let ut = [&t[1].u_b[0], &t[0].u_b[0], &t[0].u_b[1]]; let uw = [t[1].want[2] as usize, t[0].want[2] as usize, t[0].want[3] as usize];
                    let mut us: Vec<[Pos; 3]> = vec![];
                    for &x in g { for &y in g { for &z in g { if x == y || y == z || x == z { continue; } let l = [at(ut[0], x), at(ut[1], y), at(ut[2], z)]; if l.iter().all(|p| free(p)) && apart(&l) { us.push([x, y, z]); } } } }
                    if us.is_empty() { continue; }
                    let mut fr: Vec<(usize, Pos)> = vec![];
                    for (f, rp) in reps.iter().enumerate() { let c = &cat[rp[0]]; let v = c.w.b.v; for &q in g { let e = sub(v[0], q); let u = v.map(|p| sub(p, e)); let ps = before(&t[c.two as usize], &u); if [0, 2, 3].iter().all(|&i| free(&ps[i])) && (0..2).all(|i| t[c.two as usize].hang_u[i].iter().all(|&s| near(g, ps[2 + i][s]))) { fr.push((f, e)); } } }
                    if fr.is_empty() { continue; }
                    for m in 0..2 {
                        let tt = &t[m];
                        let lane = |i: usize| { let mut c = HashSet::new(); for &q in &ring { for s in 0..5 { c.insert(sub(q, tt.p_b[i][s])); } } let mut v: Vec<Pos> = c.into_iter().filter(|&v| { let p = at(&tt.p_b[i], v); !gs.contains(&v) && free(&p) && tt.hang_p[i].iter().all(|&s| near(g, p[s])) }).collect(); v.sort(); v };
                        let pb = [lane(0), lane(1)];
                        for u in &us {
                            let ul = [at(ut[0], u[0]), at(ut[1], u[1]), at(ut[2], u[2])];
                            for &p in &pb[0] {
                                let pp = at(&tt.p_b[0], p); if ul.iter().any(|l| !apart(&[*l, pp])) { continue; }
                                for &q in &pb[1] {
                                    if p == q || !idx.contains_key(&sub(q, p)) { continue; }
                                    let pq = at(&tt.p_b[1], q); if !apart(&[pp, pq]) || ul.iter().any(|l| !apart(&[*l, pq])) { continue; }
                                    let all = [pp, pq, ul[0], ul[1], ul[2]];
                                    let ms: Vec<(Pos, u32)> = ring.iter().filter(|&&r| !all.iter().any(|l| l.contains(&r)) && r != p && r != q).map(|&r| { let mut b = 0; for (i, l) in all.iter().enumerate() { if pw(r, l, i < 2, if i < 2 { tt.want[i] as usize } else { uw[i - 2] }) { b |= 1 << i; } } (r, b) }).filter(|x| x.1 != 0).collect();
                                    let mut rs: Vec<Vec<Pos>> = vec![];
                                    for i in 0..ms.len() { if ms[i].1 == 31 { rs.push(vec![ms[i].0]); } for j in i + 1..ms.len() { if g.len() <= 5 && ms[i].1 | ms[j].1 == 31 { rs.push(vec![ms[i].0, ms[j].0]); } } }
                                    if g.len() + 1 > 7 || rs.is_empty() { continue; }
                                    n1.fetch_add(rs.len(), Relaxed);
                                    let c2: Vec<&(usize, Pos)> = idx[&sub(q, p)].iter().filter(|(id, c)| {
                                        let o = sub(p, *c); let b = &lib[*id];
                                        let uf = [&t[1].u_f[0], &t[0].u_f[0], &t[0].u_f[1]]; let hu = [&t[1].hang_u[0], &t[0].hang_u[0], &t[0].hang_u[1]];
                                        for i in 0..3 { let l = at(uf[i], sub(u[i], o)); if l.iter().any(|x| b.g.contains(x) || b.red.contains(x)) || !hu[i].iter().all(|&s| near(&b.g, l[s])) { return false; } }
                                        for i in 0..2 { let l = at(&tt.p_f[i], sub([p, q][i], o)); if l.iter().any(|x| b.g.contains(x) || b.red.contains(x)) { return false; } }
                                        true
                                    }).collect();
                                    if c2.is_empty() { continue; }
                                    for red in &rs {
                                        n2.fetch_add(c2.len(), Relaxed); let tot = c2.len() * fr.len();
                                        for zz in 0..cap.min(tot) {
                                            let w = if tot <= cap { zz } else { r.n(tot) }; let (id, c) = c2[w % c2.len()]; let f = fr[w / c2.len()];
                                            let mut b = lib[*id].clone(); let zf = reps.iter().position(|x| x[0] == b.z).unwrap(); b.z = reps[zf][r.n(reps[zf].len())];
                                            { let (c0, c1) = (&cat[reps[zf][0]], &cat[b.z]); b.ys = sub(add(b.ys, c0.w.b.v[2]), c1.w.b.v[2]); }
                                            let x = reps[f.0][r.n(reps[f.0].len())]; let e = sub(add(f.1, cat[x].w.b.v[0]), cat[reps[f.0][0]].w.b.v[0]);
                                            let mut h = H { x, e, a: A1 { f: vec![], g: g.clone(), red: red.clone(), p: [p, q], u: *u, m }, o: sub(p, *c), b };
                                            if fills { let ra = round(g); let rb = round(&h.b.g); while h.a.g.len() + h.a.red.len() + h.a.f.len() < 7 && r.n(3) > 0 { h.a.f.push(ra[r.n(ra.len())]); } while h.b.g.len() + h.b.red.len() + h.b.f.len() < 7 && r.n(3) > 0 { h.b.f.push(rb[r.n(rb.len())]); } }
                                            tst.fetch_add(1, Relaxed);
                                            let Some(bd) = wrong_fixed(t, cat, &h, k, lim, false, None) else { continue };
                                            { let mut w = why.lock().unwrap(); if w.len() < 20000 || w.contains_key(&bd) { *w.entry(bd.clone()).or_insert(0usize) += 1; } }
                                            if bd.len() > g3 { continue; }
                                            let Some((cs, kk)) = build(t, cat, &h, k, 8, 0, false, None) else { continue };
                                            runs.fetch_add(1, Relaxed);
                                            let q3 = test3k(&mut sim, codes, &cs, &kk, k, 0, 3 * k - 18, lim, true);
                                            let sc = q3.0[1] + q3.0[0].min(6);
                                            *hist.lock().unwrap().entry(q3.0[1]).or_insert(0) += 1;
                                            out.push((sc, q3.0[0], q3.0[1], h));
                                            if out.len() > 4000 { out.sort_by_key(|x| std::cmp::Reverse(x.0)); out.truncate(500); }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                out
            })
        }).collect();
        v.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    res.sort_by_key(|x| std::cmp::Reverse(x.0));
    println!("A1 shapes {} of {} A1 candidates {} pairs {} runs {} {:?}\nmoves of the arm (of 35) {:?}", nx.load(Relaxed).min(ord.len()), ord.len(), n1.load(Relaxed), n2.load(Relaxed), runs.load(Relaxed), t0.elapsed(), hist.lock().unwrap());
    println!("checked {}", tst.load(Relaxed));
    { let mut w: Vec<_> = why.lock().unwrap().clone().into_iter().collect(); w.sort_by_key(|x| (x.0.len(), std::cmp::Reverse(x.1))); for x in w.iter().take(12) { println!("why x{}: {:?}", x.1, x.0); } }
    for (i, r) in res.iter().take(40).enumerate() {
        println!("RES trunk {} arm {} {:?}", r.1, r.2, r.3);
        let (c, kk) = build(&t, &cat, &r.3, k, 8, 0, false, None).unwrap();
        let f = format!("{}/{i}", a[5]);
        std::fs::write(format!("{f}.txt"), c.iter().map(|(c, _)| format!("{} {} {} {}\n", c.at[0], c.at[1], c.at[2], sj::f5::name(&c.block))).collect::<String>()).unwrap();
        std::fs::write(format!("{f}.lab"), c.iter().map(|(c, a)| format!("{} {} {} {} {} {}\n", c.at[0], c.at[1], c.at[2], a, c.l - k, c.item)).collect::<String>()).unwrap();
        std::fs::write(format!("{f}.kicks"), kk.iter().map(|p| format!("{},{},{}\n", p[0], p[1], p[2])).collect::<String>()).unwrap();
    }
}
