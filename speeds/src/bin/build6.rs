//! `build6 SECONDS OUT MOVES:WORD...`: builds these rings with more and more steps at any push limit, and flies what comes out.
use slimestone_tools::construct::build::usual_steps;
use speeds::ring;
use jsim::{fate, Fate, Sim};
use std::sync::atomic::{AtomicUsize, Ordering};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (seconds, out): (u64, &str) = (args[1].parse().unwrap(), &args[2]);
    let todo: Vec<(usize, Vec<i32>)> = args[3..].iter().map(|a| {
        let (m, w) = a.split_once(':').unwrap();
        (m.parse().unwrap(), w.bytes().map(|b| i32::from(b - b'0')).collect())
    }).collect();
    let next = AtomicUsize::new(0);
    let began = std::time::Instant::now();
    std::thread::scope(|scope| {
        for job in 0..8 {
            let (next, todo) = (&next, &todo);
            scope.spawn(move || {
                let mut sim = Sim::new();
                let mut seed = 1000 * job as u64;
                while began.elapsed().as_secs() < seconds {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    let (moves, word) = &todo[k % todo.len()];
                    let name = format!("{moves} in {} {word:?}", word.iter().sum::<i32>());
                    let Some(plan) = ring::plan(word, *moves) else { println!("{name}: not planned"); continue };
                    seed += 1;
                    let steps = usual_steps(&plan) / 8 * (1 << (k / todo.len() / 4).min(8));
                    let took = std::time::Instant::now();
                    let Some(layout) = ring::build(&plan, steps, seed, None) else { continue };
                    let Some(m) = layout.machine() else { continue };
                    let real = fate(&mut sim, &m, 100, 4000, 3);
                    println!("{name}: built PL{} {} blocks, {} s, {real:?}", layout.limit(), m.blocks.len(), took.elapsed().as_secs());
                    if matches!(real, Fate::Flies { .. }) {
                        std::fs::write(format!("{out}/{moves}in{}_{}_{seed}.txt", word.iter().sum::<i32>(), layout.limit()), m.write()).unwrap();
                    }
                }
                std::process::exit(0);
            });
        }
    });
}
