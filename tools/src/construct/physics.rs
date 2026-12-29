//! Everything moves along x only and the timing says when, so for two blocks only their lanes and the x offset
//! between them decide whether they ever get in each other's way. `World::clash` finds all bad offsets of two kinds
//! of block, for any order of updates within a tick. Nothing else in the constructor knows how pistons work.
//!
//! These are the rules of Java 26.3. Time is in game ticks (gt). All pistons act in the block event phase of a tick; a position holds right before that.
//! What was measured in the engine is in `jsim/tests/timing.rs`:
//! - A block that starts a move in tick t is one further from then on, but it is a moving block until the block entity phase of t+2: it cannot be moved,
//!   gives no power and nothing sticks to it. In t+3 it can move again (`MOVE`).
//! - A redstone block powers the pistons beside it when it is at rest, and also those beside the cell below it (quasi connectivity, `Atom::Quasi`). Only the
//!   first get an update when it comes or goes.
//! - An observer that moved in t gives power in the ticks t+4 and t+5, if nothing moves it before. It also powers a piston below the cell at its
//!   output, and that gets an update too (`Atom::Under`). Whatever changes in the cell that it watches makes it fire as well (`Atom::Eye`).
//! - A piston that fires in F goes in at R, the first tick in which it has no power and an update. It can be moved and fire again in R+3.
//!   R is F+3 if its power goes in F, as the update comes when its head is there. `Shot::hold` is how much more than one tick it is out.
//! - Unless something else updates it in F, after its power went: then R is F (`ZERO`). In real flyers that is done by a second piston beside it, an updater,
//!   that fires and comes in with it and moves nothing: see `Updater` in `layout.rs`. A cycle can be 2 gt shorter then.
//! - A piston looks at its power and at what it has to push when something updates it, not all the time. If that says no, nothing happens until the
//!   next update. So here it may only have power when it is to fire, and must be able to push then whatever comes first.

/// So many ticks after it started a move a block can move again, and a piston that came in can fire or be moved.
pub const MOVE: i32 = 3;
/// A piston is out for so long at least.
pub const OUT: i32 = 1;
/// From where a piston fires until it can be moved again, if it does not stay out longer than it has to.
pub const BUSY: i32 = OUT + MOVE;
/// `Shot::hold` of a piston that lost its power when it fired.
pub const LOST: i32 = 2;
/// `Shot::hold` of a piston that goes out and comes in within one tick.
pub const ZERO: i32 = -OUT;

/// A set of offsets is some numbers: the bit `offset + middle` says whether that one is in it.
pub fn middle(words: usize) -> i32 {
    32 * words as i32 - 1
}
/// The segments that may carry a piston at some tick.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Carry {
    /// All that move then may.
    pub any: bool,
    /// These may: at most one on every side of it.
    by: [u32; 6],
    count: u8,
}

impl Carry {
    pub fn add(&mut self, s: usize) {
        if !self.list().contains(&(s as u32)) {
            self.by[self.count as usize] = s as u32;
            self.count += 1;
        }
    }
    fn list(&self) -> &[u32] {
        &self.by[..self.count as usize]
    }
    /// The ones that it knows by number.
    pub fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        self.list().iter().map(|&s| s as usize)
    }
    /// May this one, if it moves?
    pub fn has(&self, s: usize) -> bool {
        self.any || self.list().contains(&(s as u32))
    }
    /// The only one that may.
    pub fn alone(&self) -> Option<usize> {
        if self.any || self.count != 1 { None } else { Some(self.by[0] as usize) }
    }
    /// The same with other numbers for the segments. Those without one are gone.
    #[must_use]
    pub fn renamed(self, names: impl Fn(usize) -> Option<usize>) -> Self {
        let mut out = Carry { any: self.any, ..Carry::default() };
        self.iter().filter_map(names).for_each(|s| out.add(s));
        out
    }
}

impl std::fmt::Debug for Carry {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        if self.any { write!(f, "any") } else { write!(f, "{:?}", self.list()) }
    }
}

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use super::bits::Bits;

/// When something moves: one step at each tick of `moves` (+1, or -1 if in `back`), repeated every `c` ticks.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Track {
    pub c: i32,
    pub moves: Bits,
    /// Ticks at which the step is -1 (backwards along x) rather than +1. Always a subset of `moves`.
    pub back: Bits,
    made: Vec<i32>,
    /// The ticks at which an observer that goes along gives power: for certain, and maybe.
    pulse: [Bits; 2],
}

