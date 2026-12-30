use jsim::{fate, Block, Fate, Machine, Sim, Trigger};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let west_path = &args[1];
    let east_path = &args[2];
    let mw = Machine::load(west_path).unwrap();
    let me = Machine::load(east_path).unwrap();
    assert_eq!(mw.blocks, me.blocks, "west and east must have identical resting blocks!");
    println!("Blocks: {} (identical resting configuration)", mw.blocks.len());

    let mut sim = Sim::new();

    println!("\n=== Push limit sweep ===");
    for lim in [10, 11, 12, 13, 16, 40] {
        let fw = fate(&mut sim, &mw, lim, 200, 5);
        let fe = fate(&mut sim, &me, lim, 200, 5);
        println!("PL {lim:2} | West: {fw:?} | East: {fe:?}");
    }

    println!("\n=== All 8 horizontal orientations (turns 0..4, mirror false/true) at PL12 ===");
    let mut all_ok = 0;
    for mirror in [false, true] {
        for turns in 0..4 {
            let tw = mw.turned(turns, mirror);
            let te = me.turned(turns, mirror);
            let fw = fate(&mut sim, &tw, 12, 200, 5);
            let fe = fate(&mut sim, &te, 12, 200, 5);
            let ok = matches!((fw, fe), (Fate::Flies { period: 7, by: bw, .. }, Fate::Flies { period: 6, by: be, .. }) if bw == [-be[0], -be[1], -be[2]]);
            if ok { all_ok += 1; }
            println!("turns={turns} mirror={mirror:5} | ok={ok:5} | 7gt: {fw:?} | 6gt: {fe:?}");
        }
    }
    println!("Working orientations: {all_ok}/8");

    println!("\n=== Long flight (1000 ticks) & block-conservation check at PL12 ===");
    for (name, m) in [("West (7gt)", &mw), ("East (6gt)", &me)] {
        sim.start(m, 12).unwrap();
        let mut max_moved = 0usize;
        for _ in 0..1000 {
            sim.tick().unwrap();
            for s in sim.strokes() {
                max_moved = max_moved.max(s.blocks.len());
            }
        }
        let cells = sim.cells();
        let xs: Vec<i32> = cells.iter().map(|c| c.at[0]).collect();
        let min_x = *xs.iter().min().unwrap();
        let max_x = *xs.iter().max().unwrap();
        println!("{name}: after 1000 gt -> {} cells (orig {}), x=[{min_x}..{max_x}], max stroke={max_moved}", cells.len(), m.blocks.len());
    }

    println!("\n=== Simple in-game triggers at PL12 (single update / pulse / fire / power) ===");
    let base_blocks = mw.blocks.clone();
    let mut found_w = vec![];
    let mut found_e = vec![];
    for &(p, b) in &base_blocks {
        let mut trigs = vec![Trigger::Update(p)];
        if matches!(b, Block::Observer { .. }) {
            trigs.push(Trigger::Fire(p));
        }
        if matches!(b, Block::Piston { .. }) {
            trigs.push(Trigger::Power(p, 1));
            trigs.push(Trigger::Power(p, 2));
            trigs.push(Trigger::Extend(p));
        }
        for t in trigs {
            let m = Machine { blocks: base_blocks.clone(), start: vec![t.clone()], later: vec![] };
            match fate(&mut sim, &m, 12, 160, 3) {
                Fate::Flies { period: 7, by: [-1, 0, 0], .. } => found_w.push(t),
                Fate::Flies { period: 6, by: [1, 0, 0], .. } => found_e.push(t),
                _ => {}
            }
        }
    }
    println!("7gt West triggers ({}): {:?}", found_w.len(), &found_w[..found_w.len().min(10)]);
    println!("6gt East triggers ({}): {:?}", found_e.len(), &found_e[..found_e.len().min(10)]);
}
