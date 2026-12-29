//! What a flyer weighs, and what it costs to make a segment heavier.
use super::{Shove, Arc, FAR, Builder, State, Riders, Lanes, Lists, Placed, SIDE, RIDE_BESIDE, RIDE_GLUE, RIDE_OTHER, RIDES, Near, loads};

/// What a segment costs, by its weight. The more a next block costs compared with the last one, the more it counts how heavy the
/// heaviest segments are, and the less how heavy all of them are together.
pub(super) struct Price(Vec<f64>);
impl Price {
    pub(super) fn new(growth: f64) -> Arc<Self> {
        Arc::new(Price((0..1200).map(|weight| growth.powi(weight)).collect()))
    }
    pub(super) fn of(&self, load: usize) -> f64 {
        // Beyond what a number can hold the last price counts for every block.
        self.0.get(load).copied().unwrap_or_else(|| self.0[self.0.len() - 1] * (load + 2 - self.0.len()) as f64)
    }
    pub(super) fn all(&self, loads: &[usize]) -> f64 {
        loads.iter().map(|&l| self.of(l)).sum()
    }
    /// What `c` more blocks on segment s cost.
    pub(super) fn extra(&self, loads: &[usize], s: usize, c: u16) -> f64 {
        if c == FAR { f64::INFINITY } else { self.of(loads[s] + c as usize) - self.of(loads[s]) }
    }
    /// How many more blocks on a segment cost at most this, up to `most`.
    pub(super) fn fit(&self, load: usize, room: f64, most: u16) -> u16 {
        let (mut fits, mut high) = (0, most + 1);
        while high - fits > 1 {
            let middle = fits + (high - fits) / 2;
            if self.of(load + middle as usize) - self.of(load) <= room { fits = middle } else { high = middle }
        }
        fits
    }
}

/// The blocks of each segment, the pistons that it carries at each tick, and the number of uncovered 0-tick pistons.
pub(super) type Weights = (Vec<usize>, Vec<u16>, usize);
/// A state with its weights.
pub(super) type Weighed = (State, Weights);

/// So many blocks more a segment seems to have if it is always one of the heaviest.
const PRESS: f64 = 13.0;
/// The number of turns that count as lately.
const LATELY: f64 = 85.0;

/// Loads, the heaviest first.
pub(super) fn ranked(loads: &[usize]) -> Vec<usize> {
    let mut list = loads.to_vec();
    list.sort_by(|a, b| b.cmp(a));
    list
}

/// A PL with fractions: it counts the lighter segments a little.
pub fn weight(loads: &[usize]) -> f64 {
    loads.iter().map(|&l| 1.6f64.powi(l as i32)).sum::<f64>().log(1.6)
}

/// How many blocks are too many for this push limit, all segments together.
pub fn too_many(loads: &[usize], limit: usize) -> usize {
    loads.iter().map(|&l| l.saturating_sub(limit)).sum()
}

/// How light a flyer is, lower is lighter: the PL, and after the point how heavy its segments are together.
pub fn score(loads: &[usize]) -> f64 {
    let most = loads.iter().copied().max().unwrap_or(0);
    most as f64 + loads.iter().map(|&l| 1.6f64.powi(l as i32 - most as i32)).sum::<f64>() / 1e3
}

