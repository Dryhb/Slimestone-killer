//! Bodies of A below layer k, bodies of B from k on. The seam k-1|k takes each of its four pistons from A or from B.
use crate::{norm::*, *};
#[derive(Clone, Debug)]
pub struct Join { pub a: usize, pub b: usize, pub ob: usize, pub off: Pos, pub from_b: u8, pub k: i32, pub lo: i32, pub hi: i32, pub swap: bool }
pub const ROLES: [Role; 4] = [Role::P1, Role::P2, Role::U1, Role::U2];
fn add(a: Pos, b: Pos) -> Pos { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn step_z(l: i32) -> i32 { if l.rem_euclid(5) == 0 { -1 } else { -2 } } // from layer l to l+1
/// None if two blocks want the same place.
pub fn cells(ch: &[Norm], j: &Join) -> Option<Vec<Cellx>> {
    let (a, b) = (&ch[j.a], &ch[j.b]); let mut out: Vec<Cellx> = vec![]; let mut used = std::collections::HashSet::new();
    let pa = a.rel(0, 0, 0); assert_eq!(pa, [0, 0, 0]);
    let base_a = |l: i32| -> Pos { let p = a.anchor.pos(a.side, l + a.short); let q = a.anchor.pos(a.side, j.k - 1 + a.short); [p[0] - q[0], p[1] - q[1], p[2] - q[2]] };
    let _ = base_a; let origin_b = [j.off[0], j.off[1], step_z(j.k - 1) + j.off[2]];
    let mut put = |c: Cellx| -> bool { let fresh = used.insert(c.at); if fresh { out.push(c); } fresh };
    for (second, ch, lo, hi) in [(false, a, j.lo, j.k), (true, b, j.k, j.hi)] {
        for l in lo - 1..hi { for i in 0..ch.items.len() {
            let body = ch.is_body(i); let role = ch.items[i].role;
            if body && l < lo { continue; }
            // Seams l|l+1: A has those below k-1, B those from k on; the joint seam is chosen by role.
            if !body { if l < j.lo { continue; } if l == j.k - 1 { let bit = ROLES.iter().position(|&r| r == role).unwrap(); if (j.from_b >> bit & 1 == 1) != second { continue; } } else if l < lo || (!second && l >= j.k) || (second && l < j.k) { continue; } }
            let at = if second { add(orient(j.ob, ch.rel(i, l, j.k)), origin_b) } else { ch.rel(i, l, j.k - 1) };
            let anchor = i == 0;
            if !put(Cellx { at, block: ch.block(i, l, second && j.swap), l, item: i, second, anchor, role }) { return None; }
        } }
    }
    Some(out)
}
/// The order of roles for a chain in the start.
pub fn orders(c: &Norm) -> Vec<Vec<Role>> { use Role::*; if c.name == "2" { vec![vec![P1, U1, P2, U2], vec![P2, P1, U1, U2]] } else { vec![vec![P1, U2, P2, U1], vec![P2, U2, U1, P1], vec![U2, P2, P1, U1]] } }
pub fn kicks(ch: &[Norm], j: &Join, cells: &[Cellx], oa: &[Role], ob: &[Role], mode: usize) -> Vec<Pos> {
    let one = |second: bool, role: Role| -> Vec<Pos> { let c = &ch[if second { j.b } else { j.a }]; let Some((_, r)) = c.kicks.iter().find(|&&(i, _)| c.items[i].role == role) else { return vec![] }; cells.iter().filter(|x| x.second == second && x.role == role && x.l.rem_euclid(5) == *r).map(|x| x.at).collect() };
    let mut out = vec![];
    // The passive sticky of chain 9 comes with P2.
    match mode { 0 => { for &r in oa { out.extend(one(false, r)); } for &r in ob { out.extend(one(true, r)); } } 1 => { for &r in ob { out.extend(one(true, r)); } for &r in oa { out.extend(one(false, r)); } } _ => for i in 0..4 { out.extend(one(false, oa[i])); out.extend(one(true, ob[i])); } }
    out
}
/// Moves that layer l should make before `until`: rest at slot 4 after the pushes.
pub fn expected(l: i32, lo: i32, until: i32) -> Vec<i32> { let front = 3 * (l - lo) - 9; (0..until).step_by(3).filter(|t| (t / 3 - l - 4).rem_euclid(5) != 0 && *t < front).collect() }
/// How many moves in a row are as expected, for the layers around the joint.
pub fn score(t: &[Vec<i32>], j: &Join, until: i32, reach: i32) -> (usize, usize) {
    let (mut got, mut all) = (0, 0); for l in j.k - reach..j.k + reach { let e = expected(l, j.lo, until); let m = &t[(l - j.lo) as usize]; got += e.iter().zip(m).take_while(|(a, b)| a == b).count(); all += e.len(); } (got, all)
}