impl Track {
    pub fn new(c: i32, moves: Bits) -> Self {
        Self::with_back(c, moves, Bits::default())
    }
    pub fn with_back(c: i32, moves: Bits, back: Bits) -> Self {
        let mut made = vec![0; c as usize + 1];
        for t in 0..c as usize {
            let step = if back.has(t) { -1 } else if moves.has(t) { 1 } else { 0 };
            made[t + 1] = made[t] + step;
        }
        let pulse = Self::pulses(c, &moves);
        Track { c, moves, back, made, pulse }
    }
    /// Step direction at tick t: +1 forward, -1 backward, or 0 at rest.
    pub fn step(&self, t: i32) -> i32 {
        let t = t.rem_euclid(self.c) as usize;
        if self.back.has(t) { -1 } else if self.moves.has(t) { 1 } else { 0 }
    }
    /// An observer that is moved while it gives power has none when it lands. Whether it fires again then depends on what else lands in front of it.
    fn pulses(c: i32, moves: &Bits) -> [Bits; 2] {
        let list: Vec<i32> = moves.iter().map(|t| t as i32).collect();
        let n = list.len();
        let gap = |i: usize| if i + 1 < n { list[i + 1] - list[i] } else { list[0] + c - list[i] };
        let (mut sure, mut maybe) = (Bits::default(), Bits::default());
        let early = |gap: i32| gap == 4 || gap == 5;
        // Start with one that certainly has no power when it starts its move.
        let first = (0..n).find(|&i| !early(gap((i + n - 1) % n)));
        let mut power = false;
        for i in (0..n).map(|k| (first.unwrap_or(0) + k) % n) {
            for t in (4..6).filter(|&t| t <= gap(i)) {
                let tick = (list[i] + t).rem_euclid(c) as usize;
                maybe.add(tick);
                if first.is_some() && !power { sure.add(tick); }
            }
            power = !power && early(gap(i));
        }
        [sure, maybe]
    }
    /// Is there enough time between its moves?
    pub fn able(&self) -> bool {
        self.moves.iter().all(|t| (1..MOVE).all(|ago| !self.goes(t as i32 - ago)))
    }
    /// Is a block of it at rest right before the events of tick t? It may start to move then.
    pub fn rests(&self, t: i32) -> bool {
        (1..MOVE).all(|ago| !self.goes(t - ago))
    }
    /// Does an observer of it give power then? `sure`: certainly, or else maybe.
    pub fn pulses_at(&self, t: i32, sure: bool) -> bool {
        self.pulse[usize::from(!sure)].has(t.rem_euclid(self.c) as usize)
    }
    pub fn goes(&self, t: i32) -> bool {
        self.moves.has(t.rem_euclid(self.c) as usize)
    }
    /// These ticks on a clock that starts t ticks later.
    pub fn later(c: i32, ticks: &Bits, t: i32) -> Bits {
        ticks.iter().map(|k| (k as i32 - t).rem_euclid(c) as usize).collect()
    }
    /// Steps made from tick 0 to the start of tick t.
    pub fn made(&self, t: i32) -> i32 {
        self.made[t.rem_euclid(self.c) as usize] + t.div_euclid(self.c) * self.made[self.c as usize]
    }
}

/// When a source gives power: a redstone block when it is still, an observer some ticks after it started a move, see `Track::pulses_at`.
/// `Early`: an observer dropped by a sticky pusher (`Piston::leaves`) with a 0-tick pulse, so it fires 2 gt earlier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum On {
    Still,
    Pulse,
    Early,
}

/// What one block does to the blocks around it. A redstone block is Solid, Power and (one lane lower) Quasi. An observer is Solid, Point (at the cell of
/// its output), Under (below that) and Eye (at the cell that it watches). Slime that an observer of its own segment powers is Glue, Power and Quasi.
/// Sandstone is Solid and Wire, and glazed terracotta Slick and Wire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Atom {
    Glue(usize),
    Solid(usize),
    /// Glue does not stick to this one, and it cannot be pulled.
    Slick(usize),
    /// What faces it would power everything around it. Glue does that as well.
    Wire(usize),
    /// Powers every piston beside it.
    Power(usize, On),
    /// Powers a piston in this very cell.
    Point(usize, On),
    /// Powers a piston in this very cell too, but no other block: the cell at the output of an observer is above it.
    Under(usize),
    /// What gives this power is one lane higher (y + 1) than this place: it powers every piston beside this place, without an update. (A piston in this
    /// place is right below it: then it is Power as well.)
    Quasi(usize, On),
    /// An observer watches this cell: nothing may change there.
    Eye(usize),
    /// Glue (or another `Wire`) that an observer of another segment faces now and then, and then it powers what is around it: the number of
    /// both in `World::relays`. It stands for the `Point` of that observer too.
    Through(usize),
    Piston(usize),
}

/// How far a piston is, so many ticks after it fired: 0 it fires, 1 it is out, for as long as power holds it there, 2 it retracts, 3 it comes in. From 4 on
/// it can be moved.
pub fn since(ticks: i32, hold: i32) -> i32 {
    let back = OUT + hold;
    if ticks == 0 { 0 } else if ticks < back { 1 } else if ticks < back + MOVE { 2 + i32::from(ticks > back) } else { ticks - back - MOVE + 4 }
}

/// A piston fires, and for so many ticks longer than it has to power keeps it out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Shot {
    pub fire: i32,
    pub hold: i32,
}

