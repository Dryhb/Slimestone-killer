//! Writes a layout as a world of the engine or as a machine that a player can build, and runs it.
use super::layout::{Cell, Kind, Lane, Layout};
use super::physics::{Atom, On, Role, OUT};
use jsim::{Block, Fate, Going, Machine, Pos, Sim, Trigger, EAST, NORTH, SOUTH, STEP, UP, DOWN, WEST};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// The builder's directions (+x, -x, +y, -y, +z, -z) as the engine numbers them.
const TURNED: [u8; 6] = [EAST, WEST, UP, DOWN, SOUTH, NORTH];

/// The push limit of the game. One that is too heavy is tried with the limit that it needs.
pub const GAME: usize = 12;

/// The world between two ticks, as the timing says.
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    /// The moving blocks in the order in which they tick.
    pub cells: Vec<jsim::Cell>,
    /// Scheduled observer ticks: where, and in how many ticks.
    pub ticks: Vec<(Pos, i32)>,
    /// Pistons that act in the next tick: an update makes them queue that now if they have the power for it already.
    pub updates: Vec<Pos>,
}

impl Snapshot {
    /// Builds it in `sim`, moved over by `by`.
    pub fn load(&self, sim: &mut Sim, by: Pos, limit: usize) -> Result<(), jsim::Stop> {
        let to = |p: Pos| [p[0] + by[0], p[1] + by[1], p[2] + by[2]];
        let cells: Vec<jsim::Cell> = self.cells.iter().map(|c| jsim::Cell { at: to(c.at), ..*c }).collect();
        let ticks: Vec<_> = self.ticks.iter().map(|&(p, delay)| (to(p), delay)).collect();
        sim.restore(&cells, &ticks, limit)?;
        self.updates.iter().try_for_each(|&p| sim.update(to(p)))
    }
}

/// A piston head, also one on its way.
fn is_head(c: &jsim::Cell) -> bool {
    matches!(c.moving.map_or(c.block, |g| g.block), Block::Head { .. })
}
/// The same block, whether it has power or not.
fn unpowered(b: Block) -> Block {
    match b {
        Block::Observer { looks, .. } => Block::Observer { looks, powered: false },
        Block::Other(c) if c & 31 == 8 => Block::Other(8),
        Block::Other(c) if c & 31 == 9 => Block::Other(9),
        Block::Other(c) if c & 31 == 13 => Block::Other(13 | (c & (7 << 5))),
        other => other,
    }
}

impl Layout {
    /// What the engine calls the block of this cell.
    fn block(&self, cell: &Cell, powered: bool) -> Block {
        match cell.kind {
            Kind::Glue if self.world.slime[cell.segment] => Block::Slime,
            Kind::Glue => Block::Honey,
            Kind::Redstone => Block::Redstone,
            Kind::Observer(d) => Block::Observer { looks: TURNED[d as usize] ^ 1, powered },
            Kind::Stone => Block::Sandstone,
            Kind::Lamp => Block::Other(9 | u32::from(powered) << 8),
            Kind::NoteBlock => Block::Other(8 | u32::from(powered) << 8),
            Kind::Trapdoor => Block::Other(13 | u32::from(NORTH) << 5 | u32::from(powered) << 8 | u32::from(powered) << 10),
            Kind::Glass => Block::Glass,
            Kind::Terracotta => Block::Terracotta(NORTH),
            Kind::Idle(d, sticky) => Block::Piston { sticky, face: TURNED[d as usize], extended: false },
        }
    }

    /// Every piston with the role that it has: the k-th of a column takes the k-th firing.
    pub(crate) fn cast(&self) -> Vec<&Role> {
        let mut ranks = BTreeMap::new();
        self.world.pistons.iter().map(|q| {
            let rank = ranks.entry(q.column).or_insert(0);
            let role = &q.firings().nth(*rank % q.firings().count()).expect("it fires")[0];
            *rank += 1;
            role
        }).collect()
    }

