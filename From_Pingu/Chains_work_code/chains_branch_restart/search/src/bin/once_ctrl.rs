#![allow(warnings)]
//! Control for `once.rs`: write each of the 16 pure 2+2 chain families in `once`'s H format
//! and run `once`'s exact `wrong()` check (with the unused 3rd pusher of A1 parked far away at [0,40,0]).
use sj::{*, csp::*, hyb::*, norm::*, lk::*, join::*, fork::*, f5::weigh};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug)]
struct A1 { f: Vec<Pos>, g: Vec<Pos>, red: Vec<Pos>, p: [Pos; 2], u: [Pos; 3], m: usize }
#[derive(Clone, Debug)]
struct A2 { f: Vec<Pos>, g: Vec<Pos>, red: Vec<Pos>, z: usize, ys: Pos }
#[derive(Clone, Debug)]
struct H { x: usize, e: Pos, a: A1, o: Pos, b: A2 }
type C = (Cellx, u8);

fn build(t: &[Tpl; 2], cat: &[Chn], h: &H, k: i32, n: i32, lo: i32, keep_p2: bool, skip_extra_u: Option<usize>) -> Option<(Vec<C>, Vec<Pos>)> {
    let mut out: Vec<C> = vec![];
    let mut kk: Vec<(usize, Pos)> = vec![];
    let mut org = [0; 3];
    let gl = |l: i32| if l.rem_euclid(2) == 0 { Block::Honey } else { Block::Slime };
    let nxt = |o: Pos, d: Pos, l: i32| { let mut q = add(o, d); if slot(l) != 1 { q[2] -= 1; } q };
    let body = |out: &mut Vec<C>, g: &Vec<Pos>, r: &Vec<Pos>, f: &Vec<Pos>, l: i32, o: Pos, a: u8| {
        for (m, &p) in g.iter().enumerate() {
            out.push((Cellx { at: add(p, o), block: gl(l), l, item: m, second: l > k, anchor: m == 0, role: Role::Body }, a));
        }
        for (m, &p) in r.iter().chain(f).enumerate() {
            out.push((Cellx { at: add(p, o), block: if m < r.len() { Block::Redstone } else { Block::Glass }, l, item: 200 + m, second: l > k, anchor: false, role: Role::Body }, a));
        }
    };
    let mut pis = |out: &mut Vec<C>, pt: &Pat, o: Pos, i: usize, item: usize, st: bool, l: i32, a: u8, fire: usize, rank: usize| {
        let p = add(pt[slot(l)], o);
        out.push((Cellx { at: p, block: Block::Piston { sticky: i < 2 || st, face: if i < 2 { 2 } else { 3 }, extended: false }, l, item, second: l > k, anchor: false, role: ROLES[i] }, a));
        if slot(l) == fire { kk.push((rank, p)); }
    };
    let fr = |i: usize, two: bool| match (i, two) {
        (0, _) => (2, 0), (1, false) => (3, 2), (1, true) => (4, 2),
        (2, false) => (3, 3), (2, true) => (2, 1), (_, false) => (4, 1), _ => (4, 3),
    };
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
    let q = nxt(org, h.e, k);
    let l = k + 1;
    body(&mut out, &h.a.g, &h.a.red, &h.a.f, l, q, 1);
    for i in 0..2 {
        let (f, r) = fr(i, h.a.m == 1);
        pis(&mut out, &at(&t[h.a.m].p_b[i], h.a.p[i]), q, i, 300 + i, true, l, 1, f, r);
    }
    for (j, (tt, i)) in [(1, 0), (0, 0), (0, 1)].iter().enumerate() {
        if skip_extra_u == Some(j) { continue; }
        let (f, r) = fr(2 + i, *tt == 1);
        pis(&mut out, &at(&t[*tt].u_b[*i], h.a.u[j]), q, 2 + i, 302 + j, false, l, 1, f, r);
    }
    let q = nxt(q, h.o, l);
    let l = k + 2;
    body(&mut out, &h.b.g, &h.b.red, &h.b.f, l, q, 1);
    let z = &cat[h.b.z];
    let mut o = add(q, h.b.ys);
    for l in k + 2..k + 1 + n {
        if l > k + 2 { body(&mut out, &z.w.b.glue, &z.w.b.red, &z.w.fill, l, o, 1); }
        let ps = behind(&t[z.two as usize], &z.w.b.v);
        for i in 0..4 {
            let (f, r) = fr(i, z.two);
            pis(&mut out, &ps[i], o, i, 300 + i, i < 2 || z.w.sticky[i - 2], l, 1, f, r);
        }
        o = nxt(o, z.w.d, l);
    }
    let mut used = HashSet::with_capacity(out.len());
    if !out.iter().all(|c| used.insert(c.0.at)) { return None; }
    kk.sort_by_key(|x| x.0);
    Some((out, kk.into_iter().map(|x| x.1).collect()))
}