impl Builder<'_> {
    /// Blocks that each segment moves.
    pub(super) fn loads(&self, state: &State) -> Vec<usize> {
        self.sums(&self.weights(state))
    }
    pub(super) fn sums(&self, (own, ride, _): &Weights) -> Vec<usize> {
        (0..self.n).map(|s| own[s] + self.riders(ride, s)).collect()
    }

    /// Blocks that a segment only seems to have, for its price: the more, the more often it was one of the heaviest lately. So the segment that
    /// is hard to make lighter costs more and more, until others give way.
    pub(super) fn press(&self, s: usize) -> usize {
        (PRESS * self.heaviest[s]).round() as usize
    }
    /// How heavy each segment seems.
    pub(super) fn felt(&self, (own, ride, _): &Weights) -> Vec<usize> {
        (0..self.n).map(|s| own[s] + self.riders(ride, s) + self.press(s)).collect()
    }
    /// Looks which segments are the heaviest now.
    pub(super) fn notice(&mut self, weights: &Weights) {
        let loads = self.sums(weights);
        let most = loads.iter().max().copied();
        for (often, &load) in self.heaviest.iter_mut().zip(&loads) {
            *often += (f64::from(u8::from(Some(load) == most)) - *often) / LATELY;
        }
    }

    /// Every shove with these shares of the moves: a segment brings a piston and that takes its victim along.
    pub(super) fn shoves(&self, choice: &Lists<usize>) -> Vec<Shove> {
        choice.iter().zip(&self.plan.groups).flat_map(|(shares, group)| shares.iter().map(move |&share| (group.victim, &group.shares[share])))
            .flat_map(|(victim, share)| {
                share.shoves.iter().filter_map(move |tick| Some(Shove { of: share.by?, with: victim, tick }))
            }).collect()
    }

    /// The same with the segment that a stroke really moves first, as that may be shoved too. Those that shove each other in a round are left out:
    /// nothing moves them.
    pub(super) fn chains(all: &[Shove]) -> Vec<Shove> {
        all.iter().filter_map(|&shove| {
            let mut first = shove.of;
            for _ in 0..=all.len() {
                match all.iter().find(|s| (s.with, s.tick) == (first, shove.tick)) {
                    None => return Some(Shove { of: first, ..shove }),
                    Some(before) => first = before.of,
                }
            }
            None
        }).collect()
    }

    /// See `Weights`. It takes long, so whoever goes on from a state keeps them.
    pub(super) fn weights(&self, state: &State) -> Weights {
        let chains = Self::chains(&self.shoves(&state.choice));
        let mut ride = if self.tables.clock == 1 { self.ride::<true>(state, &chains) } else { self.ride::<false>(state, &chains) };
        let mut own: Vec<usize> = state.glue.iter().zip(&self.plan.extra).map(|(glue, extra)| glue.len() + extra).collect();
        (0..self.n).for_each(|s| own[s] += self.ghosts(state, s).len());
        state.sources.iter().flatten().for_each(|s| own[s.segment] += 1);
        // A stroke that shoves another segment moves all of that too.
        let c = self.plan.world.c as usize;
        for shove in &chains { ride[shove.of * c + shove.tick] += own[shove.with] as u16; }
        // Updaters ride along with the segments that carry them.
        for p in &state.pistons {
            let Some(u) = p.updater else { continue };
            let role = &self.plan.world.pistons[p.spot].roles[0];
            for t in role.track.moves.iter() {
                let u_x = u.at.1 + role.track.made(t as i32);
                let mut by = super::Bits::default();
                for (s, at) in state.glue.every() {
                    let seg = &self.plan.world.segments[s];
                    if !seg.goes(t as i32) { continue; }
                    let g_x = at.1 + seg.made(t as i32);
                    let dl = { let (a, b) = (super::lane(u.at.0), super::lane(at.0)); (a.0 - b.0).abs() + (a.1 - b.1).abs() };
                    if (dl == 1 && g_x == u_x) || (dl == 0 && (g_x - u_x).abs() == 1) { by.add(s); }
                }
                for o in state.sources.iter().flatten() {
                    let seg = &self.plan.world.segments[o.segment];
                    if !seg.goes(t as i32) { continue; }
                    if o.at.0 == u.at.0 && o.at.1 + seg.made(t as i32) == u_x - 1 { by.add(o.segment); }
                }
                let mut all = super::Bits::default();
                for s in by.iter() {
                    all.add(s);
                    for shove in chains.iter().filter(|sh| sh.with == s && sh.tick == t) { all.add(shove.of); }
                }
                for s in all.iter() { ride[s * c + t] += 1; }
            }
        }
        let uncovered = if self.tables.has_zero { self.uncovered_zeros(state) } else { 0 };
        (own, ride, uncovered)
    }

    /// Counts 0-tick pistons in `state` that do not yet have a same-tick neighbor update (adjacent moving block of another segment,
    /// another same-tick piston/head, or an attached updater).
    fn uncovered_zeros(&self, state: &State) -> usize {
        let world = &self.plan.world;
        let c = world.c;
        let dist = |a: (i32, i32), ax: i32, b: (i32, i32), bx: i32| (a.0 - b.0).abs() + (a.1 - b.1).abs() + (ax - bx).abs();
        let mut count = 0;
        for (i, p) in state.pistons.iter().enumerate() {
            if p.updater.is_some() { continue; }
            let q = &world.pistons[p.spot];
            let role = &q.roles[0];
            if !role.shots.iter().any(|s| s.zero()) { continue; }
            let pl = super::lane(p.at.0);
            let ok = role.shots.iter().filter(|s| s.zero()).all(|shot| {
                let f = shot.fire.rem_euclid(c);
                let p_x = p.at.1 + role.at(f);
                let by_glue = state.glue.every().any(|(s, gat)| {
                    s != q.victim && world.segments[s].goes(f)
                        && dist(super::lane(gat.0), gat.1 + world.segments[s].made(f), pl, p_x) == 1
                });
                if by_glue { return true; }
                let by_src = state.sources.iter().flatten().any(|o| {
                    o.segment != q.victim && world.segments[o.segment].goes(f)
                        && dist(super::lane(o.at.0), o.at.1 + world.segments[o.segment].made(f), pl, p_x) == 1
                });
                if by_src { return true; }
                state.pistons.iter().enumerate().any(|(j, other)| {
                    if j == i { return false; }
                    let oq = &world.pistons[other.spot];
                    let or = &oq.roles[0];
                    if !(or.since(f) == 0 || or.retracts(f)) { return false; }
                    let ol = super::lane(other.at.0);
                    let ox = other.at.1 + or.at(f);
                    dist(ol, ox, pl, p_x) == 1 || dist(ol, ox + oq.face, pl, p_x) == 1
                })
            });
            if !ok { count += 1; }
        }
        count
    }

    /// Per segment and tick: the pistons that it carries, with those of segments that it shoves. `SMALL`: one number is enough for all ticks.
    fn ride<const SMALL: bool>(&self, state: &State, chains: &[Shove]) -> Vec<u16> {
        let (long, clock) = (2 * self.tables.near as usize + 1, if SMALL { 1 } else { self.tables.clock });
        let mut riders = Riders::new(self.n, self.plan.world.c as usize);
        let (glue, others) = (Lanes::new(state.glue.every()), Lanes::new(state.sources.iter().flatten().map(|o| (o.segment, o.at))));
        // With the glue of all pistons of a column, as they take turns.
        let mut pistons: Vec<(usize, &Placed)> = state.pistons.iter().map(|p| (self.plan.world.pistons[p.spot].column, p)).collect();
        pistons.sort_unstable_by_key(|p| p.0);
        for column in pistons.chunk_by(|a, b| a.0 == b.0) {
            let roles = self.tables.rides[column[0].1.spot].len();
            riders.column(roles, column.len(), roles.saturating_sub(column.len()));
            for (k, &(_, p)) in column.iter().enumerate() {
                let beside = SIDE.iter().map(|&d| (RIDE_BESIDE, glue.at(p.at.0.wrapping_add(d))));
                for (kind, blocks) in beside.chain([(RIDE_GLUE, glue.at(p.at.0)), (RIDE_OTHER, others.at(p.at.0))]) {
                    for &(s, x) in blocks {
                        let dx = (x - p.at.1 + self.tables.near) as usize;
                        if dx < long {
                            let from = ((s as usize * RIDES + kind) * long + dx) * clock;
                            for (j, role) in self.tables.rides[p.spot].iter().enumerate() {
                                (0..clock).for_each(|w| riders.add(k, j, s as usize, w, role[from + w]));
                                for shove in chains.iter().filter(|shove| shove.with == s as usize && role[from + shove.tick / 64] >> (shove.tick % 64) & 1 == 1) {
                                    riders.add(k, j, shove.of, shove.tick / 64, 1 << (shove.tick % 64));
                                }
                            }
                        }
                    }
                }
            }
            riders.done();
        }
        riders.most()
    }

    /// The most pistons that segment s carries at any tick.
    pub(super) fn riders(&self, ride: &[u16], s: usize) -> usize {
        let c = self.plan.world.c as usize;
        *ride[s * c..(s + 1) * c].iter().max().unwrap() as usize
    }

    /// What carries a piston of this spot with one of its sets of glue.
    pub(super) fn carriers<'b>(&self, spot: usize, set: &'b [Near]) -> impl Iterator<Item = Near> + Clone + 'b {
        let want = &self.plan.spots[spot];
        let front = Near { segment: self.plan.world.pistons[spot].victim, side: false, dx: want.contact + want.plate };
        [front].into_iter().chain(set.iter().copied())
    }

    /// The ticks at which glue there takes a piston along that has this role, if it ever does.
    pub(super) fn taken<'b>(&self, role: &'b [u64], n: &Near) -> Option<&'b [u64]> {
        let (long, clock, dx) = (2 * self.tables.near as usize + 1, self.tables.clock, (n.dx + self.tables.near) as usize);
        let from = ((n.segment * RIDES + if n.side { RIDE_BESIDE } else { RIDE_GLUE }) * long + dx) * clock;
        (dx < long).then(|| &role[from..from + clock])
    }

    /// Does this for all ticks at which segment s carries a piston that has these blocks.
    pub(super) fn ticks(&self, role: &[u64], s: usize, near: &[Near], mut each: impl FnMut(usize)) {
        for w in 0..self.tables.clock {
            let ticks = near.iter().filter(|n| n.segment == s).fold(0, |ticks, n| ticks | self.taken(role, n).map_or(0, |ticks| ticks[w]));
            loads::each(ticks, |t| each(64 * w + t));
        }
    }

    pub(super) fn weigh(&self, state: State) -> Weighed {
        let weights = self.weights(&state);
        (state, weights)
    }

    pub(super) fn energy(&self, weights: &Weights) -> f64 {
        let base = self.price.all(&self.felt(weights));
        if weights.2 == 0 { base } else { base * (1.0 + 0.35 * weights.2 as f64) }
    }
}

#[cfg(test)]
mod tests {
    use super::too_many;

    #[test]
    fn only_blocks_above_the_limit_are_too_many() {
        assert_eq!(too_many(&[17, 15, 14, 9], 14), 4);
        assert_eq!(too_many(&[14; 40], 14), 0);
    }
}
