//! Speed-sweep test suite: tests building flying machines across a ladder of speeds (from 2.00 b/s up to 5.56 b/s),
//! without requiring PL 12, verifying every built engine in the real Java 26.3 simulator (`jsim`).
//! Each speed runs in an isolated child process with a hard timeout so a slow `Plan::new()` can never stall the suite.
//!
//! Run with:
//!   . ./env.sh && cargo test --release --manifest-path tools/Cargo.toml --target-dir target --test speeds -- --ignored --nocapture
use slimestone_tools::construct::{
    build,
    export::GAME,
    graph::{self, Bred, Evolve},
    layout::Layout,
};
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

struct Case {
    moves: usize,
    cycle: usize,
    segments: (usize, usize),
    seconds: f64,
    hard_cap: f64,
    seeds: &'static [&'static str],
}

/// 17-speed ladder from 2.00 b/s to 5.56 b/s (~4-5 min total with hard caps).
const CASES: &[Case] = &[
    Case { moves: 1, cycle: 10, segments: (2, 5), seconds: 5.0, hard_cap: 12.0, seeds: &[] },
    Case { moves: 1, cycle: 9, segments: (2, 5), seconds: 5.0, hard_cap: 12.0, seeds: &[] },
    Case { moves: 1, cycle: 8, segments: (2, 7), seconds: 8.0, hard_cap: 15.0, seeds: &["A>B 1, B<A 1", "A>B 1, B>C 1, C>A 1", "A>B 1, B>C 1, C>D 1, D>A 1"] },
    Case { moves: 1, cycle: 7, segments: (2, 7), seconds: 8.0, hard_cap: 15.0, seeds: &["A>B 1, B<A 1", "A>B 1, B>C 1, C>A 1", "A>B 1, B>C 1, C>D 1, D>A 1"] },
    Case { moves: 1, cycle: 6, segments: (2, 6), seconds: 6.0, hard_cap: 14.0, seeds: &[] },
    Case { moves: 2, cycle: 11, segments: (2, 6), seconds: 8.0, hard_cap: 16.0, seeds: &[] },
    Case { moves: 2, cycle: 10, segments: (2, 6), seconds: 8.0, hard_cap: 16.0, seeds: &[] },
    Case { moves: 3, cycle: 14, segments: (3, 6), seconds: 10.0, hard_cap: 18.0, seeds: &["C<A 2, D>A 1, D>B 3, A>C 3, B<D 3", "A>B 3, B<A 3"] },
    Case { moves: 2, cycle: 9, segments: (2, 6), seconds: 10.0, hard_cap: 18.0, seeds: &[] },
    Case { moves: 3, cycle: 13, segments: (3, 6), seconds: 12.0, hard_cap: 20.0, seeds: &["C<A 2, D>A 1, D>B 3, A>C 3, B<D 3", "A>B 3, B<A 3"] },
    Case { moves: 4, cycle: 17, segments: (3, 6), seconds: 12.0, hard_cap: 20.0, seeds: &["C<A 3, D>A 1, D>B 4, A>C 4, B<D 4", "A>B 4, B<A 4"] },
    Case {
        moves: 3,
        cycle: 12,
        segments: (3, 6),
        seconds: 18.0,
        hard_cap: 28.0,
        seeds: &["C<A 2, D>A 1, D>B 3, A>C 3, B<D 3"],
    },
    Case {
        moves: 6,
        cycle: 23,
        segments: (4, 6),
        seconds: 22.0,
        hard_cap: 32.0,
        seeds: &[
            "C<A 5, D>A 1, D>B 6, A>C 6, B<D 6",
            "C<A 4, D>A 2, D>B 6, A>C 6, B<D 6",
        ],
    },
    Case {
        moves: 5,
        cycle: 19,
        segments: (4, 6),
        seconds: 22.0,
        hard_cap: 32.0,
        seeds: &[
            "C<A 4, D>A 1, D>B 5, A>C 5, B<D 5",
            "C<A 3, D>A 2, D>B 5, A>C 5, B<D 5",
        ],
    },
    Case {
        moves: 4,
        cycle: 15,
        segments: (4, 6),
        seconds: 30.0,
        hard_cap: 42.0,
        seeds: &[
            "C<A 3, D>A 1, D>B 4, A>C 4, B<D 4",
            "C<A 2, D>A 2, D>B 4, A>C 4, B<D 4",
        ],
    },
    Case {
        moves: 3,
        cycle: 11,
        segments: (3, 6),
        seconds: 12.0,
        hard_cap: 20.0,
        seeds: &["C<A 2, D>A 1, D>B 3, A>C 3, B<D 3"],
    },
    Case {
        moves: 5,
        cycle: 18,
        segments: (4, 6),
        seconds: 25.0,
        hard_cap: 35.0,
        seeds: &[
            "C<A 4, D>A 1, D>B 5, A>C 5, B<D 5",
            "C<A 3, D>A 2, D>B 5, A>C 5, B<D 5",
        ],
    },
];

