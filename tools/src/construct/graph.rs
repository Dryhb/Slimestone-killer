//! Graphs as text, from there to a flyer, and the search for light ones.
//!
//! "A>B 3": pistons that A carries push B 3 times per cycle. "B<A 1": pistons that B carries pull A once. "A-dot1", "C-dot1", "dot1>B 3": A or C
//! may bring them.
use super::build::{self, Mixer};
use super::estimate::{estimate, Edge, Estimate, Graph, Wish};
use super::layout::Layout;
use super::physics::{BUSY, MOVE, OUT};
use super::plan::Plan;
use super::timing::Timing;
use std::collections::{BTreeMap, HashSet};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The fastest cycle that segments with so many moves may have.
pub fn usual_cycle(moves: f64) -> f64 {
    f64::from(MOVE) * (moves - 1e-6).ceil() + f64::from(OUT + BUSY)
}

/// The cycles to try when none is given, the fastest first. Nothing waits in the game: a cycle is as long as its pistons and observers take, one after the
/// other, so a graph may fly in 10 gt and in 14, and not in between. Starts at 3m + 3 (pulses of no ticks with updaters).
pub fn cycles(moves: f64) -> impl Iterator<Item = f64> {
    let first = f64::from(MOVE) * (moves - 1e-6).ceil() + f64::from(MOVE);
    (0..16).map(move |more| first + f64::from(more))
}

/// A graph out of arrows like "A>B 3", and the names of its segments. `cycle`: in gt, or else the usual one.
pub fn read<'a>(arrows: impl IntoIterator<Item = &'a str>, cycle: Option<f64>) -> Result<(Graph, Vec<String>), String> {
    let (mut names, mut dots): (Vec<String>, Vec<String>) = (vec![], vec![]);
    let is_dot = |name: &str| name.strip_prefix("dot").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    let mut all: Vec<(String, char, String, f64)> = vec![];
    for line in arrows.into_iter().flat_map(|text| text.split(',')).map(str::trim).filter(|line| !line.is_empty()) {
        let bad = || format!("bad arrow: {line}");
        let at = line.find(['>', '<', '-']).ok_or_else(bad)?;
        let (from, sign, rest) = (line[..at].trim(), line[at..].chars().next().ok_or_else(bad)?, line[at + 1..].trim());
        let (to, moves) = rest.split_once(' ').unwrap_or((rest, "1"));
        let moves: f64 = moves.trim().parse().map_err(|_| bad())?;
        let good = |name: &str| !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
        if !good(from) || !good(to) || from == to || moves <= 0.0 || if sign == '-' { is_dot(from) || !is_dot(to) } else { is_dot(to) } {
            return Err(bad());
        }
        for name in [from, to] {
            let list = if is_dot(name) { &mut dots } else { &mut names };
            if !list.iter().any(|one| one == name) { list.push(name.into()); }
        }
        all.push((from.into(), sign, to.into(), moves));
    }
    names.sort();
    let number = |name: &String| names.iter().position(|one| one == name).or_else(|| Some(names.len() + dots.iter().position(|one| one == name)?)).expect("every name is known");
    let mut graph = Graph { count: names.len(), dots: vec![Default::default(); dots.len()], ..Graph::default() };
    let mut sums: BTreeMap<(usize, usize, bool), f64> = BTreeMap::new();
    for (from, sign, to, moves) in &all {
        let (src, dst) = (number(from), number(to));
        if *sign == '-' { graph.dots[dst - names.len()].add(src) } else { *sums.entry((src, dst, *sign == '<')).or_default() += moves }
    }
    graph.arrows = sums.into_iter().map(|((src, dst, pull), moves)| Edge { src, dst, pull, moves }).collect();
    let got = |i: usize| graph.arrows.iter().filter(|e| e.dst == i).map(|e| e.moves).sum::<f64>();
    graph.moves = (0..graph.count).map(got).fold(0.0, f64::max);
    graph.cycle = cycle.unwrap_or_else(|| usual_cycle(graph.moves));
    // All in one piece?
    let mut piece: Vec<usize> = (0..graph.count + dots.len()).collect();
    let lines = graph.dots.iter().enumerate().flat_map(|(k, dot)| dot.iter().map(|s| (s, graph.count + k)).collect::<Vec<_>>());
    for (a, b) in graph.arrows.iter().map(|e| (e.src, e.dst)).chain(lines.collect::<Vec<_>>()) {
        let (a, b) = (piece[a], piece[b]);
        piece.iter_mut().filter(|p| **p == b).for_each(|p| *p = a);
    }
    if graph.count == 0 || piece.iter().any(|p| *p != piece[0]) {
        return Err("a graph has to be in one piece".into());
    }
    Ok((graph, names))
}

