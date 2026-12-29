//! Makes flyers: from a timing, or lighter ones from another flyer.
use super::{open, options::Options, save, timing, LIMIT};
use slimestone_tools::construct::{build, graph, layout::Layout, plan::Plan, timing::{Timing, Without}};
use std::sync::{mpsc::channel, Mutex};
use std::time::{Duration, Instant};

/// Whether it flies at its push limit, or else what it takes. The game has only one limit.
fn verdict(layout: &Layout) -> String {
    let (limit, flies) = (layout.limit(), |limit| layout.flies(limit, 16, 30));
    if limit > LIMIT { return format!("too heavy for the game, {}", if flies(limit) { "else it flies" } else { "and DOES NOT FLY" }); }
    if flies(LIMIT) { "flies".into() } else { "DOES NOT FLY".into() }
}

pub fn graph(options: &Options) {
    let cycle: Option<f64> = options.maybe(1).map(|_| options.count(1, "CYCLE"));
    let (mut graph, names) = graph::read([options.word(0, "GRAPH")], cycle).unwrap_or_else(|e| panic!("{e}"));
    let (began, seed) = (Instant::now(), options.number("--seed").unwrap_or(1));
    let build = |plan: &Plan| match options.number("--steps") {
        Some(steps) => build::build(plan, steps, seed, None),
        None if options.has("--quick") => build::build(plan, build::usual_steps(plan) / 8, seed, None),
        None => build::Search::default().run(plan, seed, None, &|_, _| ()).map(|o| o.layout),
    };
    let mut made = graph::construct(&graph, None, &build);
    // Without a cycle: the first one that works.
    for next in graph::cycles(graph.moves).skip(1).take_while(|_| cycle.is_none()) {
        if made.layout.as_ref().is_some_and(|layout| layout.limit() <= LIMIT && layout.broken().is_none()) { break; }
        graph.cycle = next;
        made = graph::construct(&graph, None, &build);
    }
    println!("{}, every {} gt: estimate PL {:.1}", graph::write(&graph, &names), graph.cycle, made.estimate.sizes.pl());
    if let Some(timing) = &made.timing { print!("{}", timing.write()); }
    match made.layout {
        None => println!("nothing built: {}", made.why.unwrap_or_default()),
        Some(layout) => tell(&layout, began, options.get("-o")),
    }
}

fn tell(layout: &Layout, began: Instant, out: Option<&str>) {
    let problems = layout.problems();
    println!("built: PL {}, loads {:?}, {} ({} problems), {} ms", layout.limit(), layout.loads(), verdict(layout), problems.len(), began.elapsed().as_millis());
    problems.iter().take(5).for_each(|p| println!("   {p}"));
    println!("{}", super::known::record(20.0 * f64::from(layout.world.steps()) / f64::from(layout.world.c)));
    if let Some(out) = out { save(layout, out); }
}

