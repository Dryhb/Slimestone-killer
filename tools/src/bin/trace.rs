//! LAYOUT..: the first tick at which the pistons of a layout do something else in the engine than its timing says, and what is around the ones that do.
use jsim::{Pos, Sim};
use slimestone_tools::construct::layout::Layout;
use std::collections::BTreeSet;

const CYCLES: i32 = 6;

fn main() {
    'file: for file in std::env::args().skip(1) {
        let l = Layout::read(&std::fs::read_to_string(&file).expect("a file")).expect("a layout");
        let (w, mut sim) = (&l.world, Sim::new());
        println!("== {file}: {} gt, problems {:?}", w.c, l.problems());
        for start in 0..w.c {
            l.snapshot(start).load(&mut sim, [0; 3], 12.max(l.limit())).expect("it fits");
            for t in start..start + CYCLES * w.c {
                if let Err(stop) = sim.tick() { println!("start {start} tick {t}: {stop}"); continue 'file; }
                let got: BTreeSet<(Pos, bool)> = sim.strokes().iter().map(|s| (s.piston, s.extends)).collect();
                let at = |k: usize, t: i32| { let ((y, z), x) = l.pistons[k]; [x + w.pistons[k].roles[0].at(t), y, z] };
                let want: BTreeSet<(Pos, bool)> = (0..w.pistons.len()).flat_map(|k| w.pistons[k].roles[0].shots.iter().flat_map(move |s| [(k, s.fire, true), (k, s.back(), false)]))
                    .filter(|(_, tick, _)| (tick - t).rem_euclid(w.c) == 0).map(|(k, _, out)| (at(k, t), out)).collect();
                if got == want { continue; }
                println!("start {start} tick {t} ({} in the cycle): extra {:?}, missing {:?}", t % w.c, got.difference(&want).collect::<Vec<_>>(), want.difference(&got).collect::<Vec<_>>());
                for (k, q) in w.pistons.iter().enumerate() {
                    println!("  piston {k} {:?} {} face {} moves segment {} shots {:?} goes along at {:?}", at(k, t), if q.sticky { "sticky" } else { "normal" }, q.face, q.victim, q.roles[0].shots, q.roles[0].track.moves);
                }
                w.segments.iter().enumerate().for_each(|(s, track)| println!("  segment {s} moves at {:?}", track.moves));
                for &(p, _) in got.symmetric_difference(&want) {
                    println!("  around {p:?}:");
                    for c in &l.cells {
                        let to = [c.x + w.segments[c.segment].made(t) - p[0], c.lane.0 - p[1], c.lane.1 - p[2]];
                        if to.iter().map(|d| d.abs()).sum::<i32>() <= 2 { println!("    {to:?} {:?} of segment {}", c.kind, c.segment); }
                    }
                }
                continue 'file;
            }
        }
        println!("nothing");
    }
}