/// The arrows of a graph as text, with these names or else letters.
pub fn write(graph: &Graph, names: &[String]) -> String {
    let name = |i: usize| if i >= graph.count { format!("dot{}", i - graph.count + 1) } else { names.get(i).cloned().unwrap_or_else(|| letter(i)) };
    let lines = graph.dots.iter().enumerate().flat_map(|(k, dot)| dot.iter().map(|s| format!("{}-dot{}", name(s), k + 1)).collect::<Vec<_>>());
    let arrows = graph.arrows.iter().map(|e| format!("{}{}{} {}", name(e.src), if e.pull { '<' } else { '>' }, name(e.dst), e.moves));
    lines.collect::<Vec<_>>().into_iter().chain(arrows).collect::<Vec<_>>().join(", ")
}

fn letter(i: usize) -> String {
    if i < 26 { char::from(b'A' + i as u8).to_string() } else { format!("S{i}") }
}

/// So many timings that turn out impossible to build are left out before it gives up.
const AVOID: usize = 5;

/// What became of a graph.
pub struct Made {
    pub estimate: Estimate,
    pub timing: Option<Timing>,
    pub layout: Option<Layout>,
    /// Why there is no layout.
    pub why: Option<String>,
}

/// Estimates a graph and builds it. A timing that turns out impossible to build is left out, and the next best one is taken. `build`: makes a flyer for a
/// plan, if it can.
pub fn construct(graph: &Graph, steps: Option<usize>, build: &dyn Fn(&Plan) -> Option<Layout>) -> Made {
    let mut wish = Wish { steps, ..Wish::default() };
    let first = estimate(graph, &wish);
    construct_from(graph, first, &mut wish, AVOID, build).0
}

/// Like `construct`, reusing an already-computed `first` estimate and capping retries at `avoid`.
/// Also returns the `Plan` that produced the layout so callers don't rebuild it.
fn construct_from(graph: &Graph, first: Estimate, wish: &mut Wish, avoid: usize, build: &dyn Fn(&Plan) -> Option<Layout>) -> (Made, Option<Plan>) {
    let mut current = first;
    loop {
        let Ok(schedule) = &current.timing else {
            let why = format!("no timing: {:?}", current.timing.as_ref().err().map(|failed| failed.reason).expect("it failed"));
            return (Made { estimate: current, timing: None, layout: None, why: Some(why) }, None);
        };
        let (timing, words) = (schedule.timing(graph), schedule.words.iter().map(|w| w.moves.clone()).collect());
        let (layout, plan, why) = match Plan::new(&timing) {
            Err(why) => (None, None, Some(why)),
            Ok(plan) => match build(&plan) {
                None => (None, None, Some("nothing found".into())),
                Some(layout) => (Some(layout), Some(plan), None),
            },
        };
        if why.is_none() || wish.avoid.len() >= avoid {
            return (Made { estimate: current, timing: Some(timing), layout, why }, plan);
        }
        wish.avoid.push(words);
        current = estimate(graph, wish);
    }
}

/// Per segment its moves: who brings the piston for each, and whether that pulls.
type Into = Vec<Vec<(usize, bool)>>;

fn graph(into: &Into, moves: usize, cycle: f64) -> Graph {
    let mut count: BTreeMap<(usize, usize, bool), f64> = BTreeMap::new();
    for (dst, &(src, pull)) in into.iter().enumerate().flat_map(|(dst, list)| list.iter().map(move |one| (dst, one))) {
        *count.entry((src, dst, pull)).or_default() += 1.0;
    }
    Graph { count: into.len(), arrows: count.into_iter().map(|((src, dst, pull), moves)| Edge { src, dst, pull, moves }).collect(), dots: vec![], moves: moves as f64, cycle }
}

fn moves_into(graph: &Graph) -> Into {
    let mut into = vec![vec![]; graph.count];
    for e in &graph.arrows { (0..e.moves as usize).for_each(|_| into[e.dst].push((e.src, e.pull))); }
    into
}

/// Is it in one piece? Otherwise it would be several machines that have nothing to do with each other.
fn whole(into: &Into) -> bool {
    let mut piece: Vec<usize> = (0..into.len()).collect();
    for (dst, &(src, _)) in into.iter().enumerate().flat_map(|(dst, list)| list.iter().map(move |one| (dst, one))) {
        let (a, b) = (piece[src], piece[dst]);
        piece.iter_mut().filter(|p| **p == a).for_each(|p| *p = b);
    }
    piece.iter().all(|&p| p == piece[0])
}

