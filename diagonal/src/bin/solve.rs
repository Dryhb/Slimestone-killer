//! solve [--plan 0..12] [--seconds 600] [--threads 10] [--observers 3] [--out DIR] : geometry first.
//! Who moves when is fixed (as in FM-2041, six strokes a period): half S pushes half H (+z), H pulls S (+x), S pushes H (+y), H pulls S (+z),
//! S pushes H (+x), H pulls S (+y). Flying back is the same geometry in reverse. Stage 1 places 3 sticky pistons and slime for each half so that
//! every stroke moves its whole half and nothing else (a count of broken rules is brought to 0). Stage 2 places the observers and asks the engine.
//! --control FILE: stage 2 only, on the pistons and glue of FILE (it must find fm2041 again).
use diagonal::*;
use jsim::{Block, Machine, Pos, Sim, Trigger};

/// Who moves where: strokes 0, 2, 4 take half H south, up, east (or down for up); strokes 1, 3, 5 take half S the same three ways
/// in the order that the plan says. FM-2041 is the order east, south, up; bi13 is south, up, east (each pull goes the way of the push before it).
#[derive(Clone, Copy)]
struct Plan { way: [u8; 6], oh: [Pos; 6], os: [Pos; 6] }
impl Plan {
    /// One of 12: the 6 orders, up and down.
    fn new(n: usize) -> Self {
        let up = if n < 6 { 1 } else { 0 };
        let s = [[5, 3, 1], [3, 1, 5], [1, 5, 3], [5, 1, 3], [3, 5, 1], [1, 3, 5]][n % 6].map(|d| if d == 1 { up } else { d });
        let way = [3, s[0], up, s[1], 5, s[2]];
        let (mut oh, mut os, mut h, mut sp) = ([[0; 3]; 6], [[0; 3]; 6], [0; 3], [0; 3]);
        for k in 0..6 {
            (oh[k], os[k]) = (h, sp);
            if k % 2 == 0 { h = add(h, jsim::STEP[way[k] as usize]); } else { sp = add(sp, jsim::STEP[way[k] as usize]); }
        }
        Plan { way, oh, os }
    }
    /// The face of the piston of stroke k: it pushes on even strokes and pulls on odd ones.
    fn face(&self, k: usize) -> u8 { if k % 2 == 0 { self.way[k] } else { self.way[k] ^ 1 } }
}
const S: usize = 0;
const H: usize = 1;

fn add(a: Pos, b: Pos) -> Pos { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: Pos, b: Pos) -> Pos { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }

/// A half: its pistons in the order of its strokes (S: 0, 2, 4; H: 1, 3, 5), its glue and its other blocks.
#[derive(Clone)]
struct Half { pistons: [Pos; 3], glue: Vec<Pos>, observers: Vec<(Pos, u8)>, honey: bool }
impl Half {
    fn blocks(&self) -> impl Iterator<Item = Pos> + '_ { self.pistons.iter().copied().chain(self.glue.iter().copied()).chain(self.observers.iter().map(|o| o.0)) }
    fn has(&self, p: Pos) -> bool { self.blocks().any(|b| b == p) }
}

/// The cells of a half as bits, 16 on each side (places wrap around: they stay far below that apart).
struct Grid([u64; 64]);
impl Grid {
    fn bit(p: Pos) -> (usize, u64) { let i = (p[0] & 15) as usize | ((p[1] & 15) as usize) << 4 | ((p[2] & 15) as usize) << 8; (i >> 6, 1 << (i & 63)) }
    fn new(cells: impl Iterator<Item = Pos>) -> Self { let mut g = Grid([0; 64]); for p in cells { let (w, b) = Grid::bit(p); g.0[w] |= b; } g }
    fn has(&self, p: Pos) -> bool { let (w, b) = Grid::bit(p); self.0[w] & b != 0 }
}