    /// Everything that is a piston, the updaters first: whether it is sticky, its facing in the engine, lane, x and what it does.
    fn actors(&self) -> Vec<(bool, u8, Lane, i32, &Role)> {
        let cast = self.cast();
        let updaters = self.updaters.iter().map(|u| {
            let role = u.role.as_ref().unwrap_or(cast[u.of]);
            (u.sticky, TURNED[u.face as usize], u.lane, u.x - role.x, role)
        });
        let mut pistons: Vec<(bool, u8, Lane, i32, &Role)> = vec![];
        for ((q, &(lane, x)), &role) in self.world.pistons.iter().zip(&self.pistons).zip(&cast) {
            let sticky = q.sticky || q.leaves;
            if let Some(prev) = pistons.iter_mut().find(|p| (p.2, p.3) == (lane, x)) {
                prev.0 |= sticky;
            } else {
                pistons.push((sticky, if q.face == 1 { EAST } else { WEST }, lane, x, role));
            }
        }
        updaters.chain(pistons).collect()
    }

    /// Which way segment s goes in tick t, as its moving blocks say it: the facing of the piston that moves it, and whether that pushes.
    fn stroke(&self, s: usize, t: i32) -> (u8, bool) {
        let (w, t) = (&self.world, t.rem_euclid(self.world.c));
        let pulled = w.pistons.iter().any(|q| {
            let takes = q.victim == s || w.together.iter().any(|j| (j.of, j.with, j.tick as i32) == (q.victim, s, t));
            q.sticky && takes && q.roles.iter().flat_map(|r| &r.shots).any(|shot| shot.hits(true).rem_euclid(w.c) == t)
        });
        let dir = w.segments[s].step(t);
        if dir < 0 {
            if pulled { (EAST, false) } else { (WEST, true) }
        } else if pulled { (WEST, false) } else { (EAST, true) }
    }

