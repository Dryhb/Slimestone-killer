//! prof SEED.. : where the time of one search candidate goes.
use diagonal::*;
use jsim::{Block, Machine, Sim, Trigger};
use std::time::{Duration, Instant};
fn main() {
    let seeds: Vec<Machine> = std::env::args().skip(1).flat_map(|f| orientations(&Machine::load(&f).unwrap()).into_iter().map(|o| o.1)).collect();
    let mut sim = Sim::new();
    let (mut copy, mut start, mut tick, mut strokes, mut quiet) = (Duration::ZERO, Duration::ZERO, Duration::ZERO, Duration::ZERO, Duration::ZERO);
    let (mut runs, mut ticks, mut moving, mut hist) = (0u64, 0u64, 0u64, [0u64; 9]);
    let all = Instant::now();
    for k in 0..4000 {
        let m = &seeds[k * 7 % seeds.len()];
        for &(p, b) in &m.blocks {
            if !matches!(b, Block::Observer { .. }) { continue; }
            let t0 = Instant::now();
            let started = with(m, &[(0, Trigger::Update(p))]);
            copy += t0.elapsed();
            let t0 = Instant::now();
            sim.start(&started, 12).unwrap();
            start += t0.elapsed();
            runs += 1;
            let (mut idle, mut n, mut t) = (0, 0, 0);
            while t < 80 {
                let t0 = Instant::now();
                let ok = sim.tick().is_ok();
                tick += t0.elapsed();
                t += 1;
                idle += 1;
                let t0 = Instant::now();
                for s in sim.strokes() { if s.blocks.len() >= 8 { n += 1; idle = 0; } }
                strokes += t0.elapsed();
                let t0 = Instant::now();
                let q = sim.quiet();
                quiet += t0.elapsed();
                if !ok || q || idle > 14 || n >= 14 { break; }
            }
            ticks += t;
            moving += u64::from(n >= 6);
            hist[(t / 10).min(8) as usize] += 1;
        }
    }
    let total = all.elapsed();
    println!("{runs} runs, {:.1} ticks each, {moving} with 6 or more big strokes; ticks per run (by tens): {hist:?}", ticks as f64 / runs as f64);
    for (name, d) in [("copy machine", copy), ("reset + place", start), ("tick", tick), ("strokes", strokes), ("quiet", quiet)] {
        println!("  {name:14} {:6.2} us/run  {:4.1} %", d.as_secs_f64() * 1e6 / runs as f64, 100.0 * d.as_secs_f64() / total.as_secs_f64());
    }
    println!("  total {:.2} us/run, one thread: {:.0} runs/s", total.as_secs_f64() * 1e6 / runs as f64, runs as f64 / total.as_secs_f64());
}
