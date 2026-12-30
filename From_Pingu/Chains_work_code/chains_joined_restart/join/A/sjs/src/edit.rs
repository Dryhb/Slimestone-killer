//! A joint that can be edited: body k, the seams k-1|k and k|k+1, and where B sits.
use crate::{hyb::add, join::*, norm::*, *};
#[derive(Clone, Debug, PartialEq)]
pub struct Joint { pub ob: usize, pub off: Pos, pub body: Vec<(Pos, u8)>, pub first: Vec<(Pos, u8)>, pub front: [(Pos, bool); 4], pub back: [(Pos, bool); 4], pub start: (usize, usize, usize) }
pub const START: [Pos; 1] = [[0, 0, 0]];
pub fn native_sticky(c: &Norm) -> [bool; 4] { let mut out = [true; 4]; for it in &c.items { if let Some(r) = ROLES.iter().position(|&r| r == it.role) { out[r] = it.class.kind[0] == b'S'; } } out }
/// All blocks, for a joint at layer k. The body has 'g' glue, 'r' redstone, 'f' filler.
pub fn build(a: &Norm, b: &Norm, j: &Joint, k: i32, lo: i32, hi: i32) -> Option<Vec<Cellx>> {
    let mut out: Vec<Cellx> = Vec::with_capacity(12 * (hi - lo) as usize); let glue = |l: i32| if l.rem_euclid(2) == 0 { Block::Honey } else { Block::Slime };
    let mut one = |c: &Norm, l: i32, second: bool| for i in 0..c.items.len() {
        if (l == k || (l == k - 1 && !j.first.is_empty())) && c.is_body(i) { continue; } let role = c.items[i].role;
        let mut at = if second { add(orient(j.ob, c.rel(i, l, k)), j.off) } else { c.rel(i, l, k) }; let mut block = c.block(i, l, false);
        if l == k - 1 || l == k { if let Some(r) = ROLES.iter().position(|&r| r == role) { let (d, s) = if second { j.back[r] } else { j.front[r] }; at = add(at, d); if let Block::Piston { sticky, .. } = &mut block { *sticky = s; } } }
        out.push(Cellx { at, block, l, item: i, second, anchor: i == 0, role });
    };
    for l in lo..k { one(a, l, false); } for l in k..hi { one(b, l, true); }
    for (n, &(p, w)) in j.body.iter().enumerate() { out.push(Cellx { at: p, block: match w { b'g' => glue(k), b'r' => Block::Redstone, _ => Block::Glass }, l: k, item: 100 + n, second: true, anchor: n == 0, role: Role::Body }); }
    let org = a.rel(0, k - 1, k); for (n, &(p, w)) in j.first.iter().enumerate() { out.push(Cellx { at: add(p, org), block: match w { b'g' => glue(k - 1), b'r' => Block::Redstone, _ => Block::Glass }, l: k - 1, item: 100 + n, second: false, anchor: n == 0, role: Role::Body }); }
    let mut used = std::collections::HashSet::with_capacity(out.len()); out.iter().all(|c| used.insert(c.at)).then_some(out)
}
pub fn frame(j: &Joint, k: i32, lo: i32, hi: i32) -> Join { Join { a: 0, b: 1, ob: j.ob, off: j.off, from_b: 0, k, lo, hi, swap: false } }
#[allow(clippy::too_many_arguments)]
pub fn play(sim: &mut Sim, codes: [u8; 2], ch: &[Norm], j: &Joint, c: &[Cellx], k: i32, lo: i32, hi: i32, limit: usize, ticks: i32) -> (Vec<Hit>, Option<i32>) {
    let bl: Vec<_> = c.iter().map(|c| (c.at, c.block)).collect(); let ks = kicks(ch, &frame(j, k, lo, hi), c, &orders(&ch[0])[j.start.0], &orders(&ch[1])[j.start.1], j.start.2); run(sim, codes, &bl, &ks, limit, ticks)
}
pub fn text(j: &Joint) -> String { format!("{} | {} {} {} | {} | {} | {} | {} {} {}", j.ob, j.off[0], j.off[1], j.off[2], j.body.iter().map(|(p, w)| format!("{}{},{},{}", *w as char, p[0], p[1], p[2])).collect::<Vec<_>>().join(" "), seam(&j.front), seam(&j.back), j.start.0, j.start.1, j.start.2) + &if j.first.is_empty() { String::new() } else { format!(" | {}", j.first.iter().map(|(p, w)| format!("{}{},{},{}", *w as char, p[0], p[1], p[2])).collect::<Vec<_>>().join(" ")) } }
fn seam(s: &[(Pos, bool); 4]) -> String { s.iter().map(|(p, s)| format!("{}{},{},{}", if *s { 's' } else { 'p' }, p[0], p[1], p[2])).collect::<Vec<_>>().join(" ") }
pub fn parse(t: &str) -> Joint {
    let f: Vec<&str> = t.split('|').map(str::trim).collect(); let n = |s: &str| -> Vec<i32> { s.split([' ', ',']).map(|x| x.parse().unwrap()).collect() };
    let items = |s: &str| -> Vec<(Pos, u8)> { s.split(' ').map(|x| { let v = n(&x[1..]); ([v[0], v[1], v[2]], x.as_bytes()[0]) }).collect() };
    let four = |s: &str| -> [(Pos, bool); 4] { let v = items(s); [0, 1, 2, 3].map(|i| (v[i].0, v[i].1 == b's')) }; let o = n(f[1]); let st = n(f[5]);
    Joint { ob: f[0].parse().unwrap(), off: [o[0], o[1], o[2]], body: items(f[2]), first: f.get(6).map_or(vec![], |x| items(x)), front: four(f[3]), back: four(f[4]), start: (st[0] as usize, st[1] as usize, st[2] as usize) }
}