    /// The world at the end of tick t-1, right before tick t.
    pub fn snapshot(&self, t: i32) -> Snapshot {
        let (world, c) = (&self.world, self.world.c);
        let mut out = Snapshot::default();
        // Moving blocks with their place in the ticking order: the older first, a base that comes in before what it pulls, a head last.
        let mut moving: Vec<((i32, u8, i32), jsim::Cell)> = vec![];
        // Scheduled ticks: (delay, whether it turns an observer on), where.
        let mut ticks: Vec<((i32, bool), Pos)> = vec![];
        let carried = |block: Block, (face, pushes): (u8, bool), progress: i32, at: Pos| {
            let going = Going { block, progress: progress as u8, direction: face, extending: pushes, source: false };
            jsim::Cell { at, block: Block::Moving { sticky: false, face }, moving: Some(going) }
        };
        // Blocks that landed when the sticky piston that pushed them came in.
        let landed: BTreeSet<Pos> = world.pistons.iter().zip(&self.pistons).zip(self.cast()).filter(|((q, _), _)| q.leaves).filter_map(|((q, &(lane, x)), role)| {
            let shot = role.last(t);
            let ago = (t - shot.fire).rem_euclid(c);
            ((1..=2).contains(&ago) && ago > OUT + shot.hold).then(|| [x + role.at(t) + 2 * q.face, lane.0, lane.1])
        }).collect();
        let actors = self.actors();
        let has_lamps = self.cells.iter().any(|c| c.kind == Kind::Lamp);
        let power_atoms: Vec<(usize, On, Lane, i32)> = if has_lamps {
            self.atoms().into_iter().filter_map(|(atom, lane, x)| match atom {
                Atom::Power(s, on) | Atom::Point(s, on) => Some((s, on, lane, x)),
                _ => None,
            }).collect()
        } else {
            vec![]
        };
        let lamp_signal = |lamp_pos: Pos, at_t: i32| -> bool {
            power_atoms.iter().any(|&(s, on, lane, x)| {
                let active = match on {
                    On::Still => true,
                    On::Pulse | On::Early => world.segments[s].pulses_at(at_t, true),
                };
                if !active { return false; }
                let px = x + world.segments[s].made(at_t);
                (px - lamp_pos[0]).abs() + (lane.0 - lamp_pos[1]).abs() + (lane.1 - lamp_pos[2]).abs() <= 1
            })
        };
        let lamp_state = |cell: &Cell, at_t: i32| -> (bool, Option<i32>) {
            let pos = |tt: i32| [cell.x + world.segments[cell.segment].made(tt), cell.lane.0, cell.lane.1];
            if lamp_signal(pos(at_t - 1), at_t - 1) {
                return (true, None);
            }
            // Power left d ticks ago (for d in 1..=4 -> turn-off in 5-d gt).
            for d in 1..=4 {
                if lamp_signal(pos(at_t - 1 - d), at_t - 1 - d) {
                    return (true, Some(5 - d));
                }
            }
            (false, None)
        };
        let watched_ago = |eye_pos: Pos, seg: usize, at_t: i32| -> Option<i32> {
            (1..=4).find(|&d| {
                let prev = at_t - d;
                let actor = actors.iter().any(|(_, _, lane, x, role)| {
                    [x + role.at(prev), lane.0, lane.1] == eye_pos && (role.since(prev) == 0 || role.retracts(prev))
                });
                let block = self.cells.iter().any(|other| {
                    let ot = &world.segments[other.segment];
                    let oprev = [other.x + ot.made(prev), other.lane.0, other.lane.1];
                    let onow = [other.x + ot.made(prev + 1), other.lane.0, other.lane.1];
                    other.segment != seg && ot.goes(prev) && (oprev == eye_pos || onow == eye_pos)
                });
                actor || block
            })
        };
        for cell in &self.cells {
            let track = &world.segments[cell.segment];
            let at = [cell.x + track.made(t), cell.lane.0, cell.lane.1];
            if landed.contains(&at) && !matches!(cell.kind, Kind::Observer(_)) {
                out.cells.push(jsim::Cell { at, block: self.block(cell, false), moving: None });
                continue;
            }
            // So long ago it started its last move.
            let ago = (1..=c).find(|&k| track.goes(t - k));
            if let Some(k) = ago.filter(|&k| k <= 2) {
                let start = t - k;
                let origin = [at[0] - track.step(start), at[1], at[2]];
                let w_start = match cell.kind {
                    Kind::Observer(out_dir) => {
                        let eye = super::layout::step(cell.lane, origin[0], out_dir ^ 1);
                        watched_ago([eye.1, eye.0.0, eye.0.1], cell.segment, start)
                    }
                    _ => None,
                };
                let track_powered = track.pulses_at(start, true);
                let watch_powered = matches!(w_start, Some(2 | 3));
                let powered = track_powered || watch_powered;
                let block = self.block(cell, powered);
                moving.push(((-k, 1, -at[0]), carried(block, self.stroke(cell.segment, start), k, at)));
                if let Kind::Observer(_) = cell.kind {
                    // A tick that stays behind where it left.
                    let before = (1..=c).find(|&g| track.goes(start - g)).unwrap_or(c);
                    let (due, on) = if track_powered {
                        (start + if track.pulses_at(start - 1, true) { 1 } else { 2 }, false)
                    } else if w_start == Some(2) {
                        (start + 2, false)
                    } else if w_start == Some(3) {
                        (start + 1, false)
                    } else if w_start == Some(1) {
                        (start + 1, true)
                    } else if before == 3 && !track.pulses_at(start - 3, true) {
                        (start + 1, true)
                    } else {
                        (t - 1, false)
                    };
                    if due >= t { ticks.push(((due - t + 1, on), origin)); }
                }
                continue;
            }
            let mut powered = false;
            if cell.kind == Kind::Lamp {
                let (lit, off_in) = lamp_state(cell, t);
                powered = lit;
                if let Some(delay) = off_in {
                    ticks.push(((delay, false), at));
                }
            } else if let (Kind::Observer(out), Some(k)) = (cell.kind, ago) {
                let eye = super::layout::step(cell.lane, at[0], out ^ 1);
                let eye_pos = [eye.1, eye.0.0, eye.0.1];
                match watched_ago(eye_pos, cell.segment, t) {
                    Some(d @ (1 | 2)) => {
                        ticks.push(((3 - d, true), at));
                    }
                    Some(d @ (3 | 4)) => {
                        powered = true;
                        ticks.push(((5 - d, false), at));
                    }
                    _ => {
                        // One that moved while it had power has none when it lands, and does not fire.
                        powered = matches!(k, 5 | 6) && track.pulses_at(t - 1, true);
                        if powered {
                            ticks.push(((7 - k, false), at));
                        } else if matches!(k, 3 | 4) && !track.pulses_at(t - k, true) {
                            ticks.push(((5 - k, true), at));
                        }
                    }
                }
            }
            out.cells.push(jsim::Cell { at, block: self.block(cell, powered), moving: None });
        }
        // The updaters come first, as they have to be on their way out when the piston that they help pushes the power away.
        // Then sticky pullers before pushers, so a 0-tick puller fires before the pusher that moves its power segment away.
        let mut updates: Vec<(u8, Pos)> = vec![];
        let n_updaters = self.updaters.len();
        for (idx, (sticky, face, lane, x, role)) in actors.into_iter().enumerate() {
            let at = [x + role.at(t), lane.0, lane.1];
            let base = |extended| Block::Piston { sticky, face, extended };
            let resting = |at, block| jsim::Cell { at, block, moving: None };
            let source = |at, moved, progress: i32, extending| {
                let going = Going { block: moved, progress: progress as u8, direction: face, extending, source: true };
                jsim::Cell { at, block: Block::Moving { sticky, face }, moving: Some(going) }
            };
            if let Some(k) = (1..=2).find(|&k| role.track.goes(t - k)) {
                let start = t - k;
                let by = role.carry.get(start.rem_euclid(c) as usize).and_then(|carry| carry.iter().next());
                let stroke = by.map_or((EAST, true), |s| self.stroke(s, start));
                moving.push(((-k, 1, -at[0]), carried(base(false), stroke, k, at)));
                continue;
            }
            let shot = role.last(t);
            let (ago, back) = ((t - shot.fire).rem_euclid(c), OUT + shot.hold);
            if (1..=back).contains(&ago) {
                out.cells.push(resting(at, base(true)));
                let ahead = [0, 1, 2].map(|i| at[i] + STEP[face as usize][i]);
                let head = Block::Head { sticky, face };
                if ago <= 2 {
                    moving.push(((-ago, 2, 0), source(ahead, head, ago, true)));
                } else {
                    out.cells.push(resting(ahead, head));
                }
            } else if (back + 1..=back + 2).contains(&ago) {
                moving.push(((back - ago, 0, 0), source(at, base(false), ago - back, false)));
            } else {
                out.cells.push(resting(at, base(false)));
            }
            if role.since(t) == 0 || role.retracts(t) {
                let prio = if idx < n_updaters { 0 } else if sticky { 1 } else { 2 };
                updates.push((prio, at));
            }
        }
        updates.sort_by_key(|u| u.0);
        out.updates = updates.into_iter().map(|u| u.1).collect();
        moving.sort_by_key(|m| m.0);
        out.cells.extend(moving.into_iter().map(|m| m.1));
        // Of two that are due together, the one that turns off was scheduled first.
        ticks.sort_by_key(|k| k.0);
        out.ticks = ticks.into_iter().map(|((delay, _), at)| (at, delay)).collect();
        out
    }

