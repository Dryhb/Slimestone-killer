//! Puts a piston where it costs least, with its glue and power, and takes pistons out.
use super::{Spot, Near, At, Atom, SIDE, Feed, OBSERVER, On, BLOCK, PULSE, Builder, State, Weighed, Placed, Job, FAR, Area, Window, KINDS, Market, Miss, Costs, places, Few, ANY, GLUE, Source, Kind, ROW, beyond, lane, step};
use std::borrow::Cow;

/// A piston is first looked a place for with no longer path of new glue than this, which is nearly always enough, and then with any.
const SHORT: u16 = 6;

impl Spot {
    /// What may power it. Only with `rich` also glue of other segments, see `Builder::rich`.
    pub(super) fn powers(&self, rich: bool) -> impl Iterator<Item = &Feed> {
        self.feeds.iter().filter(move |f| rich || f.relay.is_none())
    }
    /// Can one redstone block here push it along and give it power?
    pub(super) fn both(&self, n: &Near) -> bool {
        n.behind() && self.feeds.iter().any(|f| !f.direct && !f.glue && !f.above && f.near == *n)
    }
    /// How far along x the blocks that it needs can be.
    pub(super) fn far(&self) -> i32 {
        let blocks = self.covers.iter().flatten().chain(self.feeds.iter().map(|f| &f.near));
        blocks.map(|n| n.dx).chain([self.contact, self.contact + self.plate]).map(i32::abs).max().unwrap_or(0) + 1
    }
    /// Does this block fire the piston if that is at `at`?
    pub(super) fn fed(&self, at: At, (atom, (i, x)): (Atom, At)) -> bool {
        self.feeds.iter().any(|f| atom == f.atom() && x == at.1 + f.near.dx
            && if f.near.side { SIDE.iter().any(|&d| at.0.wrapping_add(d) == i) } else { i == at.0 })
    }
}

impl Feed {
    pub(super) fn kind(&self) -> usize {
        if self.relay.is_some() {
            return GLUE;
        }
        if self.direct { OBSERVER } else if self.on == On::Still { BLOCK } else { PULSE }
    }
}