impl Shot {
    /// Does it go out and in in one tick?
    pub fn zero(self) -> bool {
        self.hold == ZERO
    }
    /// The tick at which it retracts.
    pub fn back(self) -> i32 {
        self.fire + OUT + self.hold
    }
    /// The tick at which that moves the victim.
    pub fn hits(self, pull: bool) -> i32 {
        if pull { self.back() } else { self.fire }
    }
    /// The same on a clock that starts t ticks later.
    #[must_use]
    pub fn later(self, c: i32, t: i32) -> Self {
        Shot { fire: (self.fire - t).rem_euclid(c), ..self }
    }
    /// All of these, in the order of that clock.
    pub fn all_later(c: i32, shots: &[Shot], t: i32) -> Vec<Shot> {
        let mut out: Vec<Shot> = shots.iter().map(|shot| shot.later(c, t)).collect();
        out.sort_unstable();
        out
    }
}

/// One way a piston can spend a cycle.
#[derive(Clone, Debug)]
pub struct Role {
    pub track: Track,
    /// In the order of the cycle. In a long cycle there is time for more than one, each time at the same block of its victim.
    pub shots: Vec<Shot>,
    /// Where it is at tick 0, compared with the piston's own x.
    pub x: i32,
    /// For every tick: the segments that may carry it then.
    pub carry: Vec<Carry>,
    /// Ticks where it may have power although another piston of its column fires.
    pub wait: Bits,
    /// Ticks at which it shoves its victim: it is right behind that and in, and goes along with its source. The victim has to move then too.
    pub shoves: Bits,
}

impl Role {
    pub fn at(&self, t: i32) -> i32 {
        self.x + self.track.made(t)
    }
    /// The ticks at which another piston in this lane, right behind it, pushes this one along. `d`: x of the other minus its own.
    pub fn shoved(&self, behind: &Role, d: i32) -> Bits {
        (0..self.track.c).filter(|&t| self.track.goes(t) && behind.track.goes(t) && d + behind.at(t) == self.at(t) - 1).map(|t| t as usize).collect()
    }
    /// Can something take it along at tick t? Not while it moves or acts: then nothing sticks to it, and it stops what pushes it.
    pub fn loose(&self, t: i32) -> bool {
        self.since(t) > 3 && self.track.rests(t)
    }
    /// Does it only come to rest right before tick t?
    pub fn lands(&self, t: i32) -> bool {
        self.since(t) == 4 || self.track.goes(t - MOVE)
    }
    /// The first tick at which it fires. No other piston of its column does so then.
    pub fn fire(&self) -> i32 {
        self.shots[0].fire
    }
    /// The last shot up to the start of tick t.
    pub fn last(&self, t: i32) -> Shot {
        *self.shots.iter().min_by_key(|shot| (t - shot.fire).rem_euclid(self.track.c)).expect("it fires")
    }
    /// The first shot after tick t.
    pub fn next(&self, t: i32) -> Shot {
        *self.shots.iter().min_by_key(|shot| (shot.fire - t - 1).rem_euclid(self.track.c)).expect("it fires")
    }
    /// The segments that bring it to its victim for this shot: the last ones other than that to carry it before. If there are several, they move at the
    /// same tick, and it depends on the order of updates which of them takes it along.
    pub fn sources(&self, victim: usize, shot: Shot) -> Option<Bits> {
        let by = |back: i32| self.carry[(shot.fire - back).rem_euclid(self.track.c) as usize].iter().filter(|&s| s != victim).collect::<Bits>();
        (1..self.track.c).map(by).find(|all| !all.is_empty())
    }
    /// Does it retract at tick t? With a pulse of no ticks that is when it fires.
    pub fn retracts(&self, t: i32) -> bool {
        let shot = self.last(t);
        (t - shot.back()).rem_euclid(self.track.c) == 0
    }
    /// Ticks since it fired, 0..c, where it is still 1 for as long as power keeps it out.
    pub fn since(&self, t: i32) -> i32 {
        let shot = self.last(t);
        since((t - shot.fire).rem_euclid(self.track.c), shot.hold)
    }
}

#[derive(Clone, Debug)]
pub struct Piston {
    /// It pulls. (All that pull are sticky, and they never push here.)
    pub sticky: bool,
    /// A pusher that is a sticky piston: its pulse is so short that it leaves the block. That one then lands when the piston comes in, up to 2 gt sooner,
    /// and may give power or an update by that. The tables take it for a normal piston.
    pub leaves: bool,
    /// +1 or -1: the x direction it faces.
    pub face: i32,
    pub victim: usize,
    /// Pistons of one column swap roles at random, so two of them never have the same one.
    pub column: usize,
    /// In a real flyer there may be several for one tick at which it fires: then it depends on the order of updates where it goes along.
    pub roles: Vec<Role>,
}

impl Piston {
    /// Its roles, those with the same tick at which it fires together: they come one after the other.
    pub fn firings(&self) -> impl Iterator<Item = &[Role]> {
        self.roles.chunk_by(|a, b| a.fire() == b.fire())
    }
}

#[derive(Clone)]
pub struct World {
    pub c: i32,
    pub segments: Vec<Track>,
    /// Segments with the same material stick together.
    pub slime: Vec<bool>,
    pub pistons: Vec<Piston>,
    /// Where one stroke moves more than one segment.
    pub together: Vec<Joint>,
    /// The blocks that pass on power of another segment, or those that may do so if a plan has them.
    pub relays: Vec<Link>,
}