fn verify_and_save(best: &mut Option<(Layout, String)>, case: &Case, out_dir: &std::path::Path, layout: Layout, gtext: String) -> bool {
    let limit = layout.limit().max(GAME);
    if !layout.flies(limit, 8, 20) {
        return false;
    }
    let better = best.as_ref().is_none_or(|(old, _)| {
        (layout.limit(), layout.cells.len()) < (old.limit(), old.cells.len())
    });
    if better {
        let fname = out_dir.join(format!("{}in{}_pl{}.layout", case.moves, case.cycle, layout.limit()));
        let _ = std::fs::write(&fname, layout.write());
        println!(
            "BUILT|{}|{}|{}|{:?}|{}|{}|{}|{}",
            case.moves,
            case.cycle,
            layout.limit(),
            layout.loads(),
            layout.pistons.len(),
            layout.updaters.len(),
            layout.problems().len(),
            gtext
        );
        let _ = std::io::stdout().flush();
        *best = Some((layout, gtext));
    }
    true
}

fn run_one(idx: usize) {
    let case = &CASES[idx];
    let out_dir = std::path::Path::new("../search/suite");
    let _ = std::fs::create_dir_all(out_dir);
    let workers = (slimestone_tools::default_jobs() / 2).clamp(2, 6);
    let t0 = Instant::now();
    let mut best: Option<(Layout, String)> = None;
    let mut notes = vec![];
    let mut parsed_seeds = vec![];

    for &seed_text in case.seeds {
        if t0.elapsed().as_secs_f64() >= case.seconds * 0.65 {
            break;
        }
        if let Ok((g, names)) = graph::read([seed_text], Some(case.cycle as f64)) {
            parsed_seeds.push(g.clone());
            let gstr = graph::write(&g, &names);
            for seed in 1..=3u64 {
                if t0.elapsed().as_secs_f64() >= case.seconds * 0.65 {
                    break;
                }
                let made = graph::construct(&g, None, &|plan| {
                    build::build(plan, build::usual_steps(plan), seed, None)
                });
                if let Some(layout) = made.layout {
                    if verify_and_save(&mut best, case, out_dir, layout, gstr.clone()) {
                        if best.as_ref().is_some_and(|(l, _)| l.limit() <= 12) {
                            break;
                        }
                    }
                } else if let Some(why) = made.why {
                    if notes.len() < 2 {
                        notes.push(format!("{seed_text}: {why}"));
                    }
                    if why.starts_with("no timing") {
                        break;
                    }
                }
            }
        }
    }

    // Only run evolve if we haven't already hit PL 12 or if we want to test unseeded search.
    let left = (case.seconds - t0.elapsed().as_secs_f64()).max(0.0);
    let mut looked = 0usize;
    if left >= 2.0 && best.as_ref().is_none_or(|(l, _)| l.limit() > 12) {
        let rules = Evolve {
            moves: case.moves,
            cycle: case.cycle as f64,
            segments: case.segments,
            seconds: left,
            slack: 4.0,
            seed: (case.moves * 100 + case.cycle) as u64,
            workers,
        };
        let (bred, count) = graph::evolve(&rules, &parsed_seeds, &|_: &Bred| {}, &|_| {});
        looked = count.looked;
        if let Some(bred) = bred {
            let names: Vec<String> = (0..bred.graph.count)
                .map(|i| ((b'A' + i as u8) as char).to_string())
                .collect();
            let gstr = graph::write(&bred.graph, &names);
            verify_and_save(&mut best, case, out_dir, bred.layout, gstr);
        }
    }
    println!("DONE|{}|{}", looked, notes.join("; "));
    let _ = std::io::stdout().flush();
}

