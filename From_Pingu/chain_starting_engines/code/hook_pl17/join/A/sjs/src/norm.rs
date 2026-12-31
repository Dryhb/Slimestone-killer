//! Chains in layers: a layer is a body (glue and what only rides with it), a seam l|l+1 has the pistons that ride with both.
use crate::*;
use std::collections::BTreeSet;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role { Body, P1, P2, U1, U2, Extra }
#[derive(Clone, Debug)]
pub struct Item { pub class: Class, pub d: i32, pub role: Role, pub name: String }
#[derive(Clone, Debug)]
pub struct Norm { pub name: String, pub side: i32, pub short: i32, pub items: Vec<Item>, pub anchor: Class, pub kicks: Vec<(usize, i32)> }
/// Eight turns and mirrors around the flight axis. The first number of the result is x.
pub fn orient(o: usize, p: Pos) -> Pos { let (mut x, mut y) = (p[0], p[1]); if o & 1 == 1 { x = -x; } if o & 2 == 2 { y = -y; } if o & 4 == 4 { (x, y) = (y, x); } [x, y, p[2]] }
impl Norm {
    /// Position in the chain's own frame of item i of layer (or seam) l, relative to the anchor of layer `base`.
    pub fn rel(&self, i: usize, l: i32, base: i32) -> Pos {
        let it = &self.items[i]; let p = it.class.pos(self.side, l + self.short + it.d); let a = self.anchor.pos(self.side, base + self.short);
        [p[0] - a[0], p[1] - a[1], p[2] - a[2]]
    }
    pub fn block(&self, i: usize, l: i32, swap: bool) -> Block { let it = &self.items[i]; let mut c = it.class; c.honey = true; c.block(l, swap) }
    /// Who moves what, from a run of the pure chain.
    pub fn load(n: &str) -> Norm {
        let c = Chain::load(n); let nl = 40; let mut parts = vec![];
        for (k, cl) in c.classes.iter().enumerate() { for j in 0..nl { parts.push(Part { at: cl.pos(c.side, j), block: cl.block(j, false), class: k, j }); } }
        let blocks: Vec<_> = parts.iter().map(|p| (p.at, p.block)).collect();
        let mut kicks = vec![]; for &(k, r) in &c.kicks { for j in 0..nl { if j % 5 == r { kicks.push(c.classes[k].pos(c.side, j)); } } }
        let mut sim = Sim::new(); let (hits, _) = run(&mut sim, codes(), &blocks, &kicks, 12, 80);
        let glue = c.classes.iter().position(|k| k.kind == *b"Gg").unwrap(); let short = c.classes[glue].short;
        let mut rides = vec![BTreeSet::new(); c.classes.len()]; let mut fires = vec![(0, 0); c.classes.len()];
        for h in &hits { if h.t < 20 || h.t > 50 { continue; }
            let Some(l) = h.ids.iter().find(|&&i| parts[i].class == glue).map(|&i| parts[i].j) else { continue }; if !(15..25).contains(&l) { continue; }
            assert_eq!(h.ids.len(), 12, "chain {n}"); for &i in &h.ids { rides[parts[i].class].insert(l - parts[i].j); }
            // slot after the rest of layer l: the layer rests at t = 3 (l - short) + 12 mod 15
            let slot = (h.t / 3 - (l - short) - 4).rem_euclid(5) as usize; fires[parts[h.piston].class] = (slot, 1); }
        let items = c.classes.iter().enumerate().map(|(k, cl)| {
            let piston = !matches!(&cl.kind, b"Gg" | b"Rr"); let lo = *rides[k].iter().next().unwrap(); let two = rides[k].len() > 1; assert!(rides[k].len() <= 2 && (!two || rides[k].contains(&(lo + 1))));
            assert!(piston || !two, "a block of a body moves with two");
            let role = if !piston { Role::Body } else if fires[k].1 == 0 { Role::Extra } else { match (cl.kind[1], fires[k].0) { (b'b', s) if s <= 1 => Role::P1, (b'b', _) => Role::P2, (_, s) if s <= 3 => Role::U1, _ => Role::U2 } };
            Item { class: *cl, d: -lo, role, name: format!("{}{} slot{}{}", k, cl.name(), fires[k].0, if two { "" } else { " (one body)" }) } }).collect::<Vec<_>>();
        let mut items = items;
        // Tell first from second by the slots.
        for back in [b'b', b'f'] { let mut v: Vec<usize> = (0..items.len()).filter(|&i| !matches!(items[i].role, Role::Body | Role::Extra) && items[i].class.kind[1] == back).collect(); v.sort_by_key(|&i| fires[i].0); assert_eq!(v.len(), 2); for (n, &i) in v.iter().enumerate() { items[i].role = match (back, n) { (b'b', 0) => Role::P1, (b'b', _) => Role::P2, (_, 0) => Role::U1, _ => Role::U2 }; } }
        let kicks = c.kicks.iter().map(|&(k, r)| (k, (r - short - items[k].d).rem_euclid(5))).collect();
        Norm { name: n.into(), side: c.side, short, items, anchor: c.classes[glue], kicks }
    }
    pub fn is_body(&self, i: usize) -> bool { self.items[i].role == Role::Body || self.items[i].name.contains("one body") }
}
#[derive(Clone, Copy, Debug)]
pub struct Cellx { pub at: Pos, pub block: Block, pub l: i32, pub item: usize, pub second: bool, pub anchor: bool, pub role: Role }
/// The moves of every layer: times.
pub fn table(cells: &[Cellx], hits: &[Hit], lo: i32, hi: i32) -> Vec<Vec<i32>> {
    let mut out = vec![vec![]; (hi - lo) as usize]; for h in hits { for &i in &h.ids { if cells[i].anchor { out[(cells[i].l - lo) as usize].push(h.t); } } } out
}