impl Builder<'_> {
    /// Takes pistons out, with the glue and power that only they need. False if two materials are not enough for what is left: only a new
    /// choice can do that.
    pub(super) fn remove(&mut self, state: &mut State, gone: impl Fn(&Placed) -> bool) -> bool {
        let mut touched = vec![false; self.n];
        state.pistons.retain(|p| {
            let gone = gone(p);
            if gone {
                p.needs.iter().for_each(|n| touched[n.0] = true);
            }
            !gone
        });
        let mut used = vec![false; state.sources.len()];
        state.pistons.iter().flat_map(|p| p.blocks.iter().chain([&p.source])).for_each(|&i| used[i] = true);
        for (source, used) in state.sources.iter_mut().zip(used) {
            if !used {
                source.take().iter().for_each(|o| [o.segment, self.passer(o)].iter().for_each(|&s| touched[s] = true));
            }
        }
        for s in (0..self.n).filter(|&s| touched[s] && state.leads(s)).collect::<Vec<_>>() {
            self.prune(state, s);
        }
        self.untie(state)
    }

    /// Puts a piston where it costs least: tries the `tries` places that look cheapest. Nothing if the energy would get above `most`.
    pub(super) fn insert(&mut self, state: &Weighed, job: Job, tries: usize, most: f64) -> Option<Weighed> {
        self.steps += 1;
        self.settled = false;
        self.insert_near(state, job, tries, SHORT, most).or_else(|| if self.settled { None } else { self.insert_near(state, job, tries, FAR - 2, most) })
    }

    /// The same, with no new glue further than `deep` from what is there.
    fn insert_near(&mut self, (state, weights): &Weighed, job: Job, tries: usize, deep: u16, most: f64) -> Option<Weighed> {
        let (plan, prices) = (self.plan, self.price.clone());
        let atoms = self.atoms(state);
        let mut area = Area::new(&atoms);
        let w = Window::new(&area);
        let group = &plan.groups[job.0];
        let column = self.column(state, job);
        let around = self.tables.around(plan, job, self.rich);
        let options: Vec<(usize, usize, usize)> = self.spots(state, job, column).map(|(k, spot)| (spot, around.of[k], around.alike[k])).collect();
        let loads = self.felt(weights);
        let before = self.price.all(&loads);
        let room = (most - before) / state.order() as f64;
        // So many blocks of a segment still fit in the energy that is left.
        let limit = deep;
        let deep: Vec<u16> = loads.iter().map(|&load| prices.fit(load, room, limit)).collect();
        self.settled |= deep.iter().any(|&d| d < limit);
        // It touches both segments, so it is close to the glue that they have.
        let far = options.iter().map(|o| around.needs[o.1].far).max()?;
        let there: Vec<Cow<[At]>> = (0..self.n).map(|s| self.there(state, s)).collect();
        let close = |area: &mut Area, s: usize| area.close(&there[s], i32::from(deep[s]) + 2, Some(i32::from(deep[s]) + far));
        if !close(&mut area, group.victim) {
            return None;
        }
        let source = plan.spots[options.first()?.0].source;
        if options.iter().all(|o| plan.spots[o.0].source == source) && !close(&mut area, source) {
            return None;
        }
        // What the spots ask of every segment.
        let mut asked = vec![[false; KINDS]; self.n];
        let wants = around.used(options.iter().map(|o| o.1));
        wants.iter().map(|&i| &around.wants[i]).for_each(|want| asked[want.near.segment][want.what] = true);
        for from in wants.iter().filter_map(|&i| around.wants[i].from) { asked[from.0][OBSERVER] = true; }
        for &kind in &[BLOCK, OBSERVER] { asked[group.victim][kind] |= options.iter().any(|o| plan.spots[o.0].plate > 0); }
        // All places where the blocks around its pistons may be.
        let mut news: Vec<Atom> = vec![];
        let wanted: Vec<usize> = (0..self.n).filter(|&s| asked[s].contains(&true) && close(&mut area.clone(), s)).collect();
        for &s in &wanted {
            let want = |of: &[usize]| of.iter().any(|&k| asked[s][k]);
            news.push(Atom::Glue(s));
            news.extend(want(&[BLOCK, OBSERVER]).then_some(Atom::Solid(s)));
            if want(&[BLOCK]) { news.extend([Atom::Power(s, On::Still), Atom::Quasi(s, On::Still)]); }
            news.extend(want(&[PULSE]).then_some(Atom::Power(s, On::Pulse)));
        }
        let mut places = std::mem::take(&mut self.free);
        self.free(state, &atoms, &news, &area, &w, &mut places);
        // A redstone block also needs the place below it to be free for its other power.
        let (row, first) = (w.sides()[0], area.rows(&w).next().map_or(0, |r| r.start));
        for k in (0..news.len()).filter(|&k| matches!(news[k], Atom::Quasi(..))) {
            let (one, two) = places[(k - 1) * w.size()..(k + 1) * w.size()].split_at_mut(w.size());
            // Below the area nothing is known.
            area.each(&w, |i| if i >= first + row { one[i] &= two[i - row]; });
        }
        let free: Vec<&[u64]> = places.chunks(w.size()).collect();
        let none = w.board();
        let mut costs = std::mem::take(&mut self.costs);
        for c in &mut costs { c.clear(&w); }
        let mut boards = std::mem::take(&mut self.boards);
        for board in &mut boards { board.resize(board.len().max(w.size()), 0); }
        for &s in &wanted {
            let free = [Atom::Glue(s), Atom::Solid(s), Atom::Power(s, On::Still), Atom::Power(s, On::Pulse)]
                .map(|atom| news.iter().position(|&new| new == atom).map_or(&none[..], |i| free[i]));
            self.costs(state, s, &there[s], &area, &w, &mut boards, free, asked[s], deep[s], &mut costs[s]);
        }
        self.boards = boards;
        // Of a column the first piston pays for all.
        let mut riding: Vec<Vec<f64>> = vec![vec![]; around.kinds];
        for &(spot, needs, kind) in &options {
            if riding[kind].is_empty() {
                riding[kind] = if column.is_some() { vec![0.0; plan.spots[spot].covers.len()] } else { self.riding(spot, around, &around.needs[needs], weights, &loads) };
            }
        }
        let market = Market { around, wants: &wants, options: &options, riding: &riding, costs: &costs, loads: &loads, room, tries };
        let (best, filled) = self.cheapest(state, job, &atoms, &area, &w, &market);
        self.free = places;
        let looked = best.len();
        self.settled |= looked == 0 && filled;
        let (mut found, mut heavy): (Option<(f64, Weighed)>, bool) = (None, false);
        for (cost, o, at) in best {
            if !self.tables.has_zero && found.as_ref().is_some_and(|f| f.0 - before <= cost * state.order() as f64) {
                break; // it cannot get better
            }
            if let Some(next) = self.place(state, &atoms, job, options[o].0, at, &costs, &loads, &riding[options[o].2]) {
                let next = self.weigh(next);
                let energy = self.energy(&next.1);
                heavy |= energy > most;
                if energy <= most && found.as_ref().is_none_or(|f| energy < f.0) {
                    found = Some((energy, next));
                }
            }
        }
        self.costs = costs;
        self.settled |= heavy || looked == tries;
        if found.is_none() {
            self.misses[if heavy || looked == 0 && self.settled { Miss::Heavy } else if looked == 0 { Miss::Place } else { self.why } as usize] += 1;
        }
        found.map(|f| f.1)
    }

    /// The column of a piston, if another one of it is there.
    pub(super) fn column(&self, state: &State, job: Job) -> Option<usize> {
        state.pistons.iter().find(|p| (p.job.0, p.job.1) == (job.0, job.1)).map(|p| self.plan.world.pistons[p.spot].column)
    }

    /// The spots that a piston can have with what is known about the materials, with their numbers in the share. Pistons of one column have the
    /// same roles.
    pub(super) fn spots<'b>(&'b self, state: &'b State, job: Job, column: Option<usize>) -> impl Iterator<Item = (usize, usize)> + 'b {
        let plan = self.plan;
        let fits = move |s: usize| plan.suits(s, &state.ties.0) && state.symmetry.as_ref().is_none_or(|y| y.has(s)) && column.is_none_or(|c| plan.world.pistons[s].column == c);
        plan.groups[job.0].shares[job.1].spots.iter().copied().enumerate().filter(move |s| fits(s.1))
    }

    /// Puts a piston in this very place, with the cheapest glue and power around it.
    fn place(&mut self, state: &State, atoms: &[(Atom, At)], job: Job, spot: usize, at: At, costs: &[Costs], loads: &[usize], riding: &[f64]) -> Option<State> {
        let (plan, prices) = (self.plan, self.price.clone());
        let (want, victim) = (&plan.spots[spot], plan.world.pistons[spot].victim);
        let mut next = state.clone();
        let mut atoms = atoms.to_vec();
        atoms.push((Atom::Piston(spot), at));
        let places = |n: &Near| places(at, n);
        next.orbits += 1;
        next.pistons.push(Placed { job, orbit: next.orbits, spot, at, needs: Few::default(), source: usize::MAX, blocks: Few::default(), updater: None });
        for k in 0..want.plate {
            let place = (at.0, at.1 + want.contact + k);
            let there = next.sources.iter().position(|o| o.as_ref().is_some_and(|o| o.at == place));
            let i = if let Some(i) = there { i } else {
                let block = self.plate(&mut next, &mut atoms, victim, place)?;
                atoms.extend(Self::source_atoms(&block));
                Self::add(&mut next, block)
            };
            next.pistons.last_mut().unwrap().blocks.push(i);
        }
        // Glue around it: the cheapest sets first. With the block behind it that can be the redstone block that powers it, if any.
        let power = self.options(spot, at, costs, loads);
        let powered = state.sources.iter().flatten().any(|o| Self::source_atoms(o).any(|a| want.fed(at, a)));
        let spared = if powered { 0.0 } else { power.first().map_or(0.0, |o| o.0) };
        let mut covers: Vec<(f64, &Vec<Near>, Option<&Near>)> = vec![];
        for (set, ride) in want.covers.iter().zip(riding) {
            let least = |n: &Near, kind: usize| {
                let c = places(n).map(|p| costs[n.segment].at(kind, p)).min().unwrap();
                prices.extra(loads, n.segment, c)
            };
            let cost: f64 = set.iter().map(|n| least(n, if n.behind() { ANY } else { GLUE })).sum::<f64>() + ride;
            covers.push((cost * (1.0 + self.mixer.below(16) as f64 / 1024.0), set, None));
            if let Some(n) = set.iter().find(|n| want.both(n)) {
                let cost = cost - least(n, ANY) + least(n, BLOCK) - spared;
                covers.push((cost * (1.0 + self.mixer.below(16) as f64 / 1024.0), set, Some(n)));
            }
        }
        covers.retain(|c| c.0 < f64::INFINITY);
        covers.sort_by(|a, b| a.0.total_cmp(&b.0));
        let front = Near { segment: victim, side: false, dx: want.contact + want.plate };
        self.why = Miss::Glue;
        // Every set twice: it is different blocks if there is a choice.
        let there = atoms.len();
        let (mut next, mut touched) = covers.iter().flat_map(|one| [one; 2]).find_map(|&(_, set, both)| {
            let mut next = next.clone();
            atoms.truncate(there);
            let mut touched = vec![];
            let zero_pusher = !self.plan.world.pistons[spot].sticky && self.plan.world.pistons[spot].roles[0].shots.iter().any(|s| s.zero());
            for (i, n) in [&front].into_iter().chain(set).enumerate() {
                let (s, back) = (n.segment, (at.0, at.1 + n.dx));
                if i == 0 && zero_pusher && next.sources.iter().flatten().any(|o| o.early && o.segment == s && o.at == back) {
                    continue;
                }
                if i > 0 && n.behind() && !next.glue[s].contains(&back) {
                    let block = match self.block(&next, s, back) {
                        None if both == Some(n) => {
                            let block = self.source(&mut next, &mut atoms, Source { segment: s, kind: Kind::Redstone, at: back, through: None, relay: None, early: false })?;
                            atoms.extend(Self::source_atoms(&block));
                            touched.push(s);
                            Some(Self::add(&mut next, block))
                        }
                        there => there,
                    };
                    if let Some(block) = block {
                        next.pistons.last_mut().unwrap().blocks.push(block);
                        continue;
                    }
                }
                // Every block on the cheapest side that still has room.
                let mut sides: Vec<_> = places(n).map(|p| (costs[s].at(GLUE, p), self.mixer.below(16), p)).collect();
                sides.sort_unstable();
                let &(_, _, p) = sides.iter().find(|&&(c, _, p)| next.glue[s].contains(&p) || (c != FAR && self.put(&mut next, &atoms, s, p)))?;
                atoms.push((Atom::Glue(s), p));
                touched.push(s);
                next.pistons.last_mut().unwrap().needs.push((s, p));
            }
            // Power: from what is there, else from the cheapest new source.
            let have = next.sources.iter().position(|o| o.as_ref().is_some_and(|o| Self::source_atoms(o).any(|a| want.fed(at, a))));
            let source = if let Some(i) = have { i } else {
                self.why = Miss::Power;
                let source = power.iter().find_map(|o| self.source(&mut next, &mut atoms, o.2))?;
                touched.extend([source.segment, self.passer(&source)]);
                Self::add(&mut next, source)
            };
            next.pistons.last_mut().unwrap().source = source;
            Some((next, touched))
        })?;
        if next.pistons.iter().any(|p| p.updater.is_some()) && !self.updaters_ok(&next) {
            return None;
        }
        touched.sort_unstable();
        touched.dedup();
        self.mixer.shuffle(&mut touched);
        self.why = Miss::Join;
        self.join(state, &mut next, &touched)?;
        let mut touched: Vec<usize> = touched.iter().filter_map(|&s| next.segments(s).min()).collect();
        touched.sort_unstable();
        touched.dedup();
        for &s in &touched { self.prune(&mut next, s); }
        Some(next)
    }

    /// The segment of the glue that a source powers through, or else its own.
    pub(super) fn passer(&self, source: &Source) -> usize {
        source.relay.map_or(source.segment, |r| self.plan.world.relays[r].to)
    }

    /// The observers for this power of a piston in this place, on every side of the glue that they face.
    pub(super) fn facing(&self, at: At, feed: &Feed, relay: usize) -> Vec<Source> {
        let link = self.plan.world.relays[relay];
        places(at, &feed.near).flat_map(|glue| (0..6u8).map(move |d| {
            Source { segment: link.from, kind: Kind::Observer(d ^ 1), at: beyond((glue.0, glue.1 + link.ahead), d), through: Some(glue), relay: Some(relay), early: false }
        })).collect()
    }

    /// The source of segment s that is in this place, if any.
    pub(super) fn block(&self, state: &State, s: usize, at: At) -> Option<usize> {
        state.sources.iter().position(|o| o.as_ref().is_some_and(|o| (o.segment, o.at) == (s, at)))
    }

    /// New sources that would fire a piston in this place, the cheapest first.
    fn options(&mut self, spot: usize, at: At, costs: &[Costs], loads: &[usize]) -> Vec<(f64, usize, Source)> {
        let (plan, prices) = (self.plan, self.price.clone());
        let mut options: Vec<(f64, usize, Source)> = vec![];
        for f in plan.spots[spot].powers(self.rich) {
            let s = f.near.segment;
            let mut option = |c: u16, kind, at, through| if c != FAR {
                options.push((prices.extra(loads, s, c), self.mixer.below(1 << 20), Source { segment: s, kind, at, through, relay: None, early: f.on == On::Early }));
            };
            if let Some(r) = f.relay {
                options.extend(self.facing(at, f, r).into_iter().filter_map(|o| {
                    let (glue, block) = (costs[s].at(GLUE, o.through?), costs[o.segment].at(OBSERVER, o.at));
                    (glue != FAR && block != FAR).then(|| (prices.extra(loads, s, glue) + prices.extra(loads, o.segment, block), self.mixer.below(1 << 20), o))
                }));
                continue;
            }
            if f.glue {
                places(at, &f.near).for_each(|p| option(costs[s].at(PULSE, p), Kind::Observer(0), p, Some(p)));
                continue;
            }
            Self::feeding(at, f, plan.world.pistons[spot].face).for_each(|o| option(costs[s].at(f.kind(), o.at), o.kind, o.at, None));
        }
        options.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        options
    }

    pub(super) fn add(state: &mut State, source: Source) -> usize {
        let slot = state.sources.iter().position(Option::is_none).unwrap_or(state.sources.len());
        if slot == state.sources.len() {
            state.sources.push(None);
        }
        state.sources[slot] = Some(source);
        slot
    }

    /// A block for a piston to push where glue would stick to it: redstone, or glass where the power of that is in the way.
    pub(super) fn plate(&mut self, state: &mut State, atoms: &mut Vec<(Atom, At)>, segment: usize, at: At) -> Option<Source> {
        [Kind::Redstone, Kind::Glass].into_iter().find_map(|kind| self.source(state, atoms, Source { segment, kind, at, through: None, relay: None, early: false }))
    }

    /// Checks that a source may be where it is, among these atoms of the state; an observer also gets its glue and a place behind that.
    pub(super) fn source(&mut self, state: &mut State, atoms: &mut Vec<(Atom, At)>, mut source: Source) -> Option<Source> {
        let s = source.segment;
        let Some(glue) = source.through else {
            return Self::source_atoms(&source).all(|(a, at)| self.allowed(state, atoms, a, at)).then_some(source);
        };
        if source.relay.is_some() {
            // That glue stays, even if there is no room for the source then.
            self.glue(state, atoms, self.passer(&source), glue)?;
            return Self::source_atoms(&source).all(|(a, at)| self.allowed(state, atoms, a, at)).then_some(source);
        }
        let new = !state.glue[s].contains(&glue);
        let touched = if new { self.room(state, atoms, Atom::Glue(s), glue)? } else { vec![] };
        self.allowed(state, atoms, Atom::Power(s, On::Pulse), glue).then_some(())?;
        self.allowed(state, atoms, Atom::Quasi(s, On::Pulse), (glue.0.wrapping_sub(ROW), glue.1)).then_some(())?;
        let mut faces: Vec<u8> = (0..6).collect();
        self.mixer.shuffle(&mut faces);
        let face = faces.into_iter().find(|&d| {
            self.allowed(state, atoms, Atom::Solid(s), beyond(glue, d)) && self.allowed(state, atoms, Atom::Eye(s), beyond(beyond(glue, d), d))
        })?;
        (source.at, source.kind) = (beyond(glue, face), Kind::Observer(face ^ 1));
        if new {
            Self::paste(state, s, glue, &touched);
        }
        Some(source)
    }

    /// True if no block, piston, or updater occupies an updater's cell (at any tick) or its head (when it fires), and no moving glue drags it at a wrong tick.
    fn updaters_ok(&self, state: &State) -> bool {
        let world = &self.plan.world;
        let c = world.c;
        for (idx, p) in state.pistons.iter().enumerate() {
            let Some(u) = p.updater else { continue };
            let role = &world.pistons[p.spot].roles[0];
            let ul = lane(u.at.0);
            for t in 0..c {
                let ux = u.at.1 + role.track.made(t);
                let head = role.shots.iter().any(|s| (s.fire - t).rem_euclid(c) == 0).then(|| step(ul, ux, u.face));
                let goes = role.track.goes(t);
                let mut carried = !goes;
                for (s, at) in state.glue.every() {
                    let seg = &world.segments[s];
                    let gl = lane(at.0);
                    let gx = at.1 + seg.made(t);
                    if (gl, gx) == (ul, ux) || head == Some((gl, gx)) { return false; }
                    if seg.goes(t) {
                        let dl = (gl.0 - ul.0).abs() + (gl.1 - ul.1).abs();
                        if (dl == 1 && gx == ux) || (dl == 0 && (gx - ux).abs() == 1) {
                            if !goes { return false; }
                            carried = true;
                        }
                    }
                }
                for o in state.sources.iter().flatten() {
                    let seg = &world.segments[o.segment];
                    let ol = lane(o.at.0);
                    let ox = o.at.1 + seg.made(t);
                    if (ol, ox) == (ul, ux) || head == Some((ol, ox)) { return false; }
                    if seg.goes(t) && ol == ul && ox == ux - 1 {
                        if !goes { return false; }
                        carried = true;
                    }
                }
                for (j, q) in state.pistons.iter().enumerate() {
                    let qr = &world.pistons[q.spot].roles[0];
                    let ql = lane(q.at.0);
                    let qx = q.at.1 + qr.at(t);
                    if (ql, qx) == (ul, ux) || head == Some((ql, qx)) { return false; }
                    if let Some(qu) = q.updater.filter(|_| j != idx) {
                        let qul = lane(qu.at.0);
                        let qux = qu.at.1 + qr.track.made(t);
                        if (qul, qux) == (ul, ux) || head == Some((qul, qux)) { return false; }
                    }
                }
                if !carried { return false; }
            }
        }
        true
    }

    /// True if `q_idx` has a same-tick neighbor update at every 0-tick shot (from an adjacent moving block of another segment,
    /// another piston/head acting at that tick, or an existing updater/head acting at that tick).
    pub(super) fn zero_updated(layout: &super::Layout, q_idx: usize) -> bool {
        let world = &layout.world;
        let cast = layout.cast();
        let q = &world.pistons[q_idx];
        if q.leaves { return true; }
        let role = cast[q_idx];
        let (pl, px) = layout.pistons[q_idx];
        let c = world.c;
        let dist = |a: (i32, i32), ax: i32, b: (i32, i32), bx: i32| (a.0 - b.0).abs() + (a.1 - b.1).abs() + (ax - bx).abs();
        role.shots.iter().filter(|s| s.zero()).all(|shot| {
            let f = shot.fire.rem_euclid(c);
            let p_x = px + role.at(f);
            let by_cell = layout.cells.iter().any(|cell| {
                if cell.segment == q.victim { return false; }
                let seg = &world.segments[cell.segment];
                if !seg.goes(f) { return false; }
                let cx = cell.x + seg.made(f);
                dist(cell.lane, cx, pl, p_x) == 1
            });
            if by_cell { return true; }
            let by_piston = layout.pistons.iter().zip(&world.pistons).enumerate().any(|(j, (&(jl, jx), jp))| {
                if j == q_idx { return false; }
                let jr = cast[j];
                if !(jr.since(f) == 0 || jr.retracts(f)) { return false; }
                let j_x = jx + jr.at(f);
                dist(jl, j_x, pl, p_x) == 1 || dist(jl, j_x + jp.face, pl, p_x) == 1
            });
            if by_piston { return true; }
            layout.updaters.iter().any(|u| {
                let ur = u.role.as_ref().unwrap_or(cast[u.of]);
                if !(ur.since(f) == 0 || ur.retracts(f)) { return false; }
                let u_x = u.x + ur.track.made(f);
                let (hl, hx) = step(u.lane, u_x, u.face);
                dist(u.lane, u_x, pl, p_x) == 1 || dist(hl, hx, pl, p_x) == 1
            })
        })
    }

    /// True if every 0-tick piston in `layout` has a same-tick neighbor update.
    pub(super) fn all_zero_updated(layout: &super::Layout) -> bool {
        (0..layout.world.pistons.len()).all(|q| Self::zero_updated(layout, q))
    }

    /// Attaches minimal updaters (a single moving Terracotta/Glass/Glue block of another segment, or a sideways Updater piston)
    /// to any 0-tick piston in `layout` that lacks a same-tick neighbor update.
    /// Ranks single-block updaters by how many uncovered 0-tick pistons they cover simultaneously, then lowest segment load.
    pub(super) fn attach_updaters(layout: &mut super::Layout) {
        if Self::all_zero_updated(layout) { return; }
        let c = layout.world.c;
        let dist = |a: (i32, i32), ax: i32, b: (i32, i32), bx: i32| (a.0 - b.0).abs() + (a.1 - b.1).abs() + (ax - bx).abs();
        // Multi-piston greedy pass for single moving block updaters before falling back to sideways pistons.
        loop {
            let uncov: Vec<usize> = (0..layout.world.pistons.len()).filter(|&q| !Self::zero_updated(layout, q)).collect();
            if uncov.is_empty() { return; }
            let cast = layout.cast();
            let loads = layout.loads();
            let atoms = layout.atoms();
            let p_shots: Vec<(usize, (i32, i32), i32, Vec<i32>)> = uncov.iter().map(|&q| {
                let (pl, px) = layout.pistons[q];
                let r = cast[q];
                let shots: Vec<i32> = r.shots.iter().filter(|s| s.zero()).map(|s| s.fire.rem_euclid(c)).collect();
                (q, pl, px, shots)
            }).collect();
            let mut best_block: Option<((usize, std::cmp::Reverse<usize>), super::Cell)> = None;
            for (q_idx, pl, px, shots) in &p_shots {
                let victim = layout.world.pistons[*q_idx].victim;
                let Some(&f0) = shots.first() else { continue };
                let p_x_f0 = px + cast[*q_idx].at(f0);
                let mut segs: Vec<usize> = (0..layout.world.segments.len())
                    .filter(|&s| s != victim && shots.iter().all(|&f| layout.world.segments[s].goes(f)))
                    .collect();
                segs.sort_by_key(|&s| loads[s]);
                for s in segs {
                    let seg = &layout.world.segments[s];
                    let s_m0 = seg.made(f0);
                    for d in 0..6u8 {
                        let (bl, bx_f0) = step(*pl, p_x_f0, d);
                        let bx0 = bx_f0 - s_m0;
                        if !shots.iter().all(|&f| dist(bl, bx0 + seg.made(f), *pl, px + cast[*q_idx].at(f)) == 1) { continue; }
                        if layout.cells.iter().any(|c| (c.lane, c.x) == (bl, bx0)) { continue; }
                        // Count how many uncovered 0-tick pistons this single moving block covers simultaneously.
                        let covers = p_shots.iter().filter(|&&(oq, opl, opx, ref oshots)| {
                            layout.world.pistons[oq].victim != s
                                && oshots.iter().all(|&f| seg.goes(f) && dist(bl, bx0 + seg.made(f), opl, opx + cast[oq].at(f)) == 1)
                        }).count();
                        let score = (covers, std::cmp::Reverse(loads[s]));
                        if best_block.as_ref().is_some_and(|(bs, _)| score <= *bs) { continue; }
                        let has_behind = layout.cells.iter().any(|c| c.segment == s && (c.lane, c.x) == (bl, bx0 - 1));
                        let has_glue = layout.cells.iter().any(|c| c.segment == s && c.kind == Kind::Glue && dist(c.lane, c.x, bl, bx0) == 1);
                        let kinds: &[Kind] = match (has_behind, has_glue) {
                            (true, true) => &[Kind::Terracotta, Kind::Glass, Kind::Glue],
                            (true, false) => &[Kind::Terracotta, Kind::Glass],
                            (false, true) => &[Kind::Glass, Kind::Glue],
                            (false, false) => &[],
                        };
                        for &kind in kinds {
                            let new_atoms: &[Atom] = match kind {
                                Kind::Terracotta => &[Atom::Slick(s), Atom::Wire(s)],
                                Kind::Glass => &[Atom::Solid(s)],
                                Kind::Glue => &[Atom::Glue(s)],
                                _ => &[],
                            };
                            let ok_atoms = new_atoms.iter().all(|&na| atoms.iter().all(|&(a, al, ax)| {
                                let dl = (al.0 - bl.0).abs() + (al.1 - bl.1).abs();
                                dl > 1 || !layout.world.clashes(na, a, dl == 1, ax - bx0)
                            }));
                            if !ok_atoms { continue; }
                            let ok_up = layout.updaters.iter().all(|u| {
                                let ur = layout.updater_role(u);
                                (0..c).all(|t| {
                                    let ux = u.x + ur.track.made(t);
                                    let gx = bx0 + seg.made(t);
                                    let head = ur.shots.iter().any(|sh| (sh.fire - t).rem_euclid(c) == 0).then(|| step(u.lane, ux, u.face));
                                    if (bl, gx) == (u.lane, ux) || head == Some((bl, gx)) { return false; }
                                    if seg.goes(t) && !ur.track.goes(t) {
                                        let dl = (bl.0 - u.lane.0).abs() + (bl.1 - u.lane.1).abs();
                                        let pulls = match kind {
                                            Kind::Glue => (dl == 1 && gx == ux) || (dl == 0 && (gx - ux).abs() == 1),
                                            _ => dl == 0 && gx == ux - 1,
                                        };
                                        if pulls && (ur.loose(t) || (dl == 0 && gx == ux - 1)) { return false; }
                                    }
                                    true
                                })
                            });
                            if !ok_up { continue; }
                            best_block = Some((score, super::Cell { segment: s, kind, lane: bl, x: bx0 }));
                            break;
                        }
                    }
                }
            }
            if let Some((_, cell)) = best_block {
                layout.cells.push(cell);
                layout.carriers();
            } else {
                break;
            }
        }
        // Fallback: attach sideways Updater pistons for any remaining uncovered 0-tick pistons.
        for q_idx in 0..layout.world.pistons.len() {
            if Self::zero_updated(layout, q_idx) { continue; }
            let (pl, px) = layout.pistons[q_idx];
            let p_face = layout.world.pistons[q_idx].face;
            let role = layout.cast()[q_idx].clone();
            let shots: Vec<i32> = role.shots.iter().filter(|s| s.zero()).map(|s| s.fire.rem_euclid(c)).collect();
            let world = &layout.world;
            // Powered at tick t by any redstone block or observer in layout.
            let powered_at = |u_lane: (i32, i32), u_x: i32, u_face: u8, t: i32, require_leaves: bool| -> bool {
                let (hl, hx) = step(u_lane, u_x, u_face);
                layout.cells.iter().any(|cell| {
                    let seg = &world.segments[cell.segment];
                    if require_leaves && !seg.goes(t) { return false; }
                    let sx = cell.x + seg.made(t);
                    match cell.kind {
                        Kind::Redstone => {
                            if !seg.rests(t) { return false; }
                            let direct = dist(cell.lane, sx, u_lane, u_x) == 1 && (cell.lane, sx) != (hl, hx);
                            let quasi = dist(cell.lane, sx, (u_lane.0 + 1, u_lane.1), u_x) == 1;
                            direct || quasi
                        }
                        Kind::Observer(d) => {
                            if !seg.pulses_at(t, true) { return false; }
                            let (ol, ox) = step(cell.lane, sx, d);
                            let conducts = layout.cells.iter().any(|g| {
                                g.segment == cell.segment && (g.lane, g.x + seg.made(t)) == (ol, ox)
                                    && matches!(g.kind, Kind::Glue if world.slime[g.segment])
                            });
                            if conducts {
                                let direct = dist(ol, ox, u_lane, u_x) == 1 && (ol, ox) != (hl, hx);
                                let quasi = dist(ol, ox, (u_lane.0 + 1, u_lane.1), u_x) == 1;
                                direct || quasi
                            } else {
                                (ol, ox) == (u_lane, u_x) || (ol, ox) == ((u_lane.0 + 1, u_lane.1), u_x)
                            }
                        }
                        _ => false,
                    }
                })
            };
            let mut cands: Vec<((i32, i32), i32, u8)> = vec![];
            let p_x0 = px + role.x;
            for dy in -1i32..=1 {
                for dz in -1i32..=1 {
                    for dx in -1i32..=1 {
                        let md = dy.abs() + dz.abs() + dx.abs();
                        if md == 0 || md > 2 { continue; }
                        let ul = (pl.0 + dy, pl.1 + dz);
                        let ux0 = p_x0 + dx;
                        if (ul, ux0) == (pl, p_x0 + p_face) { continue; }
                        for u_face in 0..6u8 {
                            let (hl0, hx0) = step(ul, ux0, u_face);
                            let touches = md == 1 || dist(hl0, hx0, pl, p_x0) == 1;
                            if !touches || (hl0, hx0) == (pl, p_x0) { continue; }
                            if shots.iter().all(|&f| powered_at(ul, ux0 + role.track.made(f), u_face, f, true)) {
                                cands.push((ul, ux0, u_face));
                            }
                        }
                    }
                }
            }
            cands.sort_by_key(|&(ul, ux0, _)| dist(ul, ux0, pl, p_x0));
            let check = |lay: &super::Layout, ul: (i32, i32), ux0: i32, u_face: u8| -> Option<Vec<i32>> {
                let w = &lay.world;
                let mut missing = vec![];
                for t in 0..c {
                    let ux = ux0 + role.track.made(t);
                    let fires = shots.contains(&t);
                    let head = fires.then(|| step(ul, ux, u_face));
                    let goes = role.track.goes(t);
                    let loose = role.loose(t);
                    // Must not get spurious power when resting and not moving.
                    if loose && !fires && !goes && powered_at(ul, ux, u_face, t, false) {
                        return None;
                    }
                    let mut carried = !goes;
                    for cell in &lay.cells {
                        let seg = &w.segments[cell.segment];
                        let gx = cell.x + seg.made(t);
                        if (cell.lane, gx) == (ul, ux) || head == Some((cell.lane, gx)) { return None; }
                        if seg.goes(t) {
                            let step_x = seg.step(t);
                            if (cell.lane, gx + step_x) == (ul, ux) && !goes { return None; }
                            let dl = (cell.lane.0 - ul.0).abs() + (cell.lane.1 - ul.1).abs();
                            let pulls_it = match cell.kind {
                                Kind::Glue => (dl == 1 && gx == ux) || (dl == 0 && (gx - ux).abs() == 1),
                                _ => dl == 0 && gx == ux - 1,
                            };
                            if pulls_it {
                                if goes { carried = true; }
                                else if fires && !(dl == 0 && gx == ux - 1) { /* extended/0-tick skips side glue */ }
                                else if loose || (dl == 0 && gx == ux - 1) { return None; }
                            }
                        }
                    }
                    for (&(ql, qx), qp) in lay.pistons.iter().zip(&w.pistons) {
                        let qr = &qp.roles[0];
                        let q_x = qx + qr.at(t);
                        if (ql, q_x) == (ul, ux) || head == Some((ql, q_x)) { return None; }
                        if qr.since(t) <= 2 && ((ql, q_x + qp.face) == (ul, ux) || head == Some((ql, q_x + qp.face))) { return None; }
                    }
                    for ou in &lay.updaters {
                        let our = lay.updater_role(ou);
                        let oux = ou.x + our.track.made(t);
                        if (ou.lane, oux) == (ul, ux) || head == Some((ou.lane, oux)) { return None; }
                        if our.since(t) <= 2 {
                            let ohead = step(ou.lane, oux, ou.face);
                            if ohead == (ul, ux) || head == Some(ohead) { return None; }
                        }
                    }
                    if !carried { missing.push(t); }
                }
                Some(missing)
            };
            // First try 0 extra glue.
            let mut placed = false;
            for &(ul, ux0, u_face) in &cands {
                if check(layout, ul, ux0, u_face).is_some_and(|m| m.is_empty()) {
                    layout.updaters.push(super::Updater { of: q_idx, face: u_face, sticky: false, lane: ul, x: ux0, role: None });
                    placed = true;
                    break;
                }
            }
            if placed { continue; }
            // Otherwise try adding 1 or 2 glue blocks adjacent to existing glue of segments moving at missing ticks.
            'add_glue: for &(ul, ux0, u_face) in &cands {
                let Some(mut missing) = check(layout, ul, ux0, u_face) else { continue };
                let mut cand = layout.clone();
                for _ in 0..2 {
                    if missing.is_empty() { break; }
                    let mut segs: Vec<(usize, usize)> = (0..cand.world.segments.len())
                        .map(|s| (missing.iter().filter(|&&t| cand.world.segments[s].goes(t)).count(), s))
                        .filter(|&(cnt, _)| cnt > 0)
                        .collect();
                    segs.sort_by_key(|&(cnt, _)| std::cmp::Reverse(cnt));
                    let mut improved = false;
                    'pick_seg: for (_, s) in segs {
                        let Some(&t0) = missing.iter().find(|&&t| cand.world.segments[s].goes(t)) else { continue };
                        let seg = &cand.world.segments[s];
                        let u_x0 = ux0 + role.track.made(t0);
                        let s_m0 = seg.made(t0);
                        for d in 0..6u8 {
                            let (gl, gx) = step(ul, u_x0, d);
                            let gx0 = gx - s_m0;
                            let connects = cand.cells.iter().any(|c| c.segment == s && c.kind == Kind::Glue && dist(c.lane, c.x, gl, gx0) == 1);
                            if !connects { continue; }
                            if cand.cells.iter().any(|c| (c.lane, c.x) == (gl, gx0)) { continue; }
                            let ok_atoms = cand.atoms().into_iter().all(|(a, al, ax)| {
                                let dl = (al.0 - gl.0).abs() + (al.1 - gl.1).abs();
                                dl > 1 || !cand.world.clashes(Atom::Glue(s), a, dl == 1, ax - gx0)
                            });
                            if !ok_atoms { continue; }
                            let mut next_cand = cand.clone();
                            next_cand.cells.push(super::Cell { segment: s, kind: Kind::Glue, lane: gl, x: gx0 });
                            if let Some(next_missing) = check(&next_cand, ul, ux0, u_face) {
                                if next_missing.len() < missing.len() {
                                    cand = next_cand;
                                    missing = next_missing;
                                    improved = true;
                                    break 'pick_seg;
                                }
                            }
                        }
                    }
                    if !improved { break; }
                }
                if missing.is_empty() {
                    cand.updaters.push(super::Updater { of: q_idx, face: u_face, sticky: false, lane: ul, x: ux0, role: None });
                    cand.carriers();
                    *layout = cand;
                    break 'add_glue;
                }
            }
        }
    }
}
