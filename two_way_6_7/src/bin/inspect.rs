use jsim::{fate, Block, Fate, Machine, Sim, Trigger};

const DIRS: [&str; 6] = ["D", "U", "N", "S", "W", "E"];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: inspect FILE [ticks] [limit]");
        return;
    }
    let m = Machine::load(&args[1]).unwrap();
    let ticks: i32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(20);
    let limit: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(12);

    let mut sim = Sim::new();
    let f = fate(&mut sim, &m, limit, 200, 3);
    println!("{}: {:?} ({} blocks)", args[1], f, m.blocks.len());

    // Print block list grouped by y
    let mut ys: Vec<i32> = m.blocks.iter().map(|b| b.0[1]).collect();
    ys.sort();
    ys.dedup();
    let min_x = m.blocks.iter().map(|b| b.0[0]).min().unwrap_or(0);
    let max_x = m.blocks.iter().map(|b| b.0[0]).max().unwrap_or(0);
    let min_z = m.blocks.iter().map(|b| b.0[2]).min().unwrap_or(0);
    let max_z = m.blocks.iter().map(|b| b.0[2]).max().unwrap_or(0);
    println!("bounds x=[{min_x}..{max_x}] y={ys:?} z=[{min_z}..{max_z}]");
    for &y in &ys {
        println!("--- y={y} ---");
        for z in min_z..=max_z {
            let mut row = format!("z={z:2}: ");
            for x in min_x..=max_x {
                let s = match m.blocks.iter().find(|b| b.0 == [x, y, z]).map(|b| b.1) {
                    None => "  .  ".to_string(),
                    Some(Block::Slime) => "  S  ".to_string(),
                    Some(Block::Honey) => "  H  ".to_string(),
                    Some(Block::Redstone) => "  R  ".to_string(),
                    Some(Block::Glass) => "  G  ".to_string(),
                    Some(Block::Sandstone) => "  #  ".to_string(),
                    Some(Block::Terracotta(d)) => format!(" T{}  ", DIRS[d as usize]),
                    Some(Block::Observer { looks, .. }) => format!(" O{}  ", DIRS[looks as usize]),
                    Some(Block::Piston { sticky, face, extended }) => {
                        format!("{}{}{}", if sticky { "SP" } else { " P" }, DIRS[face as usize], if extended { "+" } else { " " })
                    }
                    Some(Block::Head { sticky, face }) => {
                        format!("{}H{} ", if sticky { "s" } else { " " }, DIRS[face as usize])
                    }
                    Some(b) => format!("{:?}", b),
                };
                row.push_str(&format!("{s:5}"));
            }
            println!("{row}");
        }
    }

    sim.start(&m, limit).unwrap();
    for t in 1..=ticks {
        sim.tick().unwrap();
        let strokes = sim.strokes();
        if !strokes.is_empty() {
            println!("t={t:2}:");
            for s in strokes {
                println!(
                    "  piston {:?} face={} {} moved {} blocks: {:?}",
                    s.piston,
                    DIRS[s.face as usize],
                    if s.extends { "EXT" } else { "RET" },
                    s.blocks.len(),
                    s.blocks
                );
            }
        }
    }
}
