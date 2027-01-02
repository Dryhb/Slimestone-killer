//! diag check [--pairs N] [--turns|--all] FILE..  : what starts it, which way it flies, with which push limits (8 to 30).
//! diag strokes FILE.. [--ticks N]          : what every piston moves, for each way of flying.
use diagonal::*;
use jsim::{Block, Machine, Sim};

fn main() {
    let mut args = std::env::args().skip(1);
    let what = args.next().unwrap_or_default();
    let mut all48 = false;
    let mut part = (0, 1);
    let (mut pairs, mut turns, mut ticks, mut files) = (None, false, 40, vec![]);
    while let Some(a) = args.next() {
        let mut number = || args.next().and_then(|n| n.parse::<i32>().ok()).expect("a number");
        match a.as_str() { "--pairs" => pairs = Some(number()), "--ticks" => ticks = number(), "--turns" => turns = true, "--all" => all48 = true, "--part" => part = (number() as usize, number() as usize), _ => files.push(a) }
    }
    let mut sim = Sim::new();
    for file in &files {
        let base = Machine::load(file).unwrap_or_else(|e| panic!("{e}"));
        let honey = count(&base, |b| b == Block::Honey);
        println!("{file}: {} blocks, {} slime, {honey} honey, {} pistons, {} observers", base.blocks.len(), count(&base, |b| b == Block::Slime),
            count(&base, |b| matches!(b, Block::Piston { .. })), count(&base, |b| matches!(b, Block::Observer { .. })));
        // The game gives update orders by direction, so a turned or mirrored machine may behave differently.
        let all = if all48 { orientations(&base).into_iter().map(|(n, m)| (format!("  {n}"), m)).collect() } else if turns { (0..8).map(|i| (format!("  turn {} mirror {}", i % 4, i / 4), base.turned(i % 4, i / 4 == 1))).collect() } else { vec![(String::new(), base.clone())] };
        for (name, machine) in all.into_iter().skip(part.0).step_by(part.1) {
            // At every limit that a machine may depend on: one that needs a push of 13 refused does not fly with 30.
            let mut found: Vec<Start> = vec![];
            for limit in [12, 13, 30] {
                for s in starts(&mut sim, &machine, limit, pairs) { if !found.iter().any(|f| f.by == s.by) { found.push(s); } }
            }
            if !name.is_empty() { println!("{name}"); }
            if found.is_empty() { println!("  no start found"); }
            for s in &found {
                match what.as_str() {
                    "check" => println!("  by {:?} in {} gt ({:.2} b/s)  PL {:?}  start {:?}", s.by, s.period,
                        20.0 * f64::from(s.by.iter().map(|v| v.abs()).sum::<i32>()) / f64::from(s.period), limits(&mut sim, &machine, s, 8, 30), s.triggers),
                    "strokes" => {
                        println!("  by {:?}  start {:?}", s.by, s.triggers);
                        let limit = limits(&mut sim, &machine, s, 12, 30).first().copied().unwrap_or(30);
                        for (t, k) in strokes(&mut sim, &with(&machine, &s.triggers), limit, ticks) {
                            println!("    t {t:3} piston {:?} face {} {} moves {}: {:?}", k.piston, k.face, if k.extends { "out" } else { "in " }, k.blocks.len(), k.blocks);
                        }
                    }
                    _ => panic!("check or strokes"),
                }
            }
        }
    }
}