pub fn evolve(options: &Options) {
    let (moves, cycle): (usize, f64) = (options.count(0, "MOVES"), options.count(1, "CYCLE"));
    let segments = options.get("--segments").unwrap_or("2-6").split_once('-').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).filter(|s: &(usize, usize)| s.0 > 1 && s.0 <= s.1).expect("--segments LEAST-MOST, 2 or more");
    let start: Vec<_> = options.from(2).iter().map(|text| graph::read([&text[..]], Some(cycle)).unwrap_or_else(|e| panic!("{e}")).0).collect();
    let jobs = options.number("--jobs").unwrap_or_else(|| (slimestone_tools::default_jobs() / 2).max(1));
    let rules = graph::Evolve { moves, cycle, segments, seconds: options.number("--seconds").unwrap_or(60.0), slack: options.number("--slack").unwrap_or(2.0), seed: options.number("--seed").unwrap_or(1), workers: jobs };
    let began = Instant::now();
    let name = |found: &graph::Bred| format!("{moves}in{cycle}_pl{}_{}s", found.loads[0], found.graph.count);
    // One line per graph, for statistics: search.py makes the first line of the file.
    let log = options.get("--log").map(|file| Mutex::new(std::fs::OpenOptions::new().create(true).append(true).open(file).unwrap_or_else(|e| panic!("{file}: {e}"))));
    let each = |seen: &graph::Seen| if let Some(log) = &log {
        let (pl, loads, blocks, pistons) = seen.layout.map_or(Default::default(), |l| {
            (l.limit().to_string(), format!("{:?}", l.loads()), (l.cells.len() + l.pistons.len()).to_string(), l.pistons.len().to_string())
        });
        let line = format!("{moves}\t{cycle}\t{}\t{}\t{}\t{}\t{}\t{pl}\t{loads}\t{blocks}\t{pistons}\n", rules.seed, seen.graph.count, graph::write(seen.graph, &[]),
            seen.guess.map_or(String::new(), |g| format!("{g:.2}")), seen.result);
        std::io::Write::write_all(&mut *log.lock().unwrap(), line.as_bytes()).unwrap();
    };
    let (best, count) = graph::evolve(&rules, &start, &|found| {
        println!("{:6.1} s: PL {} {:?}  {}", began.elapsed().as_secs_f64(), found.loads[0], found.loads, graph::write(&found.graph, &[]));
        if let Some(dir) = options.get("--save") {
            std::fs::create_dir_all(dir).unwrap();
            save(&found.layout, &format!("{dir}/{}.layout", name(found)));
        }
    }, &each);
    println!("{} graphs, {} built, {} of those do not fly", count.looked, count.built, count.broken.len());
    if let Some(dir) = options.get("--save").filter(|_| !count.broken.is_empty()) {
        std::fs::create_dir_all(dir).unwrap();
        for (i, layout) in count.broken.iter().enumerate() { save(layout, &format!("{dir}/broken_{moves}in{cycle}_{i}.layout")); }
    }
    let Some(best) = best else { return println!("nothing found") };
    println!("best: {}, {:.2} blocks per second", verdict(&best.layout), 20.0 * moves as f64 / cycle);
    println!("{}", super::known::record(20.0 * moves as f64 / cycle));
    if let Some(dir) = options.get("--save") { save(&best.layout, &format!("{dir}/{}.txt", name(&best))); }
}

pub fn build(options: &Options) {
    // A known flyer: go on from its layout, with its timing or another one with the same words.
    let known = options.get("--from").map(|file| open(file).unwrap());
    let timing = match (&known, options.get("--timing")) {
        (_, Some(file)) => timing(file),
        (Some(layout), None) => Timing::of(layout),
        _ => Timing::read(&std::io::read_to_string(std::io::stdin()).unwrap()),
    };
    let began = Instant::now();
    let plan = match timing.and_then(|t| Plan::new(&t)) {
        Ok(plan) => plan,
        Err(reason) => return println!("this timing cannot be built: {reason}"),
    };
    let (planned, steps) = (began.elapsed(), options.number("--steps"));
    if let Some(seeds) = options.number("--seeds") {
        return compare(&plan, steps.unwrap_or_else(|| build::usual_steps(&plan)), seeds, known.as_ref(), options.has("--why"));
    }
    let seed = options.number("--seed").unwrap_or(1);
    // Without --steps it stops by itself, as the page does.
    let layout = if let Some(steps) = steps { build::build(&plan, steps, seed, known.as_ref()) } else {
        let usual = build::Search::default();
        let search = build::Search { patience: options.number("--patience").unwrap_or(usual.patience), ..usual };
        search.run(&plan, seed, known.as_ref(), &|_, _| ()).map(|o| o.layout)
    };
    let took = began.elapsed();
    if options.has("--why") {
        plan.misses().into_iter().for_each(|(why, count)| println!("{count:8} {why}"));
    }
    let Some(layout) = layout else { return println!("nothing found") };
    let (loads, problems) = (layout.loads(), layout.problems());
    println!("built: PL {}, loads {loads:?}, {} ({} problems), {} ms, {} ms for the plan", layout.limit(), verdict(&layout), problems.len(), took.as_millis(), planned.as_millis());
    problems.iter().take(5).for_each(|p| println!("   {p}"));
    if let Some(out) = options.get("-o") {
        save(&layout, out);
    }
}