/// A move in which a piston takes more along than the segment `of` that it pushes or pulls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Joint {
    pub of: usize,
    pub with: usize,
    pub tick: usize,
    /// Only so many blocks of the other one, none of them glue: that moves then too, and the first of both takes them. None: all of it.
    pub blocks: Option<usize>,
}

/// What an observer or a lightning rod faces, when that belongs to another segment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Link {
    pub from: usize,
    pub on: On,
    pub to: usize,
    /// So much further than the block is the place that `from` faces, at tick 0.
    pub ahead: i32,
}

/// Whether pistons may push what lands in the same tick as they do. It depends on the order in which blocks land whether that works, and these tables do not
/// know that: the builder asks the engine about every flyer that it is going to keep. More graphs work like this, and some get lighter. For the whole
/// program, as every table depends on it.
static SHARP: AtomicBool = AtomicBool::new(true);

/// To be called before anything is built.
pub fn set_sharp(on: bool) {
    SHARP.store(on, Relaxed);
}
pub fn sharp() -> bool {
    SHARP.load(Relaxed)
}

impl World {
    /// Only segments that move like this, all of slime.
    pub fn new(c: i32, segments: Vec<Track>) -> Self {
        World { c, slime: vec![true; segments.len()], segments, pistons: vec![], together: vec![], relays: vec![] }
    }

    /// Does a source of this segment certainly give power right before the events of tick t?
    pub fn powers(&self, z: usize, on: On, t: i32) -> bool {
        self.power(z, on, t, true)
    }
    fn power(&self, z: usize, on: On, t: i32, sure: bool) -> bool {
        match on {
            On::Still => self.segments[z].rests(t),
            On::Pulse => self.segments[z].pulses_at(t, sure),
            On::Early => self.segments[z].pulses_at(t + 2, sure),
        }
    }

    /// May a piston move blocks of both segments at tick t?
    fn joined(&self, s: usize, f: usize, t: i32) -> bool {
        let mut now = self.together.iter().filter(|j| j.tick == t as usize);
        // Both may be shoved by a third one.
        s == f || now.clone().any(|j| (j.of, j.with) == (s, f) || (j.of, j.with) == (f, s) || j.with == s && now.any(|k| (k.of, k.with) == (j.of, f)))
    }

    /// Does it give power right before the events of tick t? `sure`: certainly, or else maybe.
    fn live(&self, a: Atom, t: i32, sure: bool) -> bool {
        match a {
            Atom::Power(z, on) | Atom::Point(z, on) | Atom::Quasi(z, on) => self.power(z, on, t, sure),
            Atom::Under(z) => self.power(z, On::Pulse, t, sure),
            Atom::Through(r) => {
                let Link { from, on, to, ahead } = self.relays[r];
                self.power(from, on, t, sure) && self.segments[to].rests(t) && ahead + self.segments[from].made(t) == self.segments[to].made(t)
            }
            _ => false,
        }
    }

    /// The segments that this power hangs on: it is gone when one of them moves.
    fn holds(&self, a: Atom) -> [usize; 2] {
        match a {
            Atom::Power(z, _) | Atom::Point(z, _) | Atom::Quasi(z, _) | Atom::Under(z) => [z, z],
            Atom::Through(r) => [self.relays[r].from, self.relays[r].to],
            _ => unreachable!("only for power"),
        }
    }

    /// How often the pistons for segment s fire per cycle, if all that a column can do is done equally often.
    pub fn shots(&self, s: usize) -> usize {
        let mine: Vec<&Piston> = self.pistons.iter().filter(|q| q.victim == s).collect();
        let first = |q: &&&Piston| mine.iter().find(|p| p.column == q.column).is_some_and(|p| std::ptr::eq(*p, **q));
        mine.iter().filter(first).map(|q| {
            let pistons = mine.iter().filter(|p| p.column == q.column).count();
            pistons * q.firings().map(|roles| roles[0].shots.len()).sum::<usize>() / q.firings().count()
        }).sum()
    }

    /// The moves that a segment makes per cycle.
    pub fn steps(&self) -> i32 {
        self.segments.first().map_or(0, |s| s.made(self.c))
    }

    /// Things that are further apart than this along x never meet.
    pub fn reach(&self) -> i32 {
        2 * self.steps() + 5
    }

    /// How many numbers a set of offsets needs.
    pub fn words(&self) -> usize {
        (self.reach() as usize + 1).div_ceil(32)
    }

    /// Offsets `x of b - x of a` (at tick 0) that go wrong at some tick, when b is in the lane of `a` or beside it, as a set.
    pub fn clash(&self, a: Atom, b: Atom, side: bool, out: &mut [u64]) {
        out.fill(0);
        let (middle, reach) = (middle(out.len()), self.reach());
        for (i, j) in (0..self.roles(a)).flat_map(|i| (0..self.roles(b)).map(move |j| (i, j))) {
            for t in 0..self.c {
                // Things that are further apart than this do nothing to each other.
                // What something faces may be anywhere.
                let far = if matches!(a, Atom::Through(_)) || matches!(b, Atom::Through(_)) { reach } else { 2 };
                for gap in if side { -1..=1 } else { -far..=far } {
                    let d = gap + self.made(a, i, t) - self.made(b, j, t);
                    let bit = (d + middle) as usize;
                    if d.abs() <= reach && out[bit / 64] >> (bit % 64) & 1 == 0 && self.bad_then((a, i), (b, j), side, d, t) {
                        out[bit / 64] |= 1 << (bit % 64);
                    }
                }
            }
        }
    }

