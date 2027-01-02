//! What is common to the diagonal tools: find what starts a machine, its push limits and directions, and what its pistons move.
//! Nothing here assumes a direction of flight: a displacement is any vector, as `jsim::fate` gives it.
use jsim::{fate, Block, Fate, Machine, Pos, Sim, Stroke, Trigger};
use std::collections::BTreeMap;

/// A way to start a machine and where it then flies.
#[derive(Clone, Debug)]
pub struct Start {
    pub triggers: Vec<(i32, Trigger)>,
    pub period: i32,
    pub by: Pos,
}

/// `machine` at rest, started with these triggers (the first number: after so many ticks).
pub fn with(machine: &Machine, triggers: &[(i32, Trigger)]) -> Machine {
    let mut m = Machine { blocks: machine.blocks.clone(), ..Machine::default() };
    for (at, t) in triggers {
        if *at == 0 { m.start.push(t.clone()) } else { m.later.push((*at, t.clone())) }
    }
    m
}

/// All that one player action can do to one block of the machine.
pub fn singles(machine: &Machine) -> Vec<Trigger> {
    let mut out = vec![];
    for &(p, b) in &machine.blocks {
        match b {
            Block::Observer { .. } => out.push(Trigger::Update(p)),
            Block::Piston { .. } => out.extend([Trigger::Update(p), Trigger::Extend(p), Trigger::Power(p, 0), Trigger::Power(p, 2)]),
            _ => {}
        }
    }
    // A player places a block in the cell that an observer watches (and may break it again): the observer sees it, and all around that cell get updates.
    let full: std::collections::HashSet<Pos> = machine.blocks.iter().map(|b| b.0).collect();
    for &(p, b) in &machine.blocks {
        if let Block::Observer { looks, .. } = b {
            let front = jsim::step(p, looks);
            if !full.contains(&front) { out.push(Trigger::Poke(front, Some(Block::Glass))); }
        }
    }
    // A redstone block placed for one tick in a free cell beside a piston.
    let taken: std::collections::HashSet<Pos> = machine.blocks.iter().map(|b| b.0).collect();
    let mut free: Vec<Pos> = machine.blocks.iter().filter(|b| matches!(b.1, Block::Piston { .. })).flat_map(|b| (0..6).map(|d| jsim::step(b.0, d))).filter(|p| !taken.contains(p)).collect();
    free.sort_unstable();
    free.dedup();
    out.extend(free.into_iter().map(Trigger::Pulse));
    out
}

/// The starts that make it fly, one for each displacement. `pairs`: also two triggers, up to so many ticks apart.
pub fn starts(sim: &mut Sim, machine: &Machine, limit: usize, pairs: Option<i32>) -> Vec<Start> {
    let mut found: BTreeMap<Pos, Start> = BTreeMap::new();
    let one = singles(machine);
    let try_one = |sim: &mut Sim, triggers: Vec<(i32, Trigger)>, found: &mut BTreeMap<Pos, Start>| {
        if let Fate::Flies { period, by, .. } = fate(sim, &with(machine, &triggers), limit, 600, 20) {
            found.entry(by).or_insert(Start { triggers, period, by });
        }
    };
    for t in &one { try_one(sim, vec![(0, t.clone())], &mut found); }
    if let Some(gap) = pairs {
        {
            for (i, a) in one.iter().enumerate() {
                for (j, b) in one.iter().enumerate() {
                    for d in 0..=gap {
                        if i != j && (d > 0 || i < j) { try_one(sim, vec![(0, a.clone()), (d, b.clone())], &mut found); }
                    }
                }
            }
        }
    }
    found.into_values().collect()
}

/// Which of the push limits `from..=to` this start flies with, the same way.
pub fn limits(sim: &mut Sim, machine: &Machine, start: &Start, from: usize, to: usize) -> Vec<usize> {
    let m = with(machine, &start.triggers);
    (from..=to).filter(|&l| matches!(fate(sim, &m, l, 1500, 60), Fate::Flies { by, .. } if by == start.by)).collect()
}

/// The strokes of the first `ticks` ticks, with their tick.
pub fn strokes(sim: &mut Sim, machine: &Machine, limit: usize, ticks: i32) -> Vec<(i32, Stroke)> {
    let mut out = vec![];
    if sim.start(machine, limit).is_err() { return out; }
    for t in 1..=ticks {
        if sim.tick().is_err() { break; }
        out.extend(sim.strokes().into_iter().map(|s| (t, s)));
    }
    out
}

pub fn count(machine: &Machine, which: impl Fn(Block) -> bool) -> usize {
    machine.blocks.iter().filter(|b| which(b.1)).count()
}

/// All 48 ways to turn and mirror a machine (also upside down and on its side), each with its name, e.g. "x<-+z": the new x is the old z.
pub fn orientations(machine: &Machine) -> Vec<(String, Machine)> {
    let mut out = vec![];
    for perm in [[0, 1, 2], [2, 1, 0], [1, 0, 2], [0, 2, 1], [1, 2, 0], [2, 0, 1]] {
        for signs in 0..8 {
            let sign = |a: usize| if signs >> a & 1 == 1 { -1 } else { 1 };
            let map = move |p: Pos| [0, 1, 2].map(|a| sign(a) * p[perm[a]]);
            let dir = move |d: u8| {
                let new = map(jsim::STEP[d as usize]);
                jsim::STEP.iter().position(|s| *s == new).expect("a direction") as u8
            };
            let name = (0..3).map(|a| format!("{}{}", if sign(a) < 0 { '-' } else { '+' }, ['x', 'y', 'z'][perm[a]])).collect::<String>();
            out.push((name, machine.mapped(map, dir)));
        }
    }
    out
}