    /// Runs from the snapshot of tick `start`, moved over by `by`. The first tick after which a block is not where its timing says (with that block),
    /// or, if `counted`, the number of blocks is not the same any more (with None).
    fn watch(&self, sim: &mut Sim, limit: usize, by: Pos, start: i32, ticks: i32, counted: bool) -> Option<(i32, Option<Cell>)> {
        if self.snapshot(start).load(sim, by, limit).is_err() {
            return Some((start, None));
        }
        let blocks = self.cells.len() + self.actors().len();
        (start..start + ticks).find_map(|t| {
            if sim.tick().is_err() {
                return Some((t, None));
            }
            let cells = sim.cells();
            let there: HashMap<Pos, Block> = cells.iter().map(|c| (c.at, c.moving.map_or(c.block, |g| g.block))).collect();
            let lost = self.cells.iter().find(|cell| {
                let x = cell.x + self.world.segments[cell.segment].made(t + 1);
                let found = there.get(&[x + by[0], cell.lane.0 + by[1], cell.lane.1 + by[2]]);
                found.map(|&b| unpowered(b)) != Some(self.block(cell, false))
            });
            let count = cells.iter().filter(|c| !is_head(c)).count();
            (lost.is_some() || counted && count != blocks).then(|| (t, lost.copied()))
        })
    }

    /// Does it really fly with this push limit? From every tick of the cycle, and at so many places, for so many cycles. With pulses of no ticks it hangs
    /// on the order within a tick: then see `goes_on`.
    pub fn flies(&self, limit: usize, starts: u64, cycles: i32) -> bool {
        let zero = self.world.pistons.iter().flat_map(|q| &q.roles).flat_map(|r| &r.shots).any(|shot| shot.zero());
        self.from_ticks(limit, starts, cycles, if zero { 1 } else { self.world.c })
    }