    /// How many ways it has to spend a cycle.
    fn roles(&self, a: Atom) -> usize {
        if let Atom::Piston(q) = a { self.pistons[q].roles.len() } else { 1 }
    }

    /// How far it is at the start of tick t, in role i.
    fn made(&self, a: Atom, i: usize, t: i32) -> i32 {
        match a {
            Atom::Piston(q) => self.pistons[q].roles[i].at(t),
            Atom::Through(r) => self.segments[self.relays[r].to].made(t),
            Atom::Glue(s) | Atom::Solid(s) | Atom::Slick(s) | Atom::Wire(s) | Atom::Power(s, _) | Atom::Point(s, _) | Atom::Quasi(s, _) | Atom::Under(s) | Atom::Eye(s) => self.segments[s].made(t),
        }
    }

    /// The same for one offset.
    pub fn clashes(&self, a: Atom, b: Atom, side: bool, d: i32) -> bool {
        d.abs() <= self.reach() && self.bad(a, b, side, d)
    }

    fn bad(&self, a: Atom, b: Atom, side: bool, d: i32) -> bool {
        (0..self.roles(a)).any(|i| (0..self.roles(b)).any(|j| (0..self.c).any(|t| self.bad_then((a, i), (b, j), side, d, t))))
    }

    /// Does it go wrong at tick t, when a piston among them has this role?
    fn bad_then(&self, (a, i): (Atom, usize), (b, j): (Atom, usize), side: bool, d: i32, t: i32) -> bool {
        use Atom::{Eye, Glue, Piston, Point, Power, Quasi, Slick, Solid, Through, Under, Wire};
        match (a, b) {
            (Piston(q), Piston(p)) => {
                let same = self.pistons[q].column == self.pistons[p].column;
                !(same && i == j) && self.pistons_clash((q, i), (p, j), side, d, t)
            }
            (Piston(_), _) => self.bad_then((b, j), (a, i), side, -d, t),
            (Wire(_), Piston(_)) => false,
            (_, Piston(q)) => self.piston_clash(a, &self.pistons[q], &self.pistons[q].roles[j], side, -d, t),
            // Nothing of another segment may be in there, not even at rest: it would have to come and go.
            (Eye(z), Glue(s) | Solid(s) | Slick(s)) => z != s && !side && d + self.segments[s].made(t) == self.segments[z].made(t),
            (Glue(_) | Solid(_) | Slick(_), Eye(_)) => self.bad_then((b, j), (a, i), side, -d, t),
            (Through(r), Glue(s) | Wire(s)) => {
                let Link { from, on, to, ahead } = self.relays[r];
                s != from && !side && (s, d) != (to, 0) && self.power(from, on, t, false) && d + self.segments[s].made(t) == ahead + self.segments[from].made(t)
            }
            // Glue of another segment at the output of an observer may pass the power on: then it is a `Through`, and glue of its own is Power.
            (Point(z, on), Glue(s) | Wire(s)) => !side && (z == s || self.power(z, on, t, false)) && d + self.segments[s].made(t) == self.segments[z].made(t),
            (Glue(_) | Wire(_), Through(_) | Point(..)) => self.bad_then((b, j), (a, i), side, -d, t),
            (Glue(s) | Solid(s) | Slick(s), Glue(f) | Solid(f) | Slick(f)) => {
                if s == f {
                    return !side && d == 0;
                }
                let sticks = |own: Atom, other: Atom| match (own, other) {
                    (Glue(i), Glue(j)) => self.slime[i] == self.slime[j],
                    (Glue(_), Solid(_)) => true,
                    _ => false,
                };
                let (one, two) = (&self.segments[s], &self.segments[f]);
                let (gap, go, too) = (d + two.made(t) - one.made(t), one.goes(t), two.goes(t));
                let touch = if side { gap == 0 } else { gap.abs() == 1 };
                // What is on its way stops a block that moves into it, but it does not stick.
                (!side && gap == 0) || !self.joined(s, f, t) && (!side && (go && gap == one.step(t) || too && gap == -two.step(t))
                    || touch && (go && two.rests(t) && sticks(a, b) || too && one.rests(t) && sticks(b, a)))
            }
            (Power(..) | Quasi(..) | Under(_) | Point(..) | Through(_) | Wire(_) | Eye(_), _) | (_, Power(..) | Quasi(..) | Under(_) | Point(..) | Through(_) | Wire(_)) => false,
        }
    }