/// How many rules are broken. 0: every stroke moves its half and only that.
fn broken(plan: &Plan, halves: &[Half; 2]) -> u32 { check(plan, halves).iter().sum() }
/// The broken rules by stroke and kind: overlap, the piston's grip, the other pistons, glue that touches, blocks left behind.
fn check(plan: &Plan, halves: &[Half; 2]) -> [u32; 30] {
    let mut bad = [0u32; 30];
    let all: [Vec<Pos>; 2] = [halves[0].blocks().collect(), halves[1].blocks().collect()];
    let grids: [Grid; 2] = [Grid::new(all[0].iter().copied()), Grid::new(all[1].iter().copied())];
    let glued: [Grid; 2] = [Grid::new(halves[0].glue.iter().copied()), Grid::new(halves[1].glue.iter().copied())];
    let pistoned: [Grid; 2] = [Grid::new(halves[0].pistons.iter().copied()), Grid::new(halves[1].pistons.iter().copied())];
    for k in 0..6 {
        let off = [plan.os[k], plan.oh[k]];
        let (actor, mover) = if k % 2 == 0 { (S, H) } else { (H, S) };
        let (a, m) = (&halves[actor], &halves[mover]);
        // To the frame of the moving half.
        let shift = sub(off[actor], off[mover]);
        // No two blocks in one place.
        bad[k * 5] += 4 * all[actor].iter().filter(|&&p| grids[mover].has(add(p, shift))).count() as u32;
        let face = plan.face(k);
        let piston = add(a.pistons[k / 2], shift);
        // The block that the piston takes hold of is one of the moving half; in front of a puller is nothing.
        let front = jsim::step(piston, face);
        let hold = if k % 2 == 0 { front } else { jsim::step(front, face) };
        if !grids[mover].has(hold) { bad[k * 5 + 1] += 6; }
        if k % 2 == 1 && (grids[mover].has(front) || grids[actor].has(jsim::step(a.pistons[k / 2], face))) { bad[k * 5 + 1] += 3; }
        // The two other pistons of the actor extend into nothing and pull nothing of their own half.
        for other in 0..3 {
            if other == k / 2 { continue; }
            let f = plan.face(other * 2 + actor_offset(actor));
            let one = jsim::step(a.pistons[other], f);
            bad[k * 5 + 2] += 3 * u32::from(grids[actor].has(one) || grids[mover].has(add(one, shift))) + u32::from(grids[actor].has(jsim::step(one, f)));
        }
        // No glue of the mover touches the other half, but for its pistons (they are extended then).
        for &g in &m.glue {
            for d in 0..6 {
                let q = sub(jsim::step(g, d), shift);
                // Slime and honey do not stick to each other.
                if grids[actor].has(q) && !pistoned[actor].has(q) && !(a.honey != m.honey && glued[actor].has(q)) { bad[k * 5 + 3] += 2; }
            }
        }
        // The whole mover comes along, both ways.
        if !grids[mover].has(hold) { bad[k * 5 + 4] += 12; } else {
            for way in [plan.way[k], plan.way[k] ^ 1] {
                let mut got = vec![hold];
                let mut seen = Grid::new(std::iter::once(hold));
                let mut i = 0;
                while i < got.len() {
                    let b = got[i];
                    i += 1;
                    let sticky = glued[mover].has(b);
                    for d in 0..6 {
                        let q = jsim::step(b, d);
                        if (sticky || d == way) && grids[mover].has(q) && !seen.has(q) { got.push(q); let (w, bit) = Grid::bit(q); seen.0[w] |= bit; }
                    }
                }
                bad[k * 5 + 4] += (all[mover].len() - got.len()) as u32;
            }
        }
    }
    bad
}
fn actor_offset(actor: usize) -> usize { usize::from(actor == H) }

fn machine(plan: &Plan, halves: &[Half; 2]) -> Machine {
    let mut m = Machine::default();
    for (h, half) in halves.iter().enumerate() {
        for (i, &p) in half.pistons.iter().enumerate() { m.blocks.push((p, Block::Piston { sticky: true, face: plan.face(i * 2 + actor_offset(h)), extended: false })); }
        let glue = if half.honey { Block::Honey } else { Block::Slime };
        m.blocks.extend(half.glue.iter().map(|&p| (p, glue)));
        m.blocks.extend(half.observers.iter().map(|&(p, looks)| (p, Block::Observer { looks, powered: false })));
    }
    m
}

fn cell(rng: &mut Rng) -> Pos { [rng.below(5) as i32, rng.below(5) as i32, rng.below(5) as i32] }