    /// Does it fly on for so many cycles from some tick of the cycle? A snapshot does not know what came first within a tick. Where that decides, it may
    /// be wrong at some ticks, but one from which the machine goes on and on is a world in which it flies.
    pub fn goes_on(&self, limit: usize, starts: u64, cycles: i32) -> bool {
        self.from_ticks(limit, starts, cycles, 1)
    }

    /// Does it fly from at least so many ticks of the cycle, at every place?
    fn from_ticks(&self, limit: usize, starts: u64, cycles: i32, least: i32) -> bool {
        let (mut sim, c) = (Sim::new(), self.world.c);
        (0..starts as i32).all(|s| {
            let by = [(s * 137 + 17) % 601 - 300, (s * 71 + 5) % 201 - 100, (s * 211 + 3) % 599 - 300];
            let mut good = 0;
            for t in 0..c {
                if good + c - t < least || good >= least { break; }
                good += i32::from(self.watch(&mut sim, limit, by, t, cycles * c, true).is_none());
            }
            good >= least
        })
    }

    /// Smallest push limit at which the layout actually flies in `jsim` (may be below worst-case `limit()` when simultaneous moves share pistons).
    pub fn actual_limit(&self) -> Option<usize> {
        let top = self.room();
        if !self.flies(top.max(1), 2, 16) {
            return None;
        }
        let mut best = top;
        while best > 1 && self.flies(best - 1, 2, 16) {
            best -= 1;
        }
        Some(best)
    }

    /// The first cell that is not where its timing says within so many cycles, and the tick. If the engine gives up before that: the first cell, and
    /// when it did.
    pub fn stray(&self, limit: usize, cycles: i32) -> Option<(i32, Cell)> {
        let (mut sim, ticks) = (Sim::new(), cycles * self.world.c);
        let found = self.watch(&mut sim, limit, [0; 3], 0, ticks, false);
        found.and_then(|(t, cell)| Some((t, cell.or_else(|| self.cells.first().copied())?)))
    }

    /// Why nobody should get to see this flyer, if it does not fly in the engine. Only that counts: the tables are more careful than the game, and they
    /// just give the reason.
    pub fn broken(&self) -> Option<String> {
        (!self.goes_on(self.room().max(GAME), 4, 20)).then(|| self.problems().into_iter().chain(self.early()).next().unwrap_or_else(|| "no reason found".into()))
    }

    /// All blocks at rest, where they are at tick t of the cycle. None if two are in one place.
    fn built(&self, t: i32) -> Option<Machine> {
        let cells = self.cells.iter().map(|cell| ([cell.x + self.world.segments[cell.segment].made(t), cell.lane.0, cell.lane.1], self.block(cell, false)));
        let pistons = self.actors().into_iter().map(|(sticky, face, lane, x, role)| ([x + role.at(t), lane.0, lane.1], Block::Piston { sticky, face, extended: false }));
        let blocks: Vec<_> = cells.chain(pistons).collect();
        let places: BTreeSet<Pos> = blocks.iter().map(|b| b.0).collect();
        (places.len() == blocks.len()).then_some(Machine { blocks, ..Machine::default() })
    }

    /// The things that may set it off: nothing, an update for a piston, an observer that fires, or a redstone block for one tick beside a piston.
    fn triggers(machine: &Machine) -> Vec<Vec<Trigger>> {
        let places: BTreeSet<Pos> = machine.blocks.iter().map(|b| b.0).collect();
        let (mut updates, mut fires, mut pulses) = (vec![], vec![], BTreeSet::new());
        for &(p, block) in &machine.blocks {
            match block {
                Block::Piston { .. } => {
                    updates.push(vec![Trigger::Update(p)]);
                    pulses.extend(STEP.iter().map(|s| [p[0] + s[0], p[1] + s[1], p[2] + s[2]]).filter(|to| !places.contains(to)));
                }
                Block::Observer { .. } => fires.push(vec![Trigger::Fire(p)]),
                _ => {}
            }
        }
        let pulses = pulses.into_iter().map(|p| vec![Trigger::Pulse(p)]);
        std::iter::once(vec![]).chain(updates).chain(fires).chain(pulses).collect()
    }