    /// `d`: x of the block `a` minus x of the piston, at tick 0. Both positions are as of the start of tick t.
    fn piston_clash(&self, a: Atom, q: &Piston, role: &Role, side: bool, d: i32, t: i32) -> bool {
        let (since, back, goes) = (role.since(t), role.retracts(t), role.track.goes(t));
        let seg = match a {
            Atom::Glue(s) | Atom::Solid(s) | Atom::Slick(s) | Atom::Power(s, _) | Atom::Point(s, _) | Atom::Quasi(s, _) | Atom::Under(s) | Atom::Eye(s) => s,
            Atom::Through(r) => self.relays[r].to,
            Atom::Wire(_) | Atom::Piston(_) => unreachable!(),
        };
        let gap = d + self.segments[seg].made(t) - role.at(t);
        let beside = if side { gap == 0 } else { gap.abs() == 1 };
        match a {
            Atom::Eye(_) => !side && (gap == 0 || gap == q.face && since <= 2),
            Atom::Power(..) | Atom::Point(..) | Atom::Quasi(..) | Atom::Under(_) | Atom::Through(_) => {
                // Power matters when it starts to retract, and while it waits. (It may not even have it without an update, as that could come.)
                // When sharp, if both the piston and its power source move at tick t (and it wasn't powered at t-1, which t-1 checks), moving first cancels it.
                let carried_away = sharp() && !back && goes && self.holds(a).iter().any(|&z| self.segments[z].goes(t));
                let matters = back || role.loose(t) && !role.wait.has(t as usize) && !carried_away;
                matters && self.wrong(a, q.face, side, gap, back, q.sticky.then_some(q.victim), t)
                    // An observer updates the cell at its output and those around it when it starts and when it stops.
                    || matches!(a, Atom::Point(..)) && (beside || !side && gap == 0) && role.budded(t) > 0 && self.live(a, t, false) != self.live(a, t - 1, false)
            }
            _ => {
                let (go, own) = (self.segments[seg].goes(t), seg == q.victim);
                let carry = &role.carry[t as usize];
                let alone = !carry.any && carry.iter().next().is_some() && carry.iter().all(|s| self.joined(s, seg, t));
                if !side {
                    let pulls = q.sticky && back;
                    let (arm, pushes) = (gap == q.face, !q.sticky && since == 0);
                    let s_step = self.segments[seg].step(t);
                    if gap == 0
                        || (arm && since <= 2 && !(pushes && own))
                        || (go && gap + s_step == q.face && since <= 2 && !(pulls && own))
                        || (pulls && gap == 2 * q.face && !own && !matches!(a, Atom::Slick(_)))
                        || (go && gap == -s_step && !role.loose(t))
                        || (goes && gap == role.track.step(t) && !(go && s_step == role.track.step(t) && (alone || own && role.shoves.has(t as usize))))
                    {
                        return true;
                    }
                }
                if go && !own && !(role.budded(t) == 0 && self.joined(seg, q.victim, t)) && role.nudged(q.face, side, gap, t) {
                    return true;
                }
                // Moving glue takes the piston along, and so does anything that moves in from behind.
                let takes = go && if matches!(a, Atom::Glue(_)) { beside } else { !side && gap == -1 };
                takes && match since {
                    // One that comes in again at once is already extended/moving when other glue moves, so side glue skips it (behind is caught above).
                    0 => !back && (!own || q.sticky),
                    _ => role.loose(t) && !(goes && carry.has(seg)),
                }
            }
        }
    }

    /// Does `a` reach a piston that faces this way, if it is `gap` further than that?
    fn reaches(a: Atom, face: i32, side: bool, gap: i32) -> bool {
        match a {
            Atom::Point(..) | Atom::Under(_) => !side && gap == 0,
            _ if side => gap == 0,
            Atom::Quasi(..) => gap.abs() == 1,
            _ => gap.abs() == 1 && gap != face,
        }
    }

    /// Can `a` give a piston power at tick t, maybe by accident?
    pub fn wakes(&self, a: Atom, face: i32, side: bool, gap: i32, t: i32) -> bool {
        // What is at the output of a `Through` may be the piston itself, and what is above a `Quasi` that the piston is in powers it directly.
        let more = || match a {
            Atom::Through(r) => {
                let Link { from, on, to, ahead } = self.relays[r];
                !side && self.power(from, on, t, false) && gap + ahead + self.segments[from].made(t) == self.segments[to].made(t)
            }
            Atom::Quasi(..) => !side && gap == 0 && self.live(a, t, false),
            _ => false,
        };
        Self::reaches(a, face, side, gap) && self.live(a, t, false) || more()
    }

    /// The same for when it must not have any: while it waits, or when it is to retract. Then power that leaves in this very tick is gone, but not if that is
    /// because it retracts. `pulls`: the segment that it moves by that.
    pub fn wrong(&self, a: Atom, face: i32, side: bool, gap: i32, retracts: bool, pulls: Option<usize>, t: i32) -> bool {
        self.wakes(a, face, side, gap, t) && !(retracts && self.holds(a).iter().any(|&z| Some(z) != pulls && self.segments[z].goes(t)))
    }

    /// Does this power come out of the blue, from an observer? Then all that landed before is at rest already.
    pub fn sudden(&self, a: Atom, fire: i32) -> bool {
        !matches!(a, Atom::Power(_, On::Still) | Atom::Quasi(_, On::Still)) && !self.live(a, fire - 1, false)
    }