/// Stage 1: brings a random start to no broken rule.
fn geometry(plan: &Plan, rng: &mut Rng, glue: usize, tries: u32, honey: bool, least: &mut u32) -> Option<[Half; 2]> {
    let half = |rng: &mut Rng| {
        let mut g = vec![cell(rng)];
        while g.len() < glue { let p = jsim::step(rng.of(&g), rng.below(6) as u8); if !g.contains(&p) { g.push(p); } }
        Half { pistons: [cell(rng), cell(rng), cell(rng)], glue: g, observers: vec![], honey: false }
    };
    let mut now = [half(rng), half(rng)];
    now[H].honey = honey;
    // Rules that stay broken weigh more and more.
    let mut weight = [1u32; 30];
    let weigh = |w: &[u32; 30], c: &[u32; 30]| -> u32 { w.iter().zip(c).map(|(a, b)| a * b).sum() };
    let mut broke = check(plan, &now);
    let mut bad = weigh(&weight, &broke);
    let mut stuck = 0;
    for _ in 0..tries {
        let total: u32 = broke.iter().sum();
        *least = (*least).min(total);
        if total == 0 { return Some(now); }
        let mut next = now.clone();
        if rng.below(12) == 0 {
            // A whole half a step further.
            let (h, d) = (rng.below(2), rng.below(6) as u8);
            for p in &mut next[h].pistons { *p = jsim::step(*p, d); }
            for p in &mut next[h].glue { *p = jsim::step(*p, d); }
        } else {
            for _ in 0..=rng.of(&[0, 0, 0, 1]) {
                let h = rng.below(2);
                let other = now[1 - h].blocks().nth(rng.below(3 + now[1 - h].glue.len())).expect("a block");
                let mine = now[h].blocks().nth(rng.below(3 + now[h].glue.len())).expect("a block");
                let near = |rng: &mut Rng, p: Pos| { let mut q = jsim::step(p, rng.below(6) as u8); if rng.below(2) == 0 { q = jsim::step(q, rng.below(6) as u8); } q };
                let to = match rng.below(3) { 0 => near(rng, other), _ => near(rng, mine) };
                let half = &mut next[h];
                // A piston and a glue block change places.
                if rng.below(8) == 0 { let (i, j) = (rng.below(3), rng.below(half.glue.len())); std::mem::swap(&mut half.pistons[i], &mut half.glue[j]); continue; }
                if half.has(to) { continue; }
                if rng.below(3) == 0 { let i = rng.below(3); half.pistons[i] = to; } else { let i = rng.below(half.glue.len()); half.glue[i] = to; }
            }
        }
        let c = check(plan, &next);
        let b = weigh(&weight, &c);
        stuck += 1;
        if b < bad { stuck = 0; }
        if b <= bad || rng.below(2000) == 0 { now = next; broke = c; bad = b; }
        if stuck > 300 {
            stuck = 0;
            for i in 0..30 { if broke[i] > 0 { weight[i] += 1; } }
            bad = weigh(&weight, &broke);
        }
    }
    None
}

/// Where an observer can be so that its output reaches this piston, and the rules still hold.
fn places(plan: &Plan, halves: &[Half; 2], h: usize, piston: usize) -> Vec<(Pos, u8)> {
    let p = halves[h].pistons[piston];
    let up = jsim::step(p, jsim::UP);
    let mut outputs: Vec<Pos> = (0..6).flat_map(|d| [jsim::step(p, d), jsim::step(up, d)]).chain([up]).collect();
    // Through slime beside the piston.
    for &g in &halves[h].glue { if (0..6).any(|d| jsim::step(p, d) == g) { outputs.push(g); } }
    outputs.sort_unstable();
    outputs.dedup();
    let mut out = vec![];
    for c in outputs {
        if c == p { continue; }
        for looks in 0..6u8 {
            // The output is behind the observer.
            let at = jsim::step(c, looks);
            let mut with_it = halves.clone();
            if with_it[h].has(at) || with_it[1 - h].has(at) { continue; }
            with_it[h].observers.push((at, looks));
            if broken(plan, &with_it) == 0 { out.push((at, looks)); }
        }
    }
    out
}