/// A small random number generator, so that no crate is needed.
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    pub fn below(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
    pub fn of<T: Copy>(&mut self, list: &[T]) -> T { list[self.below(list.len())] }
}

/// How far one update to an observer gets, for any speed and direction: the strokes of at least 4 blocks in a row that never go back on an axis
/// (at most `cap`), the signs of the axes, and 0 strokes beyond 3 if the machine has come apart.
pub fn progress(sim: &mut Sim, m: &Machine, observer: Pos, limit: usize, cap: u32) -> (u32, [i32; 3]) {
    let (mut n, mut way, mut idle) = (0, [0i32; 3], 0);
    if sim.start(&with(m, &[(0, Trigger::Update(observer))]), limit).is_err() { return (0, way); }
    'run: for _ in 0..8 * cap {
        if sim.tick().is_err() { break; }
        idle += 1;
        for s in sim.strokes() {
            if s.blocks.len() < 4 { continue; }
            let step = jsim::STEP[s.face as usize].map(|v| if s.extends { v } else { -v });
            if (0..3).any(|a| step[a] * way[a] < 0) { break 'run; }
            for a in 0..3 { if step[a] != 0 { way[a] = step[a]; } }
            n += 1;
            idle = 0;
        }
        if n >= cap || idle > 24 || sim.quiet() { break; }
    }
    if n > 3 {
        let size = |cells: &[Pos], a: usize| cells.iter().map(|c| c[a]).max().unwrap_or(0) - cells.iter().map(|c| c[a]).min().unwrap_or(0);
        let before: Vec<Pos> = m.blocks.iter().map(|b| b.0).collect();
        let after: Vec<Pos> = sim.cells().iter().map(|c| c.at).collect();
        if (0..3).any(|a| size(&after, a) > size(&before, a) + 3) { n = 3; }
    }
    (n, way)
}

/// One flight: the observer that starts it, where it goes in one period and how long that is.
#[derive(Clone, Copy, Debug)]
pub struct Flight { pub observer: Pos, pub by: Pos, pub period: i32 }

/// What `fate` says of every observer whose update gets at least `enough` strokes.
pub fn judge(sim: &mut Sim, m: &Machine, limit: usize, enough: u32) -> Vec<Flight> {
    let observers: Vec<Pos> = m.blocks.iter().filter(|b| matches!(b.1, Block::Observer { .. })).map(|b| b.0).collect();
    observers.into_iter().filter_map(|o| {
        if progress(sim, m, o, limit, enough).0 < enough { return None; }
        match fate(sim, &with(m, &[(0, Trigger::Update(o))]), limit, 900, 12) { Fate::Flies { by, period, .. } => Some(Flight { observer: o, by, period }), _ => None }
    }).collect()
}

/// The shape of a direction, without its signs and size: [0,0,1] straight, [0,1,1] diagonal, [1,1,1] spatial, anything else is odd.
pub fn shape(by: Pos) -> Pos {
    let mut a = by.map(i32::abs);
    a.sort_unstable();
    let gcd = |mut x: i32, mut y: i32| { while y != 0 { (x, y) = (y, x % y); } x };
    let g = gcd(gcd(a[0], a[1]), a[2]).max(1);
    a.map(|v| v / g)
}

/// Keeps what is worth keeping of a machine's flights in `out`: two-way diagonals (bi2, bi3) and odd directions. One file for each kind
/// of thing, direction shape, number of blocks and period, and at most 400 in all.
pub struct Found { out: String, limit: usize, seen: std::sync::Mutex<std::collections::HashSet<String>> }
impl Found {
    pub fn new(out: &str, limit: usize) -> Self {
        std::fs::create_dir_all(out).expect("the folder for what is found");
        Found { out: out.into(), limit, seen: std::sync::Mutex::default() }
    }
    pub fn count(&self) -> usize { self.seen.lock().unwrap().len() }
    pub fn record(&self, m: &Machine, flights: &[Flight]) {
        let mut kinds: Vec<(String, Flight, Option<Flight>)> = vec![];
        for (i, a) in flights.iter().enumerate() {
            let sh = shape(a.by);
            if sh != [0, 0, 1] && sh != [0, 1, 1] && sh != [1, 1, 1] { kinds.push((format!("odd{}{}{}", sh[2], sh[1], sh[0]), *a, None)); }
            for b in &flights[i + 1..] {
                if sh != [0, 0, 1] && (0..3).all(|k| a.by[k] == -b.by[k]) { kinds.push((format!("bi{}", sh.iter().filter(|v| **v != 0).count()), *a, Some(*b))); }
            }
        }
        for (kind, a, b) in kinds {
            let name = format!("{kind}_pl{}_{}b_{}gt", self.limit, m.blocks.len(), a.period);
            let mut seen = self.seen.lock().unwrap();
            if seen.len() >= 400 || !seen.insert(name.clone()) { continue; }
            let back = b.map_or(String::new(), |b| format!(", {:?} from update {:?}", b.by, b.observer));
            std::fs::write(format!("{}/{name}.txt", self.out), format!("# flies {:?} from update {:?}{back}, {} gt, at push limit {}\n{}", a.by, a.observer, a.period, self.limit, m.write())).expect("write");
            println!("FOUND {name}: {:?}{back}", a.by);
        }
    }
}