    /// Does `a` make a piston do exactly this shot, whatever comes first in each tick? `gap`: how much further than the piston it is when that fires.
    pub fn starts(&self, a: Atom, victim: usize, pull: bool, face: i32, side: bool, gap: i32, shot: Shot) -> bool {
        let (fire, c) = (shot.fire, self.c);
        if !Self::reaches(a, face, side, gap) || !self.live(a, fire, true) {
            return false;
        }
        let holds = self.holds(a);
        let quasi = matches!(a, Atom::Quasi(..));
        // It looks at what it has to push when the power comes. That is in the tick before if a block lands then, and others may land after it.
        let late = |s: usize| self.segments[s].goes(fire - MOVE);
        let pulse = self.sudden(a, fire);
        if !sharp() && (!pull && !pulse && late(victim) || quasi && holds.iter().any(|&z| late(z))) {
            return false;
        }
        // When the power goes. In the tick in which it fires only by its own push.
        let leaves = |t: i32| holds.iter().any(|&z| self.segments[z].goes(t));
        let taken = holds.iter().any(|&z| z != victim && self.segments[z].goes(fire));
        // For a pulse of no ticks the power has to go right after it fired, and an updater has to say so: the engine knows whether the order is right.
        if shot.zero() {
            return if pull { taken } else { leaves(fire) };
        }
        if leaves(fire) && (pull || taken) {
            return false;
        }
        let Some(gone) = (fire..fire + c).find(|&t| leaves(t) || !self.live(a, t, true)) else { return false };
        // It would wait for itself: what it pulls goes when it retracts, and the power goes with that.
        if pull && gone == shot.back() && self.live(a, gone, true) && !holds.iter().any(|&z| z != victim && self.segments[z].goes(gone)) {
            return false;
        }
        // Without an update it only notices that when its head has arrived.
        let back = if gone == fire { fire + MOVE } else if !quasi { gone } else if gone < fire + MOVE { fire + MOVE } else { return false };
        back == shot.back()
    }

    /// The same for one of its roles.
    pub fn trouble_in(&self, a: Atom, q: &Piston, role: &Role, side: bool, d: i32) -> Bits {
        (0..self.c).filter(|&t| self.piston_clash(a, q, role, side, d, t)).map(|t| t as usize).collect()
    }

    /// The ticks at which block `a` or power from it gets in the way of a piston, `d` as in `piston_clash`.
    pub fn trouble<'a>(&'a self, a: Atom, q: &'a Piston, side: bool, d: i32) -> impl Iterator<Item = usize> + 'a {
        (0..self.c).filter(move |&t| q.roles.iter().any(|role| self.piston_clash(a, q, role, side, d, t))).map(|t| t as usize)
    }

    /// For every offset from -reach on: does glue or any other block of segment s there get in the way of a piston?
    pub fn hits(&self, a: Atom, q: &Piston, side: bool) -> Bits {
        let (Atom::Glue(s) | Atom::Solid(s)) = a else { unreachable!("only for glue and solid blocks") };
        let (reach, mut out) = (self.reach(), Bits::default());
        for (role, t) in q.roles.iter().flat_map(|role| (0..self.c).map(move |t| (role, t))) {
            // What is beside it only matters when it moves.
            for gap in if !side { -2..3 } else if self.segments[s].goes(t) { -1..2 } else { 0..0 } {
                let d = gap + role.at(t) - self.segments[s].made(t);
                if d.abs() <= reach && !out.has((d + reach) as usize) && self.piston_clash(a, q, role, side, d, t) {
                    out.add((d + reach) as usize);
                }
            }
        }
        out
    }

    /// Is the piston ever where a block of segment s is? `d` as in `piston_clash`.
    pub fn inside(&self, s: usize, q: &Piston, d: i32) -> bool {
        q.roles.iter().any(|role| (0..self.c).any(|t| d + self.segments[s].made(t) == role.at(t)))
    }

    /// The ticks at which block `a` carries the piston in this role, `d` as in `piston_clash`.
    pub fn carried(&self, a: Atom, role: &Role, side: bool, d: i32) -> Bits {
        let (Atom::Glue(s) | Atom::Solid(s) | Atom::Slick(s)) = a else { return Bits::default() };
        let glue = matches!(a, Atom::Glue(_));
        (0..self.c).filter(|&t| {
            let s_step = self.segments[s].step(t);
            let gap = d + self.segments[s].made(t) - role.at(t);
            s_step != 0 && role.track.step(t) == s_step
                && if side { glue && gap == 0 } else { gap == -s_step || (glue && gap == s_step) }
        }).map(|t| t as usize).collect()
    }

    /// Where glue of segment s carries the piston in this role, and when: offsets, counted from -reach, and ticks.
    pub fn carriers(&self, s: usize, role: &Role, side: bool) -> Vec<(usize, usize)> {
        let gaps = if side { &[0][..] } else { &[-1, 1] };
        (0..self.c).filter(|&t| self.segments[s].goes(t) && role.track.goes(t)).flat_map(|t| gaps.iter().filter_map(move |gap| {
            let d = gap + role.at(t) - self.segments[s].made(t);
            (d.abs() <= self.reach()).then(|| ((d + self.reach()) as usize, t as usize))
        })).collect()
    }