/// To compare versions of the builder: what other random numbers give.
fn compare(plan: &Plan, steps: usize, seeds: u64, known: Option<&Layout>, why: bool) {
    let began = Instant::now();
    let mut all: Vec<(usize, f64)> = (1..=seeds).map(|seed| build::build(plan, steps, seed, known).map_or((99, 99.0), |l| (l.limit(), build::weight(&l.loads())))).collect();
    all.sort_by(|a, b| a.1.total_cmp(&b.1));
    if why {
        println!("{:?}", all.iter().map(|a| format!("{:.2}", a.1)).collect::<Vec<_>>());
    }
    let mean = |of: &dyn Fn(&(usize, f64)) -> f64| all.iter().map(of).sum::<f64>() / all.len() as f64;
    println!("mean {:.2} weight {:.3} {:?} {} ms each", mean(&|a| a.0 as f64), mean(&|a| a.1), all.iter().map(|a| a.0).collect::<Vec<_>>(), began.elapsed().as_millis() as usize / all.len());
}

/// How long `explore` waits for its builders after its time, in seconds.
const LATE: f64 = 5.0;

pub fn explore(options: &Options) {
    let layout = open(options.word(0, "FLYER")).unwrap();
    let (seconds, seed): (f64, u64) = (options.count(1, "SECONDS"), options.maybe(2).map_or(1, |_| options.count(2, "SEED")));
    let locked = options.get("--lock").map_or(vec![], |list| list.split(',').map(|s| s.parse().expect("SEGMENT,..")).collect());
    let rules = build::explore::Rules { keep: options.has("--keep"), same: options.has("--same"), locked };
    let without = options.get("--without").map_or(Without::default(), |blocks| Without::read(blocks.split(',')).unwrap());
    // Planning one change of a large graph can take minutes, and nothing stops it. So the builders have threads of their own, and when
    // they are not done in time, this takes the lightest flyer that they have sent. They go when the program does.
    let (send, hear) = channel();
    let start = layout.clone();
    std::thread::spawn(move || {
        let (began, least) = (Instant::now(), Mutex::new(vec![usize::MAX]));
        let done = build::explore::explore(&start, without, &rules, seconds, seed, &|loads, layout| {
            let mut least = least.lock().unwrap();
            if loads < &least[..] {
                if loads[0] < least[0] { println!("{:6.2} s: PL {}, {} segments", began.elapsed().as_secs_f64(), loads[0], loads.len()); }
                *least = loads.to_vec();
                let _ = send.send((layout(), None));
            }
        });
        let _ = send.send((done.0, Some(done.1)));
    });
    let until = Instant::now() + Duration::from_secs_f64(seconds + LATE);
    // The flyer that it starts from may have the blocks that have to go.
    let allowed = |layout: Layout| without.allows(&layout).then_some(layout);
    let mut best = allowed(layout);
    let did = loop {
        let Ok((next, did)) = hear.recv_timeout(until.saturating_duration_since(Instant::now())) else { break None };
        best = allowed(next).or(best);
        if did.is_some() { break did; }
    };
    if options.has("--why") {
        print!("{}", did.as_deref().unwrap_or("the builders were not done in time\n"));
    }
    let Some(best) = best else { return println!("nothing found without those blocks") };
    let mut loads = best.loads();
    loads.sort_by(|a, b| b.cmp(a));
    let words: Vec<String> = best.world.segments.iter().map(|w| (0..w.c).map(|t| if w.goes(t) { '1' } else { '0' }).collect()).collect();
    println!("PL {} {} loads {loads:?} {} problems {words:?}", loads[0], verdict(&best), best.problems().len());
    if let Some(out) = options.maybe(3) { save(&best, out); }
}
