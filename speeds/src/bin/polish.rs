//! polish [--jobs N] [--seconds PER_T] [--only T,T..]: makes the engines of speeds/found better, into speeds/best. For each:
//! 1. optimize: build it anew, with other orders of the delays and more steps; keep the best (blocks, then PL, then box).
//! 2. prune: take away each block that it flies without, until there is none.
//! 3. tweak: change one block (other kind, one place on, observer turned); keep it if that allows to prune or lowers PL or box.
//! Every change is flown in the engine. The table is speeds/best.tsv.
use jsim::{Block, Machine, Sim, Trigger};
use slimestone_tools::construct::build::usual_steps;
use slimestone_tools::construct::{layout::Layout, plan::Plan, timing::Timing};
use speeds::ring::{build, delays, plan, random};
use speeds::{flies, lowest, rank, size, LIMIT};
use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

fn at(t: &Trigger) -> [i32; 3] {
    match *t {
        Trigger::Update(p) | Trigger::Fire(p) | Trigger::Pulse(p) | Trigger::Poke(p, _) | Trigger::Power(p, _) | Trigger::Extend(p) => p,
    }
}

/// Whether the blocks of `m` fly at this push limit with the starts that it has, or else with one update somewhere. Sets the start.
fn starts(sim: &mut Sim, m: &mut Machine, t: i32, limit: usize, search: bool) -> bool {
    if flies(sim, m, t, limit) {
        return true;
    }
    if !search {
        return false;
    }
    let old = m.start.clone();
    let places: Vec<[i32; 3]> = m.blocks.iter().filter(|b| matches!(b.1, Block::Observer { .. } | Block::Piston { .. })).map(|b| b.0).collect();
    for p in places {
        for start in [Trigger::Update(p), Trigger::Fire(p)] {
            if matches!(start, Trigger::Fire(_)) && !m.blocks.iter().any(|b| b.0 == p && matches!(b.1, Block::Observer { .. })) {
                continue;
            }
            m.start = vec![start];
            if flies(sim, m, t, limit) {
                return true;
            }
        }
    }
    m.start = old;
    false
}

fn without(m: &Machine, gone: [i32; 3]) -> Machine {
    let mut out = m.clone();
    out.blocks.retain(|b| b.0 != gone);
    out.start.retain(|s| at(s) != gone);
    out.later.retain(|s| at(&s.1) != gone);
    out
}

/// Takes away blocks one by one as long as it still flies. With `search` it also looks for another start.
fn prune(sim: &mut Sim, m: &mut Machine, t: i32, limit: usize, search: bool, end: Instant) {
    loop {
        let mut gone = false;
        for p in m.blocks.iter().map(|b| b.0).collect::<Vec<_>>() {
            if Instant::now() > end {
                return;
            }
            let mut less = without(m, p);
            if less.blocks.len() < m.blocks.len() && starts(sim, &mut less, t, limit, search) {
                *m = less;
                gone = true;
            }
        }
        if !gone {
            return;
        }
    }
}

/// A block at `i` changed in one way.
fn change(m: &Machine, i: usize, seed: &mut u64) -> Option<Machine> {
    let mut out = m.clone();
    let (mut p, mut b) = m.blocks[i];
    let old = p;
    match random(seed) % 4 {
        0 => {
            let kinds = [Block::Sandstone, Block::Glass, Block::Slime, Block::Honey, Block::Redstone, Block::Terracotta(2 + (random(seed) % 4) as u8)];
            if matches!(b, Block::Piston { .. }) {
                return None;
            }
            b = kinds[random(seed) % kinds.len()];
        }
        1 => match b {
            Block::Observer { powered, .. } => b = Block::Observer { looks: (random(seed) % 6) as u8, powered },
            Block::Piston { sticky, face, extended } => b = Block::Piston { sticky: !sticky, face, extended },
            _ => return None,
        },
        _ => {
            p[random(seed) % 3] += if random(seed) % 2 == 0 { 1 } else { -1 };
            if m.blocks.iter().any(|b| b.0 == p) {
                return None;
            }
        }
    }
    if (p, b) == m.blocks[i] {
        return None;
    }
    out.blocks[i] = (p, b);
    for s in &mut out.start {
        if at(s) == old {
            *s = match *s {
                Trigger::Update(_) => Trigger::Update(p),
                Trigger::Fire(_) => Trigger::Fire(p),
                ref other => other.clone(),
            };
        }
    }
    Some(out)
}