/// Strokes of at least 8 blocks in the order that is wanted, from the best update to an observer.
fn strokes_in_order(plan: &Plan, sim: &mut Sim, m: &Machine) -> u32 {
    let mut best = 0;
    for &(o, b) in &m.blocks {
        if !matches!(b, Block::Observer { .. }) { continue; }
        if sim.start(&with(m, &[(0, Trigger::Update(o))]), limit()).is_err() { continue; }
        let (mut n, mut idle, mut first) = (0usize, 0, None);
        'run: for _ in 0..90 {
            if sim.tick().is_err() { break; }
            idle += 1;
            for s in sim.strokes() {
                if s.blocks.len() < 8 { continue; }
                let dir = if s.extends { s.face } else { s.face ^ 1 };
                // Forward or backward, from any stroke of the period.
                let (start, back) = *first.get_or_insert_with(|| { let k = plan.way.iter().position(|&w| w == dir || w == dir ^ 1).unwrap_or(0); (k, dir != plan.way[k]) });
                let want = if back { plan.way[(start + 60 - n) % 6] ^ 1 } else { plan.way[(start + n) % 6] };
                if dir != want { break 'run; }
                n += 1;
                idle = 0;
            }
            if n >= 14 || idle > 20 || sim.quiet() { break; }
        }
        best = best.max(n as u32);
    }
    best
}

/// Stage 2: observers for a geometry. Each half gets `count` of them, each placed for one of its pistons.
fn observers(plan: &Plan, rng: &mut Rng, sim: &mut Sim, base: &[Half; 2], count: usize, tries: u32, found: &Found, best: &mut u32) {
    let lists: Vec<Vec<Vec<(Pos, u8)>>> = (0..2).map(|h| (0..3).map(|p| places(plan, base, h, p)).collect()).collect();
    if lists.iter().any(|h| h.iter().any(Vec::is_empty)) { return; }
    let build = |pick: &[[(usize, usize); 3]; 2]| -> Option<[Half; 2]> {
        let mut halves = base.clone();
        for h in 0..2 {
            for &(p, i) in pick[h].iter().take(count) {
                let o = lists[h][p][i % lists[h][p].len()];
                if halves[h].has(o.0) || halves[1 - h].has(o.0) { return None; }
                halves[h].observers.push(o);
            }
        }
        (broken(plan, &halves) == 0).then_some(halves)
    };
    let mut pick: [[(usize, usize); 3]; 2] = [[(0, 0), (1, 0), (2, 0)]; 2];
    for h in &mut pick { for one in h.iter_mut() { one.1 = rng.below(1000); } }
    let mut score = 0;
    for _ in 0..tries {
        let mut next = pick;
        for _ in 0..=rng.of(&[0, 0, 1, 2]) {
            let (h, i) = (rng.below(2), rng.below(count));
            if count < 3 { next[h][i].0 = rng.below(3); }
            next[h][i].1 = rng.below(1000);
        }
        let Some(halves) = build(&next) else { continue };
        let m = machine(plan, &halves);
        let s = strokes_in_order(plan, sim, &m);
        if s >= score {
            score = s;
            pick = next;
            if s >= 9 { let f = judge(sim, &m, limit(), 9); found.record(&m, &f); }
        }
    }
    *best = (*best).max(score);
}

fn from_file(plan: &Plan, m: &Machine) -> Option<[Half; 2]> {
    let mut halves: [Half; 2] = std::array::from_fn(|_| Half { pistons: [[0; 3]; 3], glue: vec![], observers: vec![], honey: false });
    for &(p, b) in &m.blocks {
        if let Block::Piston { face, .. } = b {
            let k = (0..6).find(|&k| plan.face(k) == face)?;
            halves[k % 2].pistons[k / 2] = p;
        }
    }
    // Glue belongs to the half that the strokes move it with.
    let mut sim = Sim::new();
    let moved: Vec<Vec<Pos>> = m.blocks.iter().filter(|b| matches!(b.1, Block::Observer { .. })).find_map(|o| {
        let big: Vec<Vec<Pos>> = diagonal::strokes(&mut sim, &with(m, &[(0, Trigger::Update(o.0))]), 14, 30).into_iter().filter(|s| s.1.blocks.len() >= 8).map(|s| s.1.blocks).collect();
        (big.len() >= 2).then_some(big)
    })?;
    // The first stroke's blocks are a half at rest.
    let first = &moved[0];
    let its_half = usize::from(first.contains(&halves[H].pistons[0]));
    for &(p, b) in &m.blocks {
        let h = if first.contains(&p) { its_half } else { 1 - its_half };
        match b { Block::Slime => halves[h].glue.push(p), Block::Honey => { halves[h].glue.push(p); halves[h].honey = true; } _ => {} }
    }
    Some(halves)
}