// Exact copy of `wrong()` from once.rs
fn wrong(t: &[Tpl; 2], cat: &[Chn], h: &H, k0: i32, lim: usize, keep_p2: bool, skip_extra_u: Option<usize>) -> Option<Vec<(i32, usize, usize, usize)>> {
    let mut bad = vec![];
    for k in k0..k0 + 5 {
        let (c, _) = build(t, cat, h, k, 4, k - 3, keep_p2, skip_extra_u)?;
        let m: HashMap<Pos, Block> = c.iter().map(|x| (x.0.at, x.0.block)).collect();
        let red = |r: Pos| m.get(&r) == Some(&Block::Redstone);
        for l in k..k + 3 {
            if slot(l + 1) != 0 { continue; }
            let gl: HashSet<Pos> = c.iter().filter(|x| x.0.l == l && matches!(x.0.block, Block::Slime | Block::Honey)).map(|x| x.0.at).collect();
            if c.iter().any(|x| x.0.l == l + 1 && x.0.role == Role::Body && !matches!(x.0.block, Block::Slime | Block::Honey) && (0..6).any(|d| gl.contains(&jsim::step(x.0.at, d)))) {
                return None;
            }
        }
        for (x, _) in &c {
            let Some(q) = ROLES.iter().position(|&r| r == x.role) else { continue };
            let d = x.l - k;
            if !(0..=2).contains(&d) { continue; }
            let s = slot(if q < 2 { x.l + 1 } else { x.l });
            let two = |c: usize| cat[c].two;
            let md = if d == 0 { two(h.x) } else if d == 1 { h.a.m == 1 } else { two(h.b.z) };
            let fire = |d: i32, item: usize, md: bool| -> usize { if d == 1 { item - 300 } else if item == 303 { 4 } else if md { 2 } else { 3 } };
            if q > 1 {
                let first = if d == 1 || md { 2 } else { 3 };
                if s >= first {
                    if d > 0 && s == fire(d, x.item, md) {
                        let pm = if d == 1 { two(h.x) } else { false };
                        let mut m2 = m.clone();
                        for (y, _) in &c {
                            if y.l == x.l - 1 && matches!(y.role, Role::U1 | Role::U2) && fire(d - 1, y.item, pm) == s + 1 {
                                m2.remove(&y.at);
                            }
                        }
                        let w = weigh(&m2, x.at, 3);
                        if w > lim { bad.push((d, x.item, s + 10, w)); }
                    }
                    continue;
                }
            }
            let p = x.at;
            let face = if q < 2 { 2u8 } else { 3 };
            let up = jsim::step(p, 1);
            if !((0..6u8).any(|e| e != face && red(jsim::step(p, e))) || (0..6u8).any(|e| jsim::step(up, e) != p && red(jsim::step(up, e)))) { continue; }
            let w = weigh(&m, p, face);
            if w > 0 && w <= lim { bad.push((d, x.item, s, w)); }
        }
    }
    Some(bad)
}

fn main() {
    let cat = catalog();
    let t = [tpl(&Norm::load("1"), &Norm::load("1")), tpl(&Norm::load("2"), &Norm::load("2"))];
    let mut seen = vec![];
    for (i, c) in cat.iter().enumerate() {
        if seen.contains(&c.fam) { continue; }
        seen.push(c.fam.clone());
        let d = c.w.d;
        let v = c.w.b.v;
        // Map native pushers into once's A1 slots:
        // mode 1 (false): u_b[0] is j=1 (fires slot 3), u_b[1] is j=2 (fires slot 4), skip j=0 (slot 2)
        // mode 2 (true):  u_b[0] is j=0 (fires slot 2), u_b[1] is j=2 (fires slot 4), skip j=1 (slot 3)
        let (u, skip) = if !c.two {
            ([[0, 40, 0], v[2], v[3]], Some(0))
        } else {
            ([v[2], [0, 40, 0], v[3]], Some(1))
        };
        let h = H {
            x: i, e: d,
            a: A1 { f: c.w.fill.clone(), g: c.w.b.glue.clone(), red: c.w.b.red.clone(), p: [v[0], v[1]], u, m: c.two as usize },
            o: d,
            b: A2 { f: c.w.fill.clone(), g: c.w.b.glue.clone(), red: c.w.b.red.clone(), z: i, ys: [0, 0, 0] },
        };
        let w_keep = wrong(&t, &cat, &h, 17, 12, true, skip);
        let w_nop2 = wrong(&t, &cat, &h, 17, 12, false, skip);
        println!("{} (two={}) keep_p2={:?} no_p2={:?}", c.fam, c.two, w_keep, w_nop2);
    }
}