    /// Does source `a` power the piston for all shots of this role?
    pub fn fires(&self, a: Atom, q: &Piston, role: &Role, side: bool, d: i32) -> bool {
        role.shots.iter().all(|&shot| self.fires_for(shot, a, q, role, side, d))
    }

    /// Does it for this shot, and as long as it has to stay out?
    pub fn fires_for(&self, shot: Shot, a: Atom, q: &Piston, role: &Role, side: bool, d: i32) -> bool {
        let z = match a {
            Atom::Power(z, _) | Atom::Point(z, _) | Atom::Quasi(z, _) | Atom::Under(z) => z,
            Atom::Through(r) => self.relays[r].to,
            _ => return false,
        };
        self.starts(a, q.victim, q.sticky, q.face, side, d + self.segments[z].made(shot.fire) - role.at(shot.fire), shot)
    }

    /// The x, compared with the piston's, both at tick 0, of a block of segment z that is `gap` further than the piston when that fires for the first time.
    pub fn beside(&self, z: usize, role: &Role, gap: i32) -> i32 {
        gap + role.at(role.fire()) - self.segments[z].made(role.fire())
    }

    /// Where its victim must have a block, compared with the piston's x: both at tick 0.
    pub fn contact(&self, q: &Piston, role: &Role) -> i32 {
        let (t, ahead) = (role.shots[0].hits(q.sticky), if q.sticky { 2 * q.face } else { q.face });
        role.at(t) + ahead - self.segments[q.victim].made(t)
    }

    /// Is its victim's block right against its head at the start of tick t?
    pub fn touches(&self, q: &Piston, role: &Role, t: i32) -> bool {
        role.at(t) + q.face == self.contact(q, role) + self.segments[q.victim].made(t)
    }
}

impl World {
    /// Two pistons, each with one of its roles; `d`: x of p minus x of q.
    fn pistons_clash(&self, (q, i): (usize, usize), (p, j): (usize, usize), side: bool, d: i32, t: i32) -> bool {
        let (q, p) = (&self.pistons[q], &self.pistons[p]);
        let (qr, pr) = (&q.roles[i], &p.roles[j]);
        let gap = d + pr.at(t) - qr.at(t);
        if nudges(q, qr, p, pr, side, gap, t) || nudges(p, pr, q, qr, side, -gap, t) {
            return true;
        }
        if side {
            return false;
        }
        let one = |q: &Piston, qr: &Role, pr: &Role, gap: i32| {
            let (since, i) = (qr.since(t), t as usize);
            let back = qr.retracts(t);
            (since <= 2 && (gap == q.face || (pr.track.goes(t) && gap + 1 == q.face)))
                || (q.sticky && back && gap == 2 * q.face)
                || (qr.track.goes(t) && gap == 1
                    && !(pr.track.goes(t) && qr.carry[i].alone().is_some() && qr.carry[i].alone() == pr.carry[i].alone()))
        };
        let arms = qr.since(t) <= 2 && pr.since(t) <= 2 && gap + p.face == q.face;
        gap == 0 || arms || one(q, qr, pr, gap) || one(p, pr, qr, -gap)
    }
}

impl Role {
    /// A piston that lost its power when it fired goes in at the first update after that, which has to be the one when its head arrives. How long ago it
    /// fired (or -1 and -2 right before that), if it is such a shot, or else -9.
    fn budded(&self, t: i32) -> i32 {
        let of = |shot: Shot| (t - shot.fire + 2).rem_euclid(self.track.c) - 2;
        self.shots.iter().filter(|shot| shot.hold == LOST).map(|&shot| of(shot)).find(|ago| (-2..=2).contains(ago)).unwrap_or(-9)
    }
    /// Does a block that starts a move at tick t, `gap` further, update it at the wrong time then? It does so where it leaves at once, and where it lands
    /// two ticks later.
    fn nudged(&self, face: i32, side: bool, gap: i32, t: i32) -> bool {
        let near = |gap: i32| if side { gap == 0 } else { gap.abs() == 1 && gap != face };
        match self.budded(t) {
            0..=2 => near(gap),
            -2 | -1 => near(gap + 1),
            _ => false,
        }
    }
}

/// Does piston p update q at the wrong time, when it moves, fires or comes in? See `Role::budded`.
fn nudges(q: &Piston, qr: &Role, p: &Piston, pr: &Role, side: bool, gap: i32, t: i32) -> bool {
    let ago = qr.budded(t);
    if ago < -2 {
        return false;
    }
    // The stroke of q itself may take it along.
    let along = ago == 0 && pr.carry[t as usize].has(q.victim);
    let near = |gap: i32| if side { gap == 0 } else { gap.abs() == 1 && gap != q.face };
    let acts = pr.since(t) == 0 || pr.retracts(t);
    pr.track.goes(t) && !along && qr.nudged(q.face, side, gap, t) || acts && (near(gap) || near(gap + p.face))
}
