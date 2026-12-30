use jsim::{Block, Machine, Sim};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let m = Machine::load(&args[1]).unwrap();
    let ticks: i32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(16);
    let mut sim = Sim::new();
    let lim: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(12); sim.start(&m, lim).unwrap();
    for t in 1..=ticks {
        sim.tick().unwrap();
        let strokes = sim.strokes();
        let cells = sim.cells();
        let st = sim.ticks();
        println!("=== t={t} ===");
        for s in &strokes {
            println!("  STROKE {:?} face={} ext={} n={}", s.piston, s.face, s.extends, s.blocks.len());
        }
        for c in &cells {
            match c.block {
                Block::Observer { looks, powered } => println!("  OBS {:?} looks={} pow={} mov={:?}", c.at, looks, powered, c.moving.is_some()),
                Block::Other(code) if code & 31 == 8 => println!("  NB  {:?} pow={} mov={:?}", c.at, code >> 8 & 1, c.moving.is_some()),
                _ => {}
            }
        }
        if !st.is_empty() {
            println!("  TICKS: {:?}", st);
        }
    }
}