/// Runs only until a layer near the joint has gone wrong (and three slots more). Gives (moves as expected, all).
#[allow(clippy::too_many_arguments)]
pub fn judge(sim: &mut Sim, codes: [u8; 2], ch: &[Norm], j: &Joint, k: i32, lo: i32, hi: i32, until: i32, reach: i32) -> Option<(usize, usize)> {
    let c = build(&ch[0], &ch[1], j, k, lo, hi)?; let blocks: Vec<_> = c.iter().map(|c| (c.at, c.block)).collect(); let ks = kicks(ch, &frame(j, k, lo, hi), &c, &orders(&ch[0])[j.start.0], &orders(&ch[1])[j.start.1], j.start.2);
    let m = Machine { blocks, ..Machine::default() }; if sim.start(&m, 12).is_err() { return None; }
    let mut at: std::collections::HashMap<Pos, usize> = m.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    for p in &ks { if let Block::Piston { sticky, face, .. } = m.blocks[at[p]].1 { let _ = sim.push_event(Event { at: *p, block: codes[sticky as usize], data: [0, face] }); } }
    let ex: Vec<Vec<i32>> = (k - reach..k + reach).map(|l| expected(l, lo, until)).collect(); let all = ex.iter().map(|e| e.len()).sum(); let mut n = vec![0usize; ex.len()]; let mut bad = vec![false; ex.len()]; let mut end = until;
    let mut t = 0; while t < end { if sim.tick().is_err() { break; }
        for s in sim.strokes() { let way = if s.extends { s.face } else { s.face ^ 1 }; let ids: Vec<(Pos, usize)> = s.blocks.iter().filter_map(|p| at.remove(p).map(|i| (jsim::step(*p, way), i))).collect();
            for (p, i) in ids { at.insert(p, i); if c[i].anchor { let l = c[i].l - k + reach; if l >= 0 && (l as usize) < ex.len() { let l = l as usize; if !bad[l] { if ex[l].get(n[l]) == Some(&t) { n[l] += 1; } else if t < 3 * (c[i].l - lo) - 9 { bad[l] = true; end = end.min(t + 10); } } } } } }
        for l in 0..ex.len() { if !bad[l] && ex[l].get(n[l]).is_some_and(|&x| x <= t) { bad[l] = true; end = end.min(t + 10); } }
        t += 1; }
    Some((n.iter().sum(), all))
}
