//! fly [--limit N] [--ticks N] [--more N] [--trace] MACHINE.. : what becomes of machines. --trace: all blocks after every tick.
use jsim::{fate, Machine, Sim};
fn main() {
    let (mut limit, mut ticks, mut more, mut trace, mut files) = (12, 1000, 20, false, vec![]);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut number = || args.next().and_then(|n| n.parse().ok()).expect("a number");
        match arg.as_str() { "--limit" => limit = number() as usize, "--ticks" => ticks = number(), "--more" => more = number(), "--trace" => trace = true, _ => files.push(arg) }
    }
    let mut sim = Sim::new();
    for file in files {
        let machine = Machine::load(&file).unwrap_or_else(|e| panic!("{file}: {e}"));
        if !trace { println!("{file}: {:?}", fate(&mut sim, &machine, limit, ticks, more)); continue; }
        println!("{file}");
        let mut done = sim.start(&machine, limit);
        for t in 0..=ticks {
            if let Err(e) = done { println!("t {t}: {e}"); break; }
            let mut cells = sim.cells();
            cells.sort_unstable();
            println!("t {t}");
            for c in cells { println!("{} {} {} {}", c.at[0], c.at[1], c.at[2], c.block.code()); }
            done = sim.tick();
        }
    }
}
