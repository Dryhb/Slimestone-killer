//! solid FILE [--threads 10] [--out DIR] : every slime block of FILE kept, or made sandstone (solid) or glass (solid, no power through it),
//! in the four mirrorings, at push limits 13 and 12. Those that fly both ways at 13 are tried at 12 with any one block taken away.
use diagonal::*;
use jsim::{Block, Machine, Sim};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

fn both(f: &[Flight]) -> bool { f.iter().any(|a| f.iter().any(|b| shape(a.by) == [1, 1, 1] && (0..3).all(|k| a.by[k] == -b.by[k]))) }

fn main() {
    let (mut threads, mut out, mut file) = (10, String::from("diagonal/found/solid"), String::new());
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() { "--threads" => threads = args.next().unwrap().parse().unwrap(), "--out" => out = args.next().unwrap(), _ => file = a }
    }
    let base = Machine::load(&file).expect("a machine file");
    let slime: Vec<usize> = (0..base.blocks.len()).filter(|&i| base.blocks[i].1 == Block::Slime).collect();
    let turned: Vec<Machine> = orientations(&base).into_iter().filter(|o| o.0.starts_with("+x+y") || o.0.starts_with("-x+y")).map(|o| o.1).collect();
    let kinds = [Block::Slime, Block::Sandstone, Block::Glass];
    let total = 3usize.pow(slime.len() as u32);
    println!("{} slime blocks, {total} mixes", slime.len());
    let (f13, f12) = (Found::new(&format!("{out}/pl13"), 13), Found::new(&format!("{out}/pl12"), 12));
    let mut sim = Sim::new();
    for (k, &i) in slime.iter().enumerate() {
        for kind in &kinds[1..] {
            let mut m = base.clone();
            m.blocks[i].1 = *kind;
            println!("  one swap: slime {k} at {:?} -> {kind:?}: both ways at PL13 {}, at PL12 {}", m.blocks[i].0, both(&judge(&mut sim, &m, 13, 10)), both(&judge(&mut sim, &m, 12, 10)));
        }
    }
    let (next, survivors) = (AtomicUsize::new(0), Mutex::new((0usize, 0usize, 0usize)));
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                let mut sim = Sim::new();
                loop {
                    let mix = next.fetch_add(1, Ordering::Relaxed);
                    if mix >= total { break; }
                    for t in &turned {
                        let mut m = t.clone();
                        let mut rest = mix;
                        for &i in &slime { m.blocks[i].1 = kinds[rest % 3]; rest /= 3; }
                        for (limit, found) in [(13, &f13), (12, &f12)] {
                            let f = judge(&mut sim, &m, limit, 10);
                            found.record(&m, &f);
                            if !both(&f) { continue; }
                            let mut s = survivors.lock().unwrap();
                            if limit == 12 { s.1 += 1; continue; }
                            s.0 += 1;
                            drop(s);
                            for gone in 0..m.blocks.len() {
                                let mut less = m.clone();
                                less.blocks.remove(gone);
                                let f = judge(&mut sim, &less, 12, 10);
                                f12.record(&less, &f);
                                if both(&f) { survivors.lock().unwrap().2 += 1; }
                            }
                        }
                    }
                }
            });
        }
    });
    let s = survivors.lock().unwrap();
    println!("both ways: {} at PL13, {} at PL12, {} at PL12 with one block gone (counted over the four mirrorings)", s.0, s.1, s.2);
}
