//! plaw: for each piston of a seam, in the frame and slots of the body in front (which has the redstone): power at the start of each slot, and right after that body has moved in that slot.
use sj::{csp::*, hyb::body, norm::*};
fn main() { for n in ["0", "7", "9", "1", "2"] { let c = Norm::load(n); let (f, b) = duties(&c); let red = body(&c, true); let st = [0, 1, 2].map(|i| b.at[0][1][i] - f.at[0][0][i]);
    let later = b.at.map(|r| r.map(|p| [p[0], p[1], p[2] - 1])); let m = |at: &[[jsim::Pos; 5]; 4]| red.iter().fold(0, |m, &r| m | power(r, at)); let (a, z) = (m(&b.at), m(&later)); println!("chain {n} step {st:?} faces front {:?} back {:?}", f.face, b.face);
    let show = |m: u32, i: usize| (0..5).map(|s| if m >> (i * 5 + s) & 1 == 1 { '1' } else { '.' }).collect::<String>();
    for i in 0..4 { println!("   {} at start of s0..s4 {}   just after the move {}", ["P1", "P2", "U1", "U2"][i], show(a, i), show(z, i)); }
    // the redstone of the body behind on this seam, in its own slots
    let fr = m(&f.at); println!("   by the body behind, its own slots: {}", (0..4).map(|i| show(fr, i)).collect::<Vec<_>>().join(" ")); } }