    /// Something that a player can build and set off, which then flies along +x at the speed of this layout. None if nothing does. If one thing is not
    /// enough, as pistons act in two places at once, then a second one some ticks later.
    pub fn machine(&self) -> Option<Machine> {
        let (mut sim, limit, c, step) = (Sim::new(), self.room().max(GAME), self.world.c, self.world.steps());
        let mut good = |machine: &Machine| {
            [[0, 0, 0], [1000, 7, -350], [-513, -41, 222], [77, 90, 1001], [-2048, 3, -999]].into_iter().all(|by| {
                let fate = jsim::fate(&mut sim, &machine.moved(by), limit, 8 * c + 100, 2);
                matches!(fate, Fate::Flies { period, by: [x, 0, 0], .. } if x > 0 && x * c == period * step)
                    && sim.cells().iter().filter(|cell| !is_head(cell)).count() == machine.blocks.len()
            })
        };
        let resting: Vec<(Machine, Vec<Vec<Trigger>>)> = (0..c).filter_map(|t| self.built(t)).map(|machine| { let all = Self::triggers(&machine); (machine, all) }).collect();
        for (machine, starts) in &resting {
            for start in starts {
                let machine = Machine { start: start.clone(), ..machine.clone() };
                if good(&machine) { return Some(machine); }
            }
        }
        for (machine, starts) in &resting {
            // Nothing and pulses are left out: the first cannot help, and there are many of the others.
            let simple: Vec<&Trigger> = starts.iter().flatten().filter(|t| matches!(t, Trigger::Update(_) | Trigger::Fire(_))).collect();
            for (first, second, wait) in simple.iter().flat_map(|a| simple.iter().flat_map(move |b| (1..=c).map(move |wait| (*a, *b, wait)))) {
                let machine = Machine { start: vec![first.clone()], later: vec![(wait, second.clone())], ..machine.clone() };
                if good(&machine) { return Some(machine); }
            }
        }
        // What is not needed goes again.
        let mut best: Option<Machine> = None;
        for mut machine in (0..c).filter_map(|t| self.helped(t)) {
            if !good(&machine) { continue; }
            for k in (0..machine.later.len()).rev() {
                let less = Machine { later: [&machine.later[..k], &machine.later[k + 1..]].concat(), ..machine.clone() };
                if good(&less) { machine = less; }
            }
            if best.as_ref().is_none_or(|best| machine.later.len() < best.later.len()) { best = Some(machine); }
        }
        best
    }

    /// The blocks at rest of tick t, and power from outside for every piston that should fire and does not, until all goes by itself.
    fn helped(&self, t: i32) -> Option<Machine> {
        let (mut sim, limit, c, w) = (Sim::new(), self.room().max(GAME), self.world.c, &self.world);
        let mut machine = self.built(t)?;
        let at = |q: usize, t: i32| { let ((y, z), x) = self.pistons[q]; [x + w.pistons[q].roles[0].at(t), y, z] };
        // Those that are out by now, so that they pull in time.
        for (q, piston) in w.pistons.iter().enumerate() {
            let shot = piston.roles[0].last(t);
            let left = shot.back() - shot.fire - (t - shot.fire).rem_euclid(c);
            if left > 0 && piston.sticky { machine.later.push((0, Trigger::Power(at(q, t), left))); }
        }
        'again: loop {
            if machine.later.len() > 3 * w.pistons.len() { return None; }
            machine.later.sort_by_key(|one| one.0);
            sim.start(&machine, limit).ok()?;
            for ago in 0..3 * c {
                sim.tick().ok()?;
                let out: BTreeSet<Pos> = sim.strokes().iter().filter(|s| s.extends).map(|s| s.piston).collect();
                let mut more = vec![];
                for (q, shot) in w.pistons.iter().enumerate().flat_map(|(q, piston)| piston.roles[0].shots.iter().map(move |shot| (q, *shot))) {
                    if (t + ago - shot.fire).rem_euclid(c) == 0 && !out.contains(&at(q, t + ago)) { more.push((ago, Trigger::Power(at(q, t + ago), shot.back() - shot.fire))); }
                }
                if !more.is_empty() {
                    // It was helped already, and still does not fire.
                    if more.iter().any(|one| machine.later.contains(one)) { return None; }
                    machine.later.extend(more);
                    continue 'again;
                }
            }
            return Some(machine);
        }
    }
}