fn polish(t: i32, seconds: f64, sim: &mut Sim) -> Option<String> {
    let best_file = format!("speeds/best/1in{t}.txt");
    let from = if std::path::Path::new(&best_file).exists() { best_file.clone() } else { format!("speeds/found/1in{t}.txt") };
    let mut best = Machine::load(&from).ok()?;
    if !flies(sim, &best, t, LIMIT) {
        return None;
    }
    let mut pl = lowest(sim, &best, t, LIMIT);
    let first = best.blocks.len();
    let began = Instant::now();
    let until = |part: f64| began + std::time::Duration::from_secs_f64(seconds * part);
    // Beside the best: the one with the lowest PL and the one in the smallest box, if those are others.
    let volume = |m: &Machine| size(m).iter().product::<i32>();
    let lows = std::cell::RefCell::new(((pl, best.blocks.len()), (volume(&best), best.blocks.len())));
    let keep = |m: &Machine, sim: &mut Sim, best: &mut Machine, pl: &mut usize| {
        let its = lowest(sim, m, t, LIMIT);
        let mut lows = lows.borrow_mut();
        if (its, m.blocks.len()) < lows.0 {
            lows.0 = (its, m.blocks.len());
            std::fs::write(format!("speeds/best/1in{t}.pl.txt"), m.write()).unwrap();
        }
        if (volume(m), m.blocks.len()) < lows.1 {
            lows.1 = (volume(m), m.blocks.len());
            std::fs::write(format!("speeds/best/1in{t}.box.txt"), m.write()).unwrap();
        }
        if rank(m, its) < rank(best, *pl) {
            (*best, *pl) = (m.clone(), its);
            std::fs::write(&best_file, best.write()).unwrap();
        }
    };
    std::fs::write(&best_file, best.write()).unwrap();
    let mut seed = (t as u64 + 77).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ best.blocks.len() as u64;
    // Prune what was found first, then build anew.
    let mut m = best.clone();
    prune(sim, &mut m, t, LIMIT, true, until(0.25));
    keep(&m, sim, &mut best, &mut pl);
    let layout_file = format!("speeds/best/1in{t}.layout");
    let text = std::fs::read_to_string(&layout_file).or_else(|_| std::fs::read_to_string(format!("speeds/found/1in{t}.layout")));
    let mut known: Option<Layout> = text.ok().and_then(|x| Layout::read(&x).ok());
    let mut lightest = known.as_ref().map_or(usize::MAX, |l| l.cells.len());
    let mut k = 0;
    while Instant::now() < until(0.65) {
        k += 1;
        // Every other build goes on from the layout that we have, the others are new, with other orders of the delays.
        let from = known.as_ref().filter(|_| k % 2 == 1);
        let plan = match from {
            Some(layout) => Timing::of(layout).and_then(|x| Plan::new(&x)).ok(),
            None => delays(t, 1, [0, 0, 0, 1][k / 2 % 4], &mut seed).and_then(|ring| plan(&ring, 1)),
        };
        let Some(plan) = plan else { continue };
        let steps = usual_steps(&plan) / 16 * (1 << (random(&mut seed) % 5));
        let Some(layout) = build(&plan, steps, random(&mut seed) as u64 % 1_000_000, from) else { continue };
        let Some(mut m) = layout.machine() else { continue };
        // Only the promising ones are worth the time of flying and pruning them.
        if m.blocks.len() * 10 > best.blocks.len() * 12 || layout.limit() > LIMIT || !flies(sim, &m, t, LIMIT) {
            continue;
        }
        if layout.cells.len() < lightest {
            lightest = layout.cells.len();
            std::fs::write(&layout_file, layout.write()).unwrap();
            known = Some(layout);
        }
        prune(sim, &mut m, t, LIMIT, false, until(0.65));
        keep(&m, sim, &mut best, &mut pl);
    }
    let mut m = best.clone();
    prune(sim, &mut m, t, LIMIT, true, until(0.75));
    keep(&m, sim, &mut best, &mut pl);
    // Tweaks: walk over machines that are as good, as a change that gains nothing may open the next one.
    let mut walk = best.clone();
    let mut seen = HashSet::new();
    while Instant::now() < until(1.0) {
        let Some(mut m) = change(&walk, random(&mut seed) % walk.blocks.len(), &mut seed) else { continue };
        let mut key = m.blocks.clone();
        key.sort_unstable();
        if !seen.insert(key) || !flies(sim, &m, t, LIMIT) {
            continue;
        }
        // Only the blocks around the change can have become useless, mostly; now and then all of them are tried.
        let changed = m.blocks.iter().find(|b| !walk.blocks.contains(b)).map(|b| b.0);
        if let Some(c) = changed {
            for p in m.blocks.iter().map(|b| b.0).filter(|p| (0..3).map(|a| (p[a] - c[a]).abs()).sum::<i32>() <= 2).collect::<Vec<_>>() {
                let less = without(&m, p);
                if flies(sim, &less, t, LIMIT) {
                    m = less;
                }
            }
        }
        if m.blocks.len() <= walk.blocks.len() {
            if m.blocks.len() < walk.blocks.len() {
                prune(sim, &mut m, t, LIMIT, false, until(1.0));
            }
            keep(&m, sim, &mut best, &mut pl);
            walk = m;
        }
    }
    let s = size(&best);
    // Last filter, without a deadline: every block is needed when none of them can go.
    let mut m = best.clone();
    prune(sim, &mut m, t, pl, true, Instant::now() + std::time::Duration::from_secs(86_400));
    keep(&m, sim, &mut best, &mut pl);
    Some(format!("{t}\t{}\t{pl}\t{}x{}x{}\t{first}", best.blocks.len(), s[0], s[1], s[2]))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let value = |name: &str, usual: f64| args.iter().position(|a| a == name).map_or(usual, |i| args[i + 1].parse().expect("a number"));
    let (jobs, seconds) = (value("--jobs", 10.0) as usize, value("--seconds", 60.0));
    let only: Option<Vec<i32>> = args.iter().position(|a| a == "--only").map(|i| args[i + 1].split(',').map(|x| x.parse().unwrap()).collect());
    std::fs::create_dir_all("speeds/best").unwrap();
    let mut targets: Vec<i32> = only.unwrap_or_else(|| std::fs::read_to_string("speeds/targets.txt").expect("run from the root").lines().filter_map(|l| l.parse().ok()).collect());
    targets.retain(|t| std::path::Path::new(&format!("speeds/found/1in{t}.txt")).exists());
    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..jobs {
            scope.spawn(|| {
                let mut sim = Sim::new();
                while let Some(&t) = targets.get(next.fetch_add(1, Ordering::Relaxed)) {
                    match polish(t, seconds, &mut sim) {
                        Some(line) => println!("1 in {line}"),
                        None => println!("1 in {t}: does not fly"),
                    }
                }
            });
        }
    });
    // The table of all that is in speeds/best, flown once more.
    let mut sim = Sim::new();
    let mut table = String::from("gt\tbps\tblocks\tpl\tbox\thoney\tevery_block_needed\n");
    let mut all: Vec<i32> = std::fs::read_dir("speeds/best").unwrap().filter_map(|f| f.ok()?.file_name().to_str()?.strip_prefix("1in")?.strip_suffix(".txt")?.parse().ok()).collect();
    all.sort_unstable();
    for t in all {
        let m = Machine::load(&format!("speeds/best/1in{t}.txt")).unwrap();
        if !flies(&mut sim, &m, t, LIMIT) {
            println!("1 in {t}: speeds/best does not fly");
            continue;
        }
        let s = size(&m);
        let (pl, honey) = (lowest(&mut sim, &m, t, LIMIT), m.blocks.iter().filter(|b| b.1 == Block::Honey).count());
        let needed = m.blocks.iter().all(|b| !starts(&mut sim, &mut without(&m, b.0), t, pl, true));
        table += &format!("{t}\t{:.3}\t{}\t{pl}\t{}x{}x{}\t{honey}\t{}\n", 20.0 / f64::from(t), m.blocks.len(), s[0], s[1], s[2], if needed { "yes" } else { "no" });
    }
    std::fs::write("speeds/best.tsv", table).unwrap();
}