/// The same for the same graph, however its segments are named (nearly always: it does not try all names).
fn shape(into: &Into) -> Vec<u64> {
    let mix = |a: u64, b: u64| Mixer(a.rotate_left(21) ^ b).below(1 << 31) as u64;
    let mut look = vec![1u64; into.len()];
    for _ in 0..into.len() + 1 {
        look = (0..into.len()).map(|s| {
            let sum = |list: &mut dyn Iterator<Item = u64>| list.fold(0u64, u64::wrapping_add);
            let own = sum(&mut into[s].iter().map(|&(src, pull)| mix(look[src], 2 + u64::from(pull))));
            let brings = sum(&mut into.iter().enumerate().flat_map(|(dst, list)| list.iter().filter(|one| one.0 == s).map(move |one| (dst, one.1))).map(|(dst, pull)| mix(look[dst], 4 + u64::from(pull))));
            mix(mix(look[s], own), brings)
        }).collect();
    }
    look.sort_unstable();
    look
}

/// How a search for graphs goes.
pub struct Evolve {
    pub moves: usize,
    pub cycle: f64,
    /// The fewest and the most segments.
    pub segments: (usize, usize),
    pub seconds: f64,
    /// Leaves out graphs whose estimate is more than this above the best flyer.
    pub slack: f64,
    pub seed: u64,
    /// Graphs that are built at the same time.
    pub workers: usize,
}

/// A graph that was built. `loads`: the heaviest segment first.
#[derive(Clone)]
pub struct Bred {
    pub graph: Graph,
    pub loads: Vec<usize>,
    pub layout: Layout,
}

fn energy(loads: &[usize]) -> f64 {
    let of = |load: usize| 2f64.powi(load as i32);
    loads.iter().map(|&load| of(load)).sum::<f64>() / loads.len() as f64 + of(loads[0])
}

/// What the workers of a search share.
struct Pool {
    seen: HashSet<Vec<u64>>,
    /// The lightest flying graphs first.
    all: Vec<(f64, Into, Vec<usize>)>,
    /// Graphs that found a timing (even if not yet built into a flyer), used as seeds while `all` is empty.
    timed: Vec<(f64, Into)>,
    todo: Vec<Into>,
    mixer: Mixer,
    count: Count,
}

/// What a search did: graphs that it looked at, that were built, and flyers that the engine did not like although the tables did.
#[derive(Clone, Default)]
pub struct Count {
    pub looked: usize,
    pub built: usize,
    pub broken: Vec<Layout>,
}

impl Pool {
    /// One of the light ones with some moves given to another segment, or turned from a push into a pull.
    fn change(&mut self, (least, most): (usize, usize), moves: usize) -> Option<Into> {
        let mixer = &mut self.mixer;
        let mut into = if self.all.is_empty() && (self.timed.is_empty() || mixer.below(3) == 0) {
            // Nothing works so far: anything.
            let n = least + mixer.below(most + 1 - least);
            (0..n).map(|dst| (0..moves).map(|_| ((dst + 1 + mixer.below(n - 1)) % n, mixer.below(2) == 0)).collect()).collect()
        } else if self.all.is_empty() {
            let chance = (1 + mixer.below(1 << 20)) as f64 / f64::from(1 << 20);
            self.timed[((-chance.ln() * 4.0) as usize).min(self.timed.len() - 1)].1.clone()
        } else {
            let chance = (1 + mixer.below(1 << 20)) as f64 / f64::from(1 << 20);
            self.all[((-chance.ln() * 6.0) as usize).min(self.all.len() - 1)].1.clone()
        };
        for _ in 0..=mixer.below(3) {
            let n = into.len();
            let (what, y, k) = (mixer.below(10), mixer.below(n), mixer.below(moves));
            match what {
                // A copy of a segment, that takes over some of what the first one brings.
                0 if n < most => {
                    into.push(into[y].clone());
                    into.iter_mut().flatten().for_each(|one| if one.0 == y && mixer.below(2) == 1 { one.0 = n });
                }
                // A segment less: others bring its pistons.
                1 if n > least => {
                    into.remove(y);
                    into.iter_mut().flatten().for_each(|one| if one.0 == y { one.0 = mixer.below(n - 1) } else if one.0 > y { one.0 -= 1 });
                }
                0..4 => into[y][k].1 ^= true,
                4 => {
                    let (z, j) = (mixer.below(n), mixer.below(moves));
                    let (one, other) = (into[y][k].0, into[z][j].0);
                    (into[y][k].0, into[z][j].0) = (other, one);
                }
                _ => into[y][k].0 = mixer.below(n),
            }
            let n = into.len();
            for (at, list) in into.iter_mut().enumerate() {
                list.iter_mut().filter(|one| one.0 == at).for_each(|one| one.0 = (at + 1 + mixer.below(n - 1)) % n);
            }
        }
        Some(into)
    }

