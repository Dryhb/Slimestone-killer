//! trace FILE [TICKS]: for every observer, what the pistons do after one update to it.
use diagonal::*;
use jsim::{Block, Machine, Sim, Trigger};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let base = Machine::load(&a[1]).unwrap();
    let ticks = a.get(2).map_or(40, |t| t.parse().unwrap());
    let mut sim = Sim::new();
    for &(p, b) in &base.blocks {
        if let Block::Observer { looks, .. } = b {
            println!("update observer {p:?} looking {looks}");
            for (t, s) in strokes(&mut sim, &with(&base, &[(0, Trigger::Update(p))]), 30, ticks) {
                let kind = base.blocks.iter().find(|x| x.0 == s.piston).map(|x| x.1);
                println!("  t {t:3} {:?} face {} {} moves {}  {:?}", s.piston, s.face, if s.extends { "out" } else { "in " }, s.blocks.len(), kind);
            }
        }
    }
}
