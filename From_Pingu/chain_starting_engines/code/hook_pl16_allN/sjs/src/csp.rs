//! What a body has to do, slot by slot, read off a pure chain.
use crate::{norm::*, *};
use std::collections::{HashMap, HashSet};
/// `touch`: this piston has to hang on the glue then: one of these cells. `face`: glue has to be here, a piston moves it.
#[derive(Clone, Debug, Default)]
pub struct Duty { pub touch: Vec<(String, Vec<Pos>)>, pub face: Vec<(String, Pos)>, pub busy: HashSet<Pos>,
    /// Where each of the four pistons is at the start of each slot.
    pub at: [[Pos; 5]; 4] }
/// Duties of body k of a pure chain towards the seam in front (k-1) and the seam behind (k), in the frame of the body.
pub fn duties(c: &Norm) -> (Duty, Duty) {
    let (lo, hi, k) = (0, 40, 20); let mut cells = vec![]; for l in lo..hi { for i in 0..c.items.len() { cells.push(Cellx { at: c.rel(i, l, k), block: c.block(i, l, false), l, item: i, second: false, anchor: i == 0, role: c.items[i].role }); } }
    let codes = codes(); let mut sim = Sim::new(); let m = Machine { blocks: cells.iter().map(|c| (c.at, c.block)).collect(), ..Machine::default() }; sim.start(&m, 12).unwrap();
    let mut at: HashMap<Pos, usize> = cells.iter().enumerate().map(|(i, b)| (b.at, i)).collect(); let mut pos: Vec<Pos> = cells.iter().map(|c| c.at).collect();
    for r in crate::join::orders(c)[0].iter() { for &(i, res) in &c.kicks { if c.items[i].role == *r { for x in cells.iter().filter(|x| x.item == i && x.l.rem_euclid(5) == res) { if let Block::Piston { sticky, face, .. } = x.block { sim.push_event(Event { at: x.at, block: codes[sticky as usize], data: [0, face] }).unwrap(); } } } } }
    let me = cells.iter().position(|x| x.l == k && x.anchor).unwrap(); let (mut f, mut b) = (Duty::default(), Duty::default());
    for t in 0..45 { sim.tick().unwrap(); let slot = (t / 3 - k - 4).rem_euclid(5); let org = pos[me]; let rel = |p: Pos| [p[0] - org[0], p[1] - org[1], p[2] - org[2]];
        if t >= 30 && t % 3 == 0 { for (i, x) in cells.iter().enumerate() { if x.l == k - 1 || x.l == k { if let Some(r) = crate::join::ROLES.iter().position(|&r| r == x.role) { if x.l < k { f.at[r][slot as usize] = rel(pos[i]); } else { b.at[r][slot as usize] = rel(pos[i]); } } } if x.l != k || !c.is_body(x.item) { let r = rel(pos[i]); if x.l < k { f.busy.insert(r); } else { b.busy.insert(r); } } } }
        for s in sim.strokes() { let way = if s.extends { s.face } else { s.face ^ 1 }; let p = at.get(&s.piston).copied(); let from: Vec<(usize, Pos)> = s.blocks.iter().filter_map(|q| at.get(q).map(|&i| (i, *q))).collect();
            if t >= 30 && from.iter().any(|x| x.0 == me) { let p = p.unwrap(); let d = if cells[p].l < k { &mut f } else { &mut b }; let q = pos[p]; // the glue in line with the piston, one or two ahead
                let ahead: Vec<Pos> = (1..=2).map(|n| { let st = jsim::STEP[s.face as usize]; [q[0] + n * st[0], q[1] + n * st[1], q[2] + n * st[2]] }).collect(); let hit = ahead.iter().find(|a| from.iter().any(|x| x.1 == **a)).unwrap(); d.face.push((format!("{:?} s{slot}", cells[p].role), rel(*hit)));
                for &(i, q) in &from { if c.is_body(cells[i].item) { continue; } let d = if cells[i].l < k { &mut f } else { &mut b }; let r = rel(q); d.touch.push((format!("{:?}({:+}) s{slot}", cells[i].role, cells[i].l - k), (0..6).map(|e| jsim::step(r, e)).collect())); } }
            for (_, q) in &from { at.remove(q); } for &(i, q) in &from { let n = jsim::step(q, way); at.insert(n, i); pos[i] = n; } } }
    for d in [&mut f, &mut b] { d.touch.sort(); d.touch.dedup(); d.face.sort(); d.face.dedup(); }
    (f, b)
}

/// Which of these pistons (4 x 5 slots) a redstone block here gives power to. `back` tells which way they face.
pub fn power(r: Pos, at: &[[Pos; 5]; 4]) -> u32 {
    let mut m = 0; let near = |a: Pos, b: Pos, not: Option<Pos>| (0..6).any(|d| { let n = jsim::step(a, d); n == b && Some(n) != not });
    for (i, row) in at.iter().enumerate() { for (s, &p) in row.iter().enumerate() { let face = if i < 2 { 2 } else { 3 }; let up = jsim::step(p, 1); if near(p, r, Some(jsim::step(p, face))) || (r != p && near(up, r, Some(p))) { m |= 1 << (i * 5 + s); } } }
    m
}
