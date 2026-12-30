//! A hybrid body k: in front of it everything is A (seam k-1|k too), behind it everything is B (seam k|k+1 too).
//! It has B's two redstones, which power the seam behind it, and glue from A's body and B's body.
use crate::{join::*, norm::*, *};
#[derive(Clone, Debug)]
pub struct Hyb { pub ob: usize, pub off: Pos, pub glue: Vec<Pos>, pub red: Vec<Pos>, pub k: i32, pub lo: i32, pub hi: i32 }
pub fn add(a: Pos, b: Pos) -> Pos { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn body(c: &Norm, red: bool) -> Vec<Pos> { (0..c.items.len()).filter(|&i| c.is_body(i) && c.items[i].class.kind[0] == if red { b'R' } else { b'G' }).map(|i| c.rel(i, 0, 0)).collect() }
/// Everything but body k.
pub fn rest(a: &Norm, b: &Norm, h: &Hyb) -> Vec<Cellx> {
    let mut out = vec![];
    for l in h.lo..h.k { for i in 0..a.items.len() { out.push(Cellx { at: a.rel(i, l, h.k), block: a.block(i, l, false), l, item: i, second: false, anchor: i == 0, role: a.items[i].role }); } }
    for l in h.k..h.hi { for i in 0..b.items.len() { if l == h.k && b.is_body(i) { continue; } out.push(Cellx { at: add(orient(h.ob, b.rel(i, l, h.k)), h.off), block: b.block(i, l, false), l, item: i, second: true, anchor: i == 0, role: b.items[i].role }); } }
    out
}
pub fn with(rest: &[Cellx], h: &Hyb) -> Option<Vec<Cellx>> {
    let mut out = rest.to_vec(); let glue = if h.k.rem_euclid(2) == 0 { Block::Honey } else { Block::Slime };
    for (n, &g) in h.glue.iter().enumerate() { out.push(Cellx { at: g, block: glue, l: h.k, item: 100 + n, second: true, anchor: n == 0, role: Role::Body }); }
    for (n, &g) in h.red.iter().enumerate() { out.push(Cellx { at: g, block: Block::Redstone, l: h.k, item: 200 + n, second: true, anchor: false, role: Role::Body }); }
    let mut used = std::collections::HashSet::new(); out.iter().all(|c| used.insert(c.at)).then_some(out)
}
pub fn frame(h: &Hyb) -> Join { Join { a: 0, b: 1, ob: h.ob, off: h.off, from_b: 0, k: h.k, lo: h.lo, hi: h.hi, swap: false } }
pub fn trial(sim: &mut Sim, codes: [u8; 2], ch: &[Norm], h: &Hyb, c: &[Cellx], start: (usize, usize, usize), limit: usize, ticks: i32) -> (Vec<Hit>, Option<i32>) {
    let bl: Vec<_> = c.iter().map(|c| (c.at, c.block)).collect(); let ks = kicks(ch, &frame(h), c, &orders(&ch[0])[start.0], &orders(&ch[1])[start.1], start.2); run(sim, codes, &bl, &ks, limit, ticks)
}
pub fn connected(g: &[Pos]) -> bool { let mut seen = vec![g[0]]; let mut i = 0; while i < seen.len() { for d in 0..6 { let q = jsim::step(seen[i], d); if g.contains(&q) && !seen.contains(&q) { seen.push(q); } } i += 1; } seen.len() == g.len() }
