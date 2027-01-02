//! `stretch` for 6 blocks, at any push limit. `stretch6 TIMING [--max D] [--steps N] [--jobs N] [--out DIR]`: the timing of an engine with pauses of D gt put in (every
//! segment waits at the same moment), or one pause in each of its three rounds. Those the planner takes are built and flown.
use slimestone_tools::construct::{plan::Plan, timing::Timing};
use std::sync::atomic::{AtomicUsize, Ordering};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str, or: &str| args.iter().position(|a| a == name).map(|i| args[i + 1].clone()).unwrap_or(or.into());
    let (max, steps, jobs): (usize, usize, usize) = (arg("--max", "24").parse().unwrap(), arg("--steps", "2000").parse().unwrap(), arg("--jobs", "8").parse().unwrap());
    let out = arg("--out", "speeds/stretched");
    std::fs::create_dir_all(&out).unwrap();
    speeds::MOVES.store(6, Ordering::Relaxed);
    let text = std::fs::read_to_string(&args[1]).unwrap();
    let words: Vec<&str> = text.lines().filter_map(|l| l.strip_prefix("word ")).collect();
    let rest: Vec<&str> = text.lines().filter(|l| !l.starts_with("word ")).collect();
    let c = words[0].len();
    let mut todo = std::collections::BTreeMap::new();
    for d in 1..=max {
        if (c + d) % 2 == 0 || (c + d) % 3 == 0 {
            continue;
        }
        // One pause, or three that are a third of the cycle apart.
        for at in 0..c {
            let mut cuts = vec![vec![(at, d)]];
            for (a, b) in [(c / 3, 2 * c / 3), (c / 3 + 1, 2 * c / 3 + 1), (c / 3, 2 * c / 3 + 1)] {
                let mut three = vec![(at, d / 3), ((at + a) % c, d / 3), ((at + b) % c, d / 3)];
                for x in three.iter_mut().take(d % 3) {
                    x.1 += 1;
                }
                cuts.push(three);
            }
            for cut in cuts {
                let lines: Vec<String> = words.iter().map(|w| {
                    let mut new = String::new();
                    for (i, ch) in w.chars().enumerate() {
                        new.push(ch);
                        for &(_, n) in cut.iter().filter(|x| x.0 == i) {
                            new.push_str(&"0".repeat(n));
                        }
                    }
                    format!("word {new}")
                }).collect();
                todo.entry((c + d, lines)).or_insert(());
            }
        }
    }
    let todo: Vec<_> = todo.into_keys().collect();
    println!("{} stretched timings", todo.len());
    let (next, planned, done) = (AtomicUsize::new(0), AtomicUsize::new(0), std::sync::Mutex::new(std::collections::BTreeSet::new()));
    std::thread::scope(|scope| {
        for _ in 0..jobs {
            scope.spawn(|| {
                let mut sim = jsim::Sim::new();
                while let Some((t, lines)) = todo.get(next.fetch_add(1, Ordering::Relaxed)) {
                    if done.lock().unwrap().contains(t) {
                        continue;
                    }
                    let timing = format!("{}\n{}\n", lines.join("\n"), rest.join("\n"));
                    let Ok(plan) = Timing::read(&timing).and_then(|x| Plan::new(&x)) else { continue };
                    planned.fetch_add(1, Ordering::Relaxed);
                    println!("planned T={t} {}", lines.join(" ").replace("word ", ""));
                    let Some(layout) = speeds::ring::build(&plan, steps, 1, None) else { continue };
                    let Some(m) = layout.machine() else { continue };
                    if speeds::flies(&mut sim, &m, *t as i32, 100) && done.lock().unwrap().insert(*t) {
                        std::fs::write(format!("{out}/6in{t}.txt"), m.write()).unwrap();
                        std::fs::write(format!("{out}/6in{t}.layout"), layout.write()).unwrap();
                        println!("found 6 in {t}, {} blocks", m.blocks.len());
                    }
                }
            });
        }
    });
    println!("{} planned, {} periods found", planned.into_inner(), done.into_inner().unwrap().len());
}
