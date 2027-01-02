//! hunt [--moves B] [--jobs N] [--seconds PER_TARGET] [--rounds N] [--only T,T..]: for every T of speeds/targets.txt that has no engine yet,
//! rings of segments in which each moves the next one 3, 4 or 6 gt later, so that the ring takes T gt. The builder of `tools` places
//! the blocks, the engine says whether it flies. A hit: speeds/found/1inT.txt (and .layout), and a line in speeds/progress.tsv.
use jsim::Sim;
use speeds::ring::{build, plan, random, delays};
use slimestone_tools::construct::build::usual_steps;
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

/// Tries one target for so many seconds.
fn one(t: i32, seconds: f64, seed: &mut u64, sim: &mut Sim) -> Option<String> {
    let began = Instant::now();
    let mut k = 0;
    while began.elapsed().as_secs_f64() < seconds {
        let (turn, extra) = (k, if k < 6 { 0 } else { (k / 3) % 3 });
        k += 1;
        let Some(ring) = delays(t, speeds::moves() as usize, extra, seed) else { continue };
        let Some(plan) = plan(&ring, speeds::moves() as usize) else { continue };
        // Small builds first, larger ones when those fail.
        let steps = usual_steps(&plan) / 16 * (1 << (turn / 3).min(6));
        let Some(layout) = build(&plan, steps, random(seed) as u64 % 1_000_000, None) else { continue };
        if layout.limit() > speeds::LIMIT {
            continue;
        }
        let Some(machine) = layout.machine() else { continue };
        if !speeds::flies(sim, &machine, t, speeds::LIMIT) {
            continue;
        }
        let pl = speeds::lowest(sim, &machine, t, speeds::LIMIT);
        std::fs::write(format!("speeds/found/{}in{t}.layout", speeds::moves()), layout.write()).unwrap();
        std::fs::write(format!("speeds/found/{}in{t}.txt", speeds::moves()), machine.write()).unwrap();
        let s = speeds::size(&machine);
        let ring: Vec<String> = ring.iter().map(i32::to_string).collect();
        return Some(format!("{t}\t{}\t{pl}\t{}x{}x{}\t{}\t{:.0}\t{}", machine.blocks.len(), s[0], s[1], s[2], ring.len(), began.elapsed().as_secs_f64(), ring.join("")));
    }
    None
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let value = |name: &str, usual: f64| args.iter().position(|a| a == name).map_or(usual, |i| args[i + 1].parse().expect("a number"));
    let (jobs, mut seconds, rounds) = (value("--jobs", 10.0) as usize, value("--seconds", 120.0), value("--rounds", 5.0) as u64);
    speeds::MOVES.store(value("--moves", 1.0) as i32, Ordering::Relaxed);
    let b = speeds::moves();
    let tail = if b == 1 { String::new() } else { b.to_string() };
    let only: Option<Vec<i32>> = args.iter().position(|a| a == "--only").map(|i| args[i + 1].split(',').map(|x| x.parse().unwrap()).collect());
    let targets: Vec<i32> = only.unwrap_or_else(|| std::fs::read_to_string(format!("speeds/targets{tail}.txt")).expect("run from the root").lines().filter_map(|l| l.parse().ok()).collect());
    std::fs::create_dir_all("speeds/found").unwrap();
    let log = Mutex::new(std::fs::OpenOptions::new().create(true).append(true).open(format!("speeds/progress{tail}.tsv")).unwrap());
    // Every round gives each target that is still open three times as long as the one before.
    for round in 0..rounds {
        let open: Vec<i32> = targets.iter().copied().filter(|t| !std::path::Path::new(&format!("speeds/found/{}in{t}.txt", speeds::moves())).exists()).collect();
        if open.is_empty() {
            break;
        }
        println!("round {round}: {} open, {seconds} s each", open.len());
        let next = AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..jobs {
                scope.spawn(|| {
                    let mut sim = Sim::new();
                    while let Some(&t) = open.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let mut seed = (t as u64 * 1009 + round + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
                        let found = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| one(t, seconds, &mut seed, &mut sim)));
                        match found {
                            Ok(Some(line)) => {
                                println!("found {b} in {line}");
                                writeln!(log.lock().unwrap(), "{line}").unwrap();
                            }
                            Ok(None) => println!("nothing for {b} in {t} in {seconds} s"),
                            Err(_) => {
                                println!("panic at {b} in {t}");
                                sim = Sim::new();
                            }
                        }
                    }
                });
            }
        });
        seconds *= 3.0;
    }
}
