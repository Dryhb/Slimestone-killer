use jsim::{fate, Block, Fate, Machine, Pos, Sim, Trigger};

fn main() {
    let mw = Machine::load("two_way_6_7/proto23_north_west.txt").unwrap();
    let base = mw.blocks.clone();
    let occupied: std::collections::HashSet<Pos> = base.iter().map(|b| b.0).collect();
    let mut sim = Sim::new();

    // 1. Check placing a 1-tick redstone_block pulse (Trigger::Pulse) in any adjacent air cell
    let mut pulse_w = vec![];
    let mut pulse_e = vec![];
    for x in -1..=7 {
        for y in -1..=4 {
            for z in -1..=3 {
                let p = [x, y, z];
                if occupied.contains(&p) { continue; }
                let m = Machine { blocks: base.clone(), start: vec![Trigger::Pulse(p)], later: vec![] };
                match fate(&mut sim, &m, 12, 160, 3) {
                    Fate::Flies { period: 7, by: [-1, 0, 0], .. } => pulse_w.push(p),
                    Fate::Flies { period: 6, by: [1, 0, 0], .. } => pulse_e.push(p),
                    _ => {}
                }
            }
        }
    }
    println!("1gt redstone_block Pulse air cells -> 7gt West: {:?}", pulse_w);
    println!("1gt redstone_block Pulse air cells -> 6gt East: {:?}", pulse_e);

    // 2. Test flying East 6gt into an obsidian wall, waiting for quiet, then reversing West 7gt!
    // Try obsidian positions in front of East module (x=15..17)
    let obs = Block::Other(25); // obsidian
    for wall_y in 0..=3 {
        for wall_z in 0..=2 {
            let mut blocks = base.clone();
            let wall = [20, wall_y, wall_z];
            blocks.push((wall, obs));
            let m = Machine { blocks, start: vec![Trigger::Extend([3, 0, 1])], later: vec![] };
            sim.start(&m, 12).unwrap();
            let mut stopped_at = None;
            for t in 1..=200 {
                if sim.tick().is_err() { break; }
                if sim.quiet() { stopped_at = Some(t); break; }
            }
            if let Some(t) = stopped_at {
                let cells = sim.cells();
                let non_obs: Vec<(Pos, Block)> = cells.iter().filter(|c| c.at != wall).map(|c| (c.at, c.block)).collect();
                if non_obs.len() == base.len() {
                    // Check if it matches a shifted copy of base (ignoring trapdoor open/powered state or exact!)
                    let dx = non_obs.iter().map(|b| b.0[0]).min().unwrap() - base.iter().map(|b| b.0[0]).min().unwrap();
                    let shifted_ok = base.iter().all(|&(p, b)| {
                        non_obs.iter().any(|&(q, qb)| q == [p[0] + dx, p[1], p[2]] && qb == b)
                    });
                    // Even if trapdoor state differs, test reversing West from here!
                    let rev = Machine {
                        blocks: cells.iter().map(|c| (c.at, c.block)).collect(),
                        start: vec![Trigger::Extend([3 + dx, 1, 1])],
                        later: vec![],
                    };
                    let fr = fate(&mut sim, &rev, 12, 160, 3);
                    if matches!(fr, Fate::Flies { period: 7, by: [-1, 0, 0], .. }) {
                        println!("CLEAN EAST->STOP->WEST BOUNCE with obsidian at {:?}: stopped t={t}, dx=+{dx}, exact_rest={shifted_ok}, reverse={fr:?}", wall);
                    }
                }
            }
        }
    }

    // 3. Test flying West 7gt into an obsidian wall, waiting for quiet, then reversing East 6gt!
    for wall_y in 0..=3 {
        for wall_z in 0..=2 {
            let mut blocks = base.clone();
            let wall = [-15, wall_y, wall_z];
            blocks.push((wall, obs));
            let m = Machine { blocks, start: vec![Trigger::Extend([3, 1, 1])], later: vec![] };
            sim.start(&m, 12).unwrap();
            let mut stopped_at = None;
            for t in 1..=200 {
                if sim.tick().is_err() { break; }
                if sim.quiet() { stopped_at = Some(t); break; }
            }
            if let Some(t) = stopped_at {
                let cells = sim.cells();
                let non_obs: Vec<(Pos, Block)> = cells.iter().filter(|c| c.at != wall).map(|c| (c.at, c.block)).collect();
                if non_obs.len() == base.len() {
                    let dx = non_obs.iter().map(|b| b.0[0]).min().unwrap() - base.iter().map(|b| b.0[0]).min().unwrap();
                    let shifted_ok = base.iter().all(|&(p, b)| {
                        non_obs.iter().any(|&(q, qb)| q == [p[0] + dx, p[1], p[2]] && qb == b)
                    });
                    let rev = Machine {
                        blocks: cells.iter().map(|c| (c.at, c.block)).collect(),
                        start: vec![Trigger::Extend([3 + dx, 0, 1])],
                        later: vec![],
                    };
                    let fr = fate(&mut sim, &rev, 12, 160, 3);
                    if matches!(fr, Fate::Flies { period: 6, by: [1, 0, 0], .. }) {
                        println!("CLEAN WEST->STOP->EAST BOUNCE with obsidian at {:?}: stopped t={t}, dx={dx}, exact_rest={shifted_ok}, reverse={fr:?}", wall);
                    }
                }
            }
        }
    }
}
