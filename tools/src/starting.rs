//! Looks further for what starts a machine, when no single update, pulse or poke does (`entry::measure`): several pistons in an order, pulses
//! one after another, and other push limits than a high one, as some machines only work because a stroke is too heavy for them.
use jsim::{Block, Machine, Pos, Sim, Trigger};

/// The push limits that are tried. First all starts with the game's own and a high one, so that a lower one is only taken if these do not do.
const PASSES: [&[usize]; 2] = [&[12, 64], &[11, 10, 9, 8, 7, 6, 5, 4, 3, 14, 16, 20, 24, 28, 32, 40, 48]];
/// The most work in a pass: ticks times blocks. Counted, not timed, so that the same file always gets the same answer.
const WORK: u64 = 250_000_000;
/// The most starts that get away which are looked at closely, as that costs much more.
const LOOKS: u32 = 40;
/// Ticks to get away from where it was, and how long it may stand still in them.
const TICKS: i32 = 240;
const IDLE: i32 = 40;
/// So far, in blocks, has its middle to go.
const FAR: f64 = 6.0;

/// What is done to a machine, and after how many ticks.
pub type Start = Vec<(i32, Trigger)>;

/// The same machine with this done to it.
fn started(machine: &Machine, start: &Start) -> Machine {
    let mut later: Vec<_> = start.iter().filter(|t| t.0 > 0).cloned().collect();
    later.sort_by_key(|t| t.0);
    Machine { blocks: machine.blocks.clone(), start: start.iter().filter(|t| t.0 == 0).map(|t| t.1.clone()).collect(), later }
}

fn middle(at: impl Iterator<Item = Pos>) -> [f64; 2] {
    let (sum, n) = at.fold(([0.0; 2], 0.0), |(s, n), p| ([s[0] + f64::from(p[0]), s[1] + f64::from(p[2])], n + 1.0));
    [sum[0] / n, sum[1] / n]
}

/// Does it get away? Much cheaper than watching it, and nearly every start fails here.
fn travels(sim: &mut Sim, machine: &Machine, limit: usize, work: &mut u64) -> bool {
    let from = middle(machine.blocks.iter().map(|b| b.0));
    let (mut ticks, mut last) = (0, 0);
    let ran = sim.start(machine, limit).is_ok();
    while ran && ticks < TICKS && ticks - last < IDLE && sim.tick().is_ok() {
        ticks += 1;
        if sim.strokes().iter().any(|s| !s.blocks.is_empty()) {
            last = ticks;
        }
    }
    *work += (ticks as u64 + 10) * machine.blocks.len() as u64;
    // Still at work at the end, and away from where it was.
    ran && ticks - last < IDLE && {
        let now = middle(sim.cells().iter().map(|c| c.at));
        (now[0] - from[0]).abs() + (now[1] - from[1]).abs() >= FAR
    }
}

/// What is tried, the likelier and fewer first.
fn stages(machine: &Machine) -> [Box<dyn Iterator<Item = Start>>; 4] {
    let of = |want: fn(Block) -> bool| -> Vec<Pos> { machine.blocks.iter().filter(|b| want(b.1)).map(|b| b.0).collect() };
    let pistons = of(|b| matches!(b, Block::Piston { .. }));
    let observers = of(|b| matches!(b, Block::Observer { .. }));
    // One thing: an observer fires, or a piston has power for a moment or longer.
    let one: Vec<Start> = observers.iter().map(|&o| vec![(0, Trigger::Fire(o))])
        .chain(pistons.iter().flat_map(|&p| [0, 1, 2, 3, 4, 6].map(|k| vec![(0, Trigger::Power(p, k))])))
        .chain(pistons.iter().map(|&p| vec![(0, Trigger::Extend(p))]))
        .collect();
    // Two or three pistons told at once, in an order.
    let p = pistons.clone();
    let two = (0..p.len()).flat_map(move |i| {
        let p = p.clone();
        (0..p.len()).filter(move |&j| j != i).map(move |j| vec![(0, Trigger::Update(p[i])), (0, Trigger::Update(p[j]))])
    });
    let p = pistons.clone();
    let three = (0..p.len()).flat_map(move |i| {
        let p = p.clone();
        (0..p.len()).filter(move |&j| j != i).flat_map(move |j| {
            let p = p.clone();
            (0..p.len()).filter(move |&k| k != i && k != j).map(move |k| vec![(0, Trigger::Update(p[i])), (0, Trigger::Update(p[j])), (0, Trigger::Update(p[k]))])
        })
    });
    // Two pulses one after the other.
    let p = pistons;
    let pulses = (0..p.len()).flat_map(move |i| {
        let p = p.clone();
        (0..p.len()).flat_map(move |j| {
            let (a, b) = (p[i], p[j]);
            [1, 2, 3, 4, 6].into_iter().flat_map(move |after| [0, 2, 4].into_iter().flat_map(move |k| [0, 2].map(move |l| vec![(0, Trigger::Power(a, k)), (after, Trigger::Power(b, l))])))
        })
    });
    [Box::new(one.into_iter()), Box::new(two), Box::new(three), Box::new(pulses)]
}

/// The first machine that gets away and that `good` accepts, with one of the simple starts or with a longer one.
pub fn search<T>(machine: &Machine, simple: Vec<Start>, mut good: impl FnMut(&Machine, usize) -> Option<T>) -> Option<T> {
    let [one, two, three, pulses] = stages(machine);
    // A long stage is cut off, so that the later ones and all limits still get their turn.
    let stages: [Vec<Start>; 4] = [simple.into_iter().chain(one).take(4000).collect(), two.take(4000).collect(), three.take(4000).collect(), pulses.take(4000).collect()];
    let sim = &mut Sim::new();
    for limits in PASSES {
        let (mut work, mut looks) = (0, 0);
        'pass: for stage in &stages {
            for &limit in limits {
                for start in stage {
                    if work > WORK || looks == LOOKS {
                        break 'pass;
                    }
                    let tried = started(machine, start);
                    if travels(sim, &tried, limit, &mut work) {
                        looks += 1;
                        if let Some(found) = good(&tried, limit) {
                            return Some(found);
                        }
                    }
                }
            }
        }
    }
    None
}