    fn next(&mut self, rules: &Evolve) -> Option<Into> {
        (0..2000).find_map(|_| {
            let into = if let Some(first) = self.todo.pop() { first } else { self.change(rules.segments, rules.moves)? };
            // Every segment must bring a piston, else it is dead weight.
            let fine = (0..into.len()).all(|x| into.iter().flatten().any(|one| one.0 == x));
            (fine && whole(&into) && self.seen.insert(shape(&into))).then_some(into)
        })
    }
}

/// What became of a graph that a search looked at: "no timing", "too heavy" (by the estimate, so it was not built), "not built", "broken" or "flies".
pub struct Seen<'a> {
    pub graph: &'a Graph,
    /// The push limit that the estimate gives.
    pub guess: Option<f64>,
    pub result: &'static str,
    pub layout: Option<&'a Layout>,
}

/// Looks for light flyers by changing graphs: every graph is judged by the flyer, not by the estimate. `found` gets every one that is lighter than all before.
/// `each` gets every graph. Returns the best one and what it did.
pub fn evolve(rules: &Evolve, start: &[Graph], found: &(dyn Fn(&Bred) + Sync), each: &(dyn Fn(&Seen) + Sync)) -> (Option<Bred>, Count) {
    let end = Instant::now() + Duration::from_secs_f64(rules.seconds);
    let pool = Mutex::new(Pool { seen: HashSet::new(), all: vec![], timed: vec![], todo: start.iter().map(moves_into).collect(), mixer: Mixer(rules.seed << 32), count: Count::default() });
    let best: Mutex<Option<Bred>> = Mutex::new(None);
    let work = || while Instant::now() < end {
        let (into, good) = {
            let mut p = pool.lock().unwrap();
            let Some(into) = p.next(rules) else { return };
            let good = p.all.first().map_or(99, |one| one.2[0]);
            p.count.looked += 1;
            (into, good)
        };
        let graph = graph(&into, rules.moves, rules.cycle);
        let mut wish = Wish { steps: Some(20_000), ..Wish::default() };
        let quick = estimate(&graph, &wish);
        let guess = quick.timing.is_ok().then(|| quick.sizes.pl());
        let tell = |result, layout| each(&Seen { graph: &graph, guess, result, layout });
        let Some(pl) = guess else { tell("no timing", None); continue };
        {
            let mut p = pool.lock().unwrap();
            let at = p.timed.partition_point(|one| one.0 <= pl);
            if at < 64 {
                p.timed.insert(at, (pl, into.clone()));
                p.timed.truncate(64);
            }
        }
        if pl > good as f64 + rules.slack {
            tell("too heavy", None);
            continue;
        }
        // Try at most 2 schedules during search (1 if already heavier than the current best).
        let avoid = if pl <= good as f64 { 2 } else { 1 };
        let (made, built_plan) = construct_from(&graph, quick, &mut wish, avoid, &|plan| {
            let zero = plan.world.pistons.iter().any(|p| p.roles.iter().any(|r| r.shots.iter().any(|s| s.zero())));
            let div = if zero { 4 } else { 12 };
            build::build(plan, build::usual_steps(plan) / div, 1, None)
        });
        let Some(mut layout) = made.layout else { tell("not built", None); continue };
        if layout.limit() <= good + 1 && Instant::now() < end {
            if let Some(plan) = built_plan.as_ref() {
                let more = build::build(plan, build::usual_steps(plan), 2, Some(&layout));
                layout = more.filter(|more| more.limit() <= layout.limit()).unwrap_or(layout);
            }
        }
        // Only what really flies counts.
        let broken = layout.broken().is_some();
        tell(if broken { "broken" } else { "flies" }, Some(&layout));
        let mut pool_now = pool.lock().unwrap();
        pool_now.count.built += 1;
        if broken {
            pool_now.count.broken.push(layout);
            continue;
        }
        drop(pool_now);
        let mut loads = layout.loads();
        loads.sort_unstable_by(|a, b| b.cmp(a));
        let price = energy(&loads);
        let mut pool = pool.lock().unwrap();
        let first = pool.all.first().is_none_or(|one| price < one.0);
        let at = pool.all.partition_point(|one| one.0 <= price);
        pool.all.insert(at, (price, into, loads.clone()));
        if first {
            let new = Bred { graph, loads, layout };
            found(&new);
            *best.lock().unwrap() = Some(new);
        }
    };
    std::thread::scope(|scope| (0..rules.workers).for_each(|_| { scope.spawn(work); }));
    (best.into_inner().unwrap(), pool.into_inner().unwrap().count)
}