/// The turns, mirrorings and plans in which the stage 1 rules accept the pistons and glue of a machine.
fn accepted(m: &Machine) -> Vec<(String, usize, [Half; 2])> {
    let mut out = vec![];
    for (name, t) in orientations(m) {
        if t.blocks.iter().filter(|b| matches!(b.1, Block::Piston { .. })).count() != 6 { continue; }
        for n in 0..12 {
            let plan = Plan::new(n);
            if let Some(mut h) = from_file(&plan, &t) {
                for half in &mut h { half.observers.clear(); }
                if broken(&plan, &h) == 0 { out.push((name.clone(), n, h)); }
            }
        }
    }
    out
}

static LIMIT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(12);
fn limit() -> usize { LIMIT.load(std::sync::atomic::Ordering::Relaxed) }
static LEAST: std::sync::Mutex<u32> = std::sync::Mutex::new(u32::MAX);
fn main() {
    let mut honey = false;
    let mut only = None;
    let mut stage1 = false;
    let mut glue: Option<usize> = None;
    let (mut seconds, mut threads, mut count, mut out, mut control) = (600u64, 10, 3, String::from("diagonal/found/solve"), None);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut v = || args.next().expect("a value");
        match a.as_str() { "--seconds" => seconds = v().parse().unwrap(), "--threads" => threads = v().parse().unwrap(), "--observers" => count = v().parse().unwrap(), "--out" => out = v(), "--control" => control = Some(v()), "--honey" => honey = true, "--limit" => LIMIT.store(v().parse().unwrap(), std::sync::atomic::Ordering::Relaxed), "--glue" => glue = Some(v().parse().unwrap()), "--stage1" => stage1 = true, "--plan" => only = Some(v().parse().unwrap()), _ => panic!("{a}?") }
    }
    let found = Found::new(&out, limit());
    let start = std::time::Instant::now();
    let end = std::time::Duration::from_secs(seconds);
    let glue = glue.unwrap_or(9 - count);
    let totals = std::sync::Mutex::new((0u64, 0u32));
    let control: Vec<(String, usize, [Half; 2])> = control.map(|f| {
        let list = accepted(&Machine::load(&f).expect("a machine file"));
        println!("control: accepted as {:?}", list.iter().map(|a| format!("{} plan {}", a.0, a.1)).collect::<Vec<_>>());
        assert!(!list.is_empty(), "the rules reject it");
        list
    }).unwrap_or_default();
    std::thread::scope(|scope| {
        for t in 0..threads {
            let (found, totals, control) = (&found, &totals, &control);
            let out = &out;
            scope.spawn(move || {
                let mut rng = Rng(0x9e37_79b9_7f4a_7c15_u64.wrapping_mul(t as u64 * 2 + 1));
                let mut sim = Sim::new();
                let mut least = u32::MAX;
                let mut turn = t;
                while start.elapsed() < end && !(!control.is_empty() && found.count() > 0) {
                    turn += 1;
                    let (plan, base) = if control.is_empty() {
                        let plan = Plan::new(only.unwrap_or(turn % 12));
                        let Some(base) = geometry(&plan, &mut rng, glue, 400_000, honey, &mut least) else { continue };
                        (plan, base)
                    } else {
                        let c = &control[turn % control.len()];
                        (Plan::new(c.1), c.2.clone())
                    };
                    if control.is_empty() {
                        use std::io::Write;
                        let line = format!("plan {} S {:?} {:?} H {:?} {:?}\n", turn % 12, base[S].pistons, base[S].glue, base[H].pistons, base[H].glue);
                        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(format!("{out}/layouts.txt")).expect("layouts");
                        f.write_all(line.as_bytes()).expect("write");
                    }
                    if stage1 { totals.lock().unwrap().0 += 1; continue; }
                    let mut best = 0;
                    observers(&plan, &mut rng, &mut sim, &base, count, 60_000, found, &mut best);
                    let mut s = totals.lock().unwrap();
                    s.0 += 1;
                    if best > s.1 { s.1 = best; println!("geometry {}: {best} strokes in order", s.0); }
                }
                let mut l = LEAST.lock().unwrap();
                *l = (*l).min(least);
            });
        }
    });
    let s = totals.lock().unwrap();
    println!("fewest broken rules in stage 1: {}", LEAST.lock().unwrap());
    println!("solve: {} geometries, best {} strokes in order, {} kinds found, {:.0} s", s.0, s.1, found.count(), start.elapsed().as_secs_f64());
}
