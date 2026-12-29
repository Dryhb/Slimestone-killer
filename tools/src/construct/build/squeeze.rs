//! What changes a flyer: the squeezers, and what they need.
use super::{Builder, State, Weighed, Weights, At, Group, Bits, Job, Never, Placed, lane};

/// Changes a flyer near a place to make it lighter. Nothing if that does not work out, or if the energy would get above the last number.
type Squeezer = fn(&mut Builder, &State, At, f64) -> Option<Weighed>;
/// All squeezers: the name, how many of the turns it gets, and what it does.
pub(super) const SQUEEZERS: [(&str, usize, Squeezer); 5] = [
    ("replace", 43, |b, state, at, most| b.replace(state, at, most)),
    ("share", 7, |b, state, at, most| b.reshare(state, at, most)),
    ("glue", 8, |b, state, at, most| b.reglue(state, at, most)),
    ("repower", 6, |b, state, at, most| b.repower(state, at, most)),
    ("rung", 0, |b, state, at, most| b.rung(state, at, most)),
];
/// The number of "rung", and how many turns it gets if the timing has pins (`Plan::pinned`). Without them it never has one.
pub(super) const RUNG: usize = 4;
pub(super) const RUNGS: usize = 14;
/// So many places are compared for the second piston of a rung: only a few of them are beside the first one.
pub(super) const MATES: usize = 16;
/// So much more energy than allowed a flyer may have while a piston waits for the one that updates it: what `Builder::energy` adds for that.
const WAITS: f64 = 1.35;

/// One in so many turns goes with what is seldom better and takes long to look through, see `Builder::rich`.
pub(super) const SELDOM: usize = 4;