#[test]
#[ignore]
fn speed_sweep() {
    if let Ok(s) = std::env::var("SPEED_ONE") {
        let idx: usize = s.parse().expect("valid index");
        run_one(idx);
        return;
    }

    let exe = std::env::current_exe().expect("current exe");
    let suite_start = Instant::now();
    println!("Running timeout-protected speed sweep across {} speeds...", CASES.len());

    struct Row {
        moves: usize,
        cycle: usize,
        bps: f64,
        elapsed: f64,
        built: Option<(usize, String, usize, usize, usize, String)>,
        note: String,
    }
    let mut rows: Vec<Row> = vec![];
    let mut faster_than_5 = vec![];

    for (idx, case) in CASES.iter().enumerate() {
        let t0 = Instant::now();
        let bps = 20.0 * case.moves as f64 / case.cycle as f64;
        let mut child = Command::new(&exe)
            .args(["--exact", "speed_sweep", "--ignored", "--nocapture"])
            .env("SPEED_ONE", idx.to_string())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn child");

        let cap = Duration::from_secs_f64(case.hard_cap);
        let mut timed_out = false;
        loop {
            if child.try_wait().expect("try_wait").is_some() {
                break;
            }
            if t0.elapsed() >= cap {
                timed_out = true;
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let output = child.wait_with_output().expect("wait_with_output");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let elapsed = t0.elapsed().as_secs_f64();

        let mut built: Option<(usize, String, usize, usize, usize, String)> = None;
        let mut done_note = String::new();
        for line in stdout.lines() {
            if let Some(rest) = line.strip_prefix("BUILT|") {
                let parts: Vec<&str> = rest.splitn(8, '|').collect();
                if parts.len() == 8 {
                    let pl: usize = parts[2].parse().unwrap_or(99);
                    let loads = parts[3].to_string();
                    let pistons: usize = parts[4].parse().unwrap_or(0);
                    let updaters: usize = parts[5].parse().unwrap_or(0);
                    let probs: usize = parts[6].parse().unwrap_or(0);
                    let gstr = parts[7].to_string();
                    if built.as_ref().is_none_or(|b| pl < b.0) {
                        built = Some((pl, loads, pistons, updaters, probs, gstr));
                    }
                }
            } else if let Some(rest) = line.strip_prefix("DONE|") {
                done_note = rest.to_string();
            }
        }

        if let Some((pl, ref loads, pistons, updaters, probs, ref gstr)) = built {
            println!(
                "  OK   {:2} in {:2} ({:5.2} b/s) | PL {:2} loads={} pistons={:2} up={} probs={} | {:5.1}s | {}",
                case.moves, case.cycle, bps, pl, loads, pistons, updaters, probs, elapsed, gstr
            );
            if bps > 5.0 + 1e-9 {
                faster_than_5.push((case.moves, case.cycle, bps, pl, loads.clone(), gstr.clone()));
                println!("=========================================================================");
                println!("WARNING WARNING IT'S VERY IMPORTANT TRY NOT TO MISS IT");
                println!("BUILT > 5 b/s ENGINE: {} in {} ({:.3} b/s), PL {}, loads={}, graph={}",
                    case.moves, case.cycle, bps, pl, loads, gstr);
                println!("=========================================================================");
            }
        } else {
            let note = if timed_out {
                format!("timeout ({:.0}s)", case.hard_cap)
            } else if done_note.is_empty() {
                "no flyer built".into()
            } else {
                done_note.clone()
            };
            println!(
                "  FAIL {:2} in {:2} ({:5.2} b/s) | {:5.1}s | {}",
                case.moves, case.cycle, bps, elapsed, note
            );
            done_note = note;
        }
        let _ = std::io::stdout().flush();

        rows.push(Row { moves: case.moves, cycle: case.cycle, bps, elapsed, built, note: done_note });
    }

    println!("\n=== SPEED SWEEP SUMMARY ({:.1}s total) ===", suite_start.elapsed().as_secs_f64());
    println!("| speed | b/s | built | PL | loads | pistons | updaters | probs | time | graph / note |");
    println!("|---|---:|---|---:|---|---:|---:|---:|---:|---|");
    let mut ok = 0;
    for r in &rows {
        if let Some((pl, ref loads, pistons, updaters, probs, ref g)) = r.built {
            ok += 1;
            println!("| {} in {} | {:.2} | YES | {} | {} | {} | {} | {} | {:.1}s | {} |",
                r.moves, r.cycle, r.bps, pl, loads, pistons, updaters, probs, r.elapsed, g);
        } else {
            println!("| {} in {} | {:.2} | NO | - | - | - | - | - | {:.1}s | {} |",
                r.moves, r.cycle, r.bps, r.elapsed, r.note);
        }
    }
    println!("\nBuilt {ok}/{} speeds.", rows.len());
    if !faster_than_5.is_empty() {
        println!("\nWARNING WARNING IT'S VERY IMPORTANT TRY NOT TO MISS IT");
        for (m, c, bps, pl, loads, g) in &faster_than_5 {
            println!("  >5 b/s FLYER: {m} in {c} ({bps:.3} b/s) PL {pl} loads={loads} graph={g}");
        }
    }
}
