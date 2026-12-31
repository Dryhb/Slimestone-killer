//! What stands right in front of (or beside) the blocks that go with body k, slot by slot: this is what refuses a wrong push.
use sj::{csp::*, norm::*, *};
fn main() { for n in ["0", "7", "9", "1", "2"] { let c = Norm::load(n); let (f, b) = duties(&c); let step = [0, 1, 2].map(|i| b.at[0][1][i] - f.at[0][0][i]); println!("== chain {n}, fires {:?} {:?}", f.face, b.face);
    let me: Vec<(usize, Pos)> = (0..c.items.len()).filter(|&i| c.is_body(i)).map(|i| (i, c.rel(i, 0, 0))).collect();
    // place of the front body in the frame of body k in k's slots: near in slot 0, far after.
    for s in 0..5usize { let fz = [step[0], step[1], step[2] - if s == 0 { 0 } else { 1 }]; let mut front: Vec<(String, Pos)> = me.iter().map(|&(i, p)| (format!("body-1:{}", c.items[i].class.kind[0] as char), [0, 1, 2].map(|j| p[j] - fz[j]))).collect(); for i in 0..4 { front.push((format!("{:?}(-1)", sj::join::ROLES[i]), f.at[i][s])); }
        let mine: Vec<(String, Pos)> = me.iter().map(|&(i, p)| (format!("{}{:?}", c.items[i].class.kind[0] as char, p), p)).chain((0..4).map(|i| (format!("{:?}(+0)", sj::join::ROLES[i]), b.at[i][s]))).collect();
        let hits: Vec<String> = mine.iter().flat_map(|(a, p)| front.iter().filter(move |(_, q)| *q == [p[0], p[1], p[2] + 1]).map(move |(b, _)| format!("{a}>{b}"))).collect(); println!("  s{s}: {}", hits.join("  ")); } } }