impl Builder<'_> {
    /// The moves of a group that are left after these shares, in all and per arrow. None if they do not go together.
    pub(super) fn left(group: &Group, choice: &[usize]) -> Option<(Bits, Vec<usize>)> {
        let (mut left, mut counts) = (group.moves.clone(), group.counts.clone());
        for share in choice.iter().map(|&share| &group.shares[share]) {
            if !share.moves.within(&left) || share.moves.count() > counts[share.arrow] {
                return None;
            }
            left = left.minus(&share.moves);
            counts[share.arrow] -= share.moves.count();
        }
        Some((left, counts))
    }

    /// Completes the choice for a group and its images at random, with what the materials allow. Returns the pistons
    /// to place.
    pub(super) fn share(&mut self, state: &mut State, group: usize) -> Option<Vec<Job>> {
        let (plan, g) = (self.plan, &self.plan.groups[group]);
        let mut jobs = vec![];
        let wish = if self.alike { self.wish(state, group) } else { vec![] };
        loop {
            let (left, counts) = Self::left(g, &state.choice[group])?;
            if left.is_empty() {
                return Some(jobs);
            }
            let (same, mut never) = (Some(&state.ties.0[..]), Never::new());
            let mut options: Vec<Vec<(usize, usize)>> = plan.next(g, &left, &counts, same).filter_map(|(share, ..)| {
                let images = state.shares(group, share)?;
                let here: Vec<usize> = images.iter().filter(|i| i.0 == group).map(|i| i.1).collect();
                let (left, counts) = Self::left(g, &[&state.choice[group], &here[..]].concat())?;
                plan.covers(g, &left, &counts, same, &mut never).then_some(images)
            }).collect();
            if options.is_empty() {
                return None;
            }
            if options.iter().any(|images| wish.contains(&images[0].1)) {
                options.retain(|images| wish.contains(&images[0].1));
            }
            // Where one piston can do several moves by shoving there are many more ways, but seldom better ones: those get their turn now and then.
            let shoves = |images: &Vec<(usize, usize)>| !g.shares[images[0].1].shoves.is_empty();
            if options.iter().any(|images| !shoves(images)) && options.iter().any(shoves) {
                options.retain(|images| shoves(images) == self.rich);
            }
            let likely: Vec<f64> = options.iter().map(|images| self.tables.likely[group][images[0].1]).collect();
            let images = options.swap_remove(self.mixer.weighted(&likely));
            jobs.extend((0..g.shares[images[0].1].pistons).map(|i| (group, images[0].1, i)));
            for (group, share) in images {
                if let Some(source) = self.tables.apart[group][share] {
                    state.ties.tie(plan.groups[group].victim, &[source as u32]).then_some(())?;
                }
                state.choice.push(group, share);
            }
        }
    }

    /// The first `count` of these pistons that are not images of each other: the orbit and the job of each.
    pub(super) fn some<'b>(pistons: impl Iterator<Item = &'b Placed>, count: usize) -> Vec<(usize, Job)> {
        let mut out: Vec<(usize, Job)> = vec![];
        for p in pistons {
            if out.len() < count && out.iter().all(|o| o.0 != p.orbit) {
                out.push((p.orbit, p.job));
            }
        }
        out
    }

    /// A place in the flyer, mostly near one of the heavy segments.
    pub(super) fn somewhere(&mut self, state: &State, weights: &Weights) -> At {
        let loads = self.felt(weights);
        let prices: Vec<f64> = loads.iter().map(|&load| self.price.of(load)).collect();
        let heavy = self.mixer.weighted(&prices);
        let own: Vec<&Placed> = state.pistons.iter().filter(|p| self.plan.world.pistons[p.spot].victim == heavy || p.needs.iter().any(|n| n.0 == heavy)).collect();
        let mut any = || if own.is_empty() { state.pistons[self.mixer.below(state.pistons.len())].at } else { own[self.mixer.below(own.len())].at };
        (any().0, any().1)
    }

    /// The pistons, those closest to a place first.
    fn near<'b>(&mut self, state: &'b State, (i, x): At) -> Vec<&'b Placed> {
        let (y, z) = lane(i);
        let mut near: Vec<(i32, &Placed)> = state.pistons.iter().map(|p| {
            let to = lane(p.at.0);
            ((to.0 - y).abs() + (to.1 - z).abs() + (p.at.1 - x).abs() + self.mixer.below(3) as i32, p)
        }).collect();
        near.sort_by_key(|n| (n.0, n.1.job));
        near.into_iter().map(|n| n.1).collect()
    }

    /// Lets one of the squeezers change the flyer near a place.
    pub(super) fn change(&mut self, state: &State, at: At, most: f64) -> Option<Weighed> {
        let mut turn = self.mixer.below(self.mix.iter().sum());
        let which = self.mix.iter().position(|&turns| {
            let own = turn < turns;
            turn = turn.wrapping_sub(turns);
            own
        })?;
        self.used = which;
        SQUEEZERS[which].2(self, state, at, most)
    }

    /// One of the pistons closest to a place.
    fn close<'b>(&mut self, state: &'b State, at: At) -> &'b Placed {
        let near = self.near(state, at);
        near[self.mixer.below(near.len().min(6))]
    }

    /// Puts these pistons in, in any order.
    pub(super) fn insert_all(&mut self, state: State, mut jobs: Vec<Job>, most: f64) -> Option<Weighed> {
        self.mixer.shuffle(&mut jobs);
        let mut now = self.weigh(state);
        for job in jobs {
            now = self.insert(&now, job, 4, most)?;
        }
        Some(now)
    }

    /// Takes some neighbouring pistons out and puts them back.
    fn replace(&mut self, state: &State, mut at: At, most: f64) -> Option<Weighed> {
        if self.mixer.below(2) == 0 {
            at = self.close(state, at).at;
        }
        let gone = Self::some(self.near(state, at).into_iter(), 1 + self.mixer.below(6));
        let mut next = state.clone();
        self.remove(&mut next, |p| gone.iter().any(|g| g.0 == p.orbit));
        self.insert_all(next, gone.into_iter().map(|g| g.1).collect(), most)
    }

    /// Shares out some of the moves of a segment another way.
    fn reshare(&mut self, state: &State, at: At, most: f64) -> Option<Weighed> {
        let g = self.close(state, at).job.0;
        let mut gone = state.choice[g].to_vec();
        self.mixer.shuffle(&mut gone);
        gone.truncate(1 + self.mixer.below(gone.len()));
        let gone: Vec<(usize, usize)> = gone.into_iter().filter_map(|share| state.shares(g, share)).flatten().collect();
        let mut next = state.clone();
        next.choice.retain(|g, share| !gone.contains(&(g, share)));
        self.remove(&mut next, |p| gone.contains(&(p.job.0, p.job.1)));
        let jobs = self.share(&mut next, g)?;
        self.rejoin(&mut next).ok()?;
        self.insert_all(next, jobs, most)
    }

    /// The same pistons, other glue between them.
    fn reglue(&mut self, state: &State, at: At, most: f64) -> Option<Weighed> {
        if self.loose {
            return self.replace(state, at, most);
        }
        self.steps += 1;
        let close = self.close(state, at);
        let s = if self.mixer.below(2) == 0 { close.needs.last().map_or(self.plan.world.pistons[close.spot].victim, |n| n.0) } else { self.plan.world.pistons[close.spot].victim };
        let mut next = state.clone();
        for s in state.segments(s) {
            self.bare(&mut next, s);
        }
        let bare = next.clone();
        self.join(&bare, &mut next, &[s])?;
        let s = next.segments(s).min().unwrap();
        self.prune(&mut next, s);
        Some(self.weigh(next))
    }

    /// Removes all pistons powered by a segment that currently carries >= 2 redstone blocks and re-inserts them together
    /// so their old scattered redstone blocks prune away and they can re-cluster around a shared source.
    fn repower(&mut self, state: &State, at: At, most: f64) -> Option<Weighed> {
        let mut counts = vec![0usize; self.n];
        for o in state.sources.iter().flatten() {
            if matches!(o.kind, super::Kind::Redstone) {
                counts[o.segment] += 1;
            }
        }
        let target = (0..self.n).filter(|&s| counts[s] >= 2).max_by_key(|&s| counts[s]);
        let Some(seg) = target else {
            return self.replace(state, at, most);
        };
        let rs_ids: Vec<usize> = state.sources.iter().enumerate()
            .filter_map(|(i, o)| o.as_ref().filter(|o| o.segment == seg && matches!(o.kind, super::Kind::Redstone)).map(|_| i))
            .collect();
        let gone = Self::some(state.pistons.iter().filter(|p| rs_ids.contains(&p.source)), 8);
        if gone.is_empty() {
            return self.replace(state, at, most);
        }
        let mut next = state.clone();
        self.remove(&mut next, |p| gone.iter().any(|g| g.0 == p.orbit));
        self.insert_all(next, gone.into_iter().map(|g| g.1).collect(), most)
    }

    /// Takes out a push and the pull that goes the other way between the same segments at the same tick, and puts both back, one right after the other.
    /// They update each other (see `ring`), so one of them alone is no good anywhere, and moving them one by one never gets past that. Now and then it takes all
    /// pistons between these two segments, as their rungs want to be in one row.
    fn rung(&mut self, state: &State, at: At, most: f64) -> Option<Weighed> {
        let plan = self.plan;
        let ends = |p: &Placed| (plan.spots[p.spot].source, plan.world.pistons[p.spot].victim);
        let fire = |p: &Placed| plan.world.pistons[p.spot].roles[0].fire();
        let one = self.close(state, at);
        let ((a, b), tick, row) = (ends(one), fire(one), self.mixer.below(3) == 0);
        let of = |p: &&Placed| (ends(p) == (a, b) || ends(p) == (b, a)) && (row || fire(p) == tick);
        let mut all: Vec<(i32, bool, &Placed)> = state.pistons.iter().filter(of).map(|p| (fire(p), plan.world.pistons[p.spot].sticky, p)).collect();
        // The push first, as the redstone block on its victim can power both.
        all.sort_by_key(|p| (p.0, p.1));
        let gone = Self::some(all.iter().map(|p| p.2), usize::MAX);
        if gone.len() < 2 {
            return self.replace(state, at, most);
        }
        let kinds: Vec<(i32, bool)> = gone.iter().map(|g| all.iter().find(|p| p.2.job == g.1).map_or((0, false), |p| (p.0, p.1))).collect();
        let mut next = state.clone();
        self.remove(&mut next, |p| gone.iter().any(|g| g.0 == p.orbit));
        let mut now = self.weigh(next);
        for (k, &(_, job)) in gone.iter().enumerate() {
            let waits = kinds.get(k + 1).is_some_and(|mate| *mate == (kinds[k].0, true)) && !kinds[k].1;
            now = self.insert(&now, job, if kinds[k].1 { MATES } else { 4 }, if waits { most * WAITS } else { most })?;
        }
        Some(now)
    }
}
