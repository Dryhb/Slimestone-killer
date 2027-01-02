//! `even SECONDS OUT B...`: rings in which the longer delays are spread as evenly as possible over B rounds (a Christoffel word),
//! so that the time T shares no divisor with B. Built at any push limit, flown by the engine.
use slimestone_tools::construct::build::usual_steps;
use speeds::ring;
use jsim::{fate, Fate, Sim};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

fn gcd(a: i32, b: i32) -> i32 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (seconds, out): (u64, &str) = (args[1].parse().unwrap(), &args[2]);
    let mut todo = vec![];
    for b in args[3..].iter().map(|x| x.parse::<usize>().unwrap()) {
        for n in 2..=6 {
            let len = n * b;
            for (lo, hi) in [(3, 4), (3, 6), (4, 3), (6, 3), (4, 6)] {
                for k in 1..=len / 2 {
                    let word: Vec<i32> = (0..len).map(|i| if (i + 1) * k / len > i * k / len { hi } else { lo }).collect();
                    if gcd(word.iter().sum(), b as i32) == 1 {
                        todo.push((b, n, word));
                    }
                }
            }
        }
    }
    todo.sort_by_key(|x| (x.0 * x.1, x.2.iter().sum::<i32>()));
    println!("{} words", todo.len());
    let (next, began) = (AtomicUsize::new(0), std::time::Instant::now());
    let best: Vec<Mutex<usize>> = todo.iter().map(|_| Mutex::new(usize::MAX)).collect();
    let dead: Vec<Mutex<bool>> = todo.iter().map(|_| Mutex::new(false)).collect();
    std::thread::scope(|scope| {
        for job in 0..8 {
            let (next, todo, best, dead) = (&next, &todo, &best, &dead);
            scope.spawn(move || {
                let mut sim = Sim::new();
                let mut seed = 100_000 * job as u64;
                while began.elapsed().as_secs() < seconds {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    let i = k % todo.len();
                    if *dead[i].lock().unwrap() { continue; }
                    let (moves, n, word) = &todo[i];
                    let t: i32 = word.iter().sum();
                    let name = format!("{moves} in {t} n{n} {}", word.iter().map(i32::to_string).collect::<String>());
                    let Some(plan) = ring::plan(word, *moves) else { *dead[i].lock().unwrap() = true; continue };
                    seed += 1;
                    if k < todo.len() { println!("planned {name}"); }
                    let steps = usual_steps(&plan) / 8 * (1 << (k / todo.len()).min(6));
                    let Some(layout) = ring::build(&plan, steps, seed, None) else { continue };
                    let Some(m) = layout.machine() else { continue };
                    let Fate::Flies { period, by, .. } = fate(&mut sim, &m, 100, 20 * t + 1000, 3) else { continue };
                    if by[1] != 0 || period * *moves as i32 != t * (by[0].abs() + by[2].abs()) { continue; }
                    let mut best = best[i].lock().unwrap();
                    if layout.limit() < *best {
                        *best = layout.limit();
                        println!("FLIES {name}: PL{} {} blocks", layout.limit(), m.blocks.len());
                        std::fs::write(format!("{out}/{moves}in{t}_n{n}_pl{}.txt", layout.limit()), m.write()).unwrap();
                        std::fs::write(format!("{out}/{moves}in{t}_n{n}_pl{}.layout", layout.limit()), layout.write()).unwrap();
                    }
                }
                std::process::exit(0);
            });
        }
    });
}
