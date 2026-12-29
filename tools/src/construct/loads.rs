//! How many blocks every stroke moves, and how many pistons every segment carries at every tick: the one place that knows how they count.
use super::layout::{Lane, Layout};
use std::collections::{BTreeMap, BTreeSet};

/// The pistons of a flyer, one column after the other.
pub struct Riders {
    segments: usize,
    c: usize,
    /// Numbers per set of ticks.
    words: usize,
    /// Per segment and tick: the most pistons of the columns so far.
    most: Vec<u16>,
    /// Of this column, per role, segment and number: the ticks at which the segment carries a piston that has this role.
    roles: Vec<u64>,
    /// The same per piston, whatever its role is. Empty if that says nothing new.
    pistons: Vec<u64>,
    /// The segments that carry something of this column: few, however many there are. All else in the two lists is 0.
    touched: Vec<usize>,
    /// So many more pistons it will have: they count as if every segment that carries one of it carries them too.
    missing: usize,
}

impl Riders {
    pub fn new(segments: usize, c: usize) -> Self {
        Riders { segments, c, words: c.div_ceil(64), most: vec![0; segments * c], roles: vec![], pistons: vec![], touched: vec![], missing: 0 }
    }

    /// Begins a column.
    pub fn column(&mut self, roles: usize, pistons: usize, missing: usize) {
        self.missing = missing;
        let alone = pistons == 1 && roles <= 1 + missing;
        for (list, count) in [(&mut self.roles, roles), (&mut self.pistons, if alone { 0 } else { pistons })] {
            list.resize(count * self.segments * self.words, 0);
        }
    }

    /// A segment carries this piston of the column at these ticks, when it has this role. `word`: which 64 ticks.
    #[inline(always)]
    pub fn add(&mut self, piston: usize, role: usize, segment: usize, word: usize, ticks: u64) {
        if ticks == 0 {
            return;
        }
        if !self.touched.contains(&segment) {
            self.touched.push(segment);
        }
        self.roles[(role * self.segments + segment) * self.words + word] |= ticks;
        if !self.pistons.is_empty() {
            self.pistons[(piston * self.segments + segment) * self.words + word] |= ticks;
        }
    }

    /// Ends the column. Every role of it is taken once, so a segment carries at most as many of its pistons as it carries roles, and as it touches
    /// pistons.
    pub fn done(&mut self) {
        let size = self.segments * self.words;
        for (s, word) in self.touched.iter().flat_map(|&s| (0..self.words).map(move |word| (s, word))) {
            let (k, place) = (s * self.words + word, s * self.c + 64 * word);
            for &ticks in self.roles[k..].iter().step_by(size) {
                each(ticks, |t| self.most[place + t] += 1);
            }
            if self.pistons.is_empty() {
                continue;
            }
            let of = |list: &[u64], t: usize| list[k..].iter().step_by(size).filter(|ticks| *ticks >> t & 1 == 1).count();
            let any = self.roles[k..].iter().step_by(size).fold(0, |any, ticks| any | ticks);
            let all = self.pistons[k..].iter().step_by(size).fold(any, |all, ticks| all & ticks);
            let some = if self.roles.len() > self.pistons.len() + self.missing * size { any } else { any & !all };
            each(some, |t| self.most[place + t] -= of(&self.roles, t).saturating_sub(of(&self.pistons, t) + self.missing) as u16);
        }
        for s in self.touched.drain(..) {
            for list in [&mut self.roles, &mut self.pistons] {
                list.chunks_exact_mut(size).for_each(|part| part[s * self.words..(s + 1) * self.words].fill(0));
            }
        }
    }

    /// Per segment and tick: the most pistons that it carries then.
    pub fn most(self) -> Vec<u16> {
        self.most
    }
}

/// Does this for every bit of a number.
#[inline(always)]
pub fn each(mut bits: u64, mut what: impl FnMut(usize)) {
    while bits != 0 {
        what(bits.trailing_zeros() as usize);
        bits &= bits - 1;
    }
}

/// Per segment: the most blocks of a stroke that moves it, told from the graph alone.
pub(super) fn strokes(layout: &Layout) -> Vec<usize> {
    let (world, n, c) = (&layout.world, layout.world.segments.len(), layout.world.c as usize);
    let mut own = vec![0; n];
    layout.cells.iter().for_each(|cell| own[cell.segment] += 1);
    let updaters: Vec<_> = layout.updaters.iter().map(|u| layout.taken(u)).collect();
    let mut most = vec![0; n];
    for t in 0..c {
        let here = |shot: i32| shot.rem_euclid(c as i32) == t as i32;
        let pushes = |segment: usize| world.pistons.iter().any(|q| !q.sticky && q.victim == segment && q.roles.iter().flat_map(|r| &r.shots).any(|s| here(s.fire)));
        let pulls = |segment: usize| world.pistons.iter().any(|q| q.sticky && q.victim == segment && q.roles.iter().flat_map(|r| &r.shots).any(|s| here(s.back())));
        // A stroke of s takes all of these segments: what is taken along takes along its own.
        let whole = |s: usize| closure(&[s], |a| world.together.iter().filter(move |j| (j.of, j.tick, j.blocks) == (a, t, None)).map(|j| j.with));
        // A stroke starts at what a piston pushes or pulls now. One that another takes whole is none; of two that take each other, the first.
        let moved: Vec<usize> = (0..n).filter(|&s| pushes(s) || pulls(s)).collect();
        let strokes: Vec<BTreeSet<usize>> = moved.iter().filter_map(|&s| {
            let mine = whole(s);
            let inside = moved.iter().any(|&o| o != s && { let theirs = whole(o); theirs.contains(&s) && (!mine.contains(&o) || o < s) });
            (!inside).then_some(mine)
        }).collect();
        if strokes.is_empty() {
            continue;
        }
        let first: Vec<bool> = strokes.iter().map(|g| g.iter().any(|&s| pushes(s))).collect();
        let of = |segments: &BTreeSet<usize>| -> Vec<usize> { (0..strokes.len()).filter(|&k| !strokes[k].is_disjoint(segments)).collect() };
        // The strokes that take what these segments push along: those of all that take them.
        let reach = |segments: &[usize]| of(&closure(segments, |a| world.together.iter().filter(move |j| (j.with, j.tick) == (a, t)).map(|j| j.of)));
        let mut load: Vec<usize> = strokes.iter().map(|g| g.iter().map(|&s| own[s]).sum()).collect();
        // What several strokes can take: per block the strokes.
        let mut open: Vec<Vec<usize>> = vec![];
        let give = |mut can: Vec<usize>, load: &mut Vec<usize>, open: &mut Vec<Vec<usize>>| {
            if can.iter().any(|&k| first[k]) {
                can.retain(|&k| first[k]);
            }
            match can[..] {
                [] => {}
                [only] => load[only] += 1,
                _ => open.push(can),
            }
        };
        // Blocks that are no glue, and that a stroke takes because they are in its way or stuck to it.
        let mut loose = BTreeMap::<usize, usize>::new();
        for j in world.together.iter().filter(|j| j.tick == t) {
            if let Some(blocks) = j.blocks {
                let most = loose.entry(j.with).or_default();
                *most = (*most).max(blocks);
            }
        }
        for (&s, &blocks) in &loose {
            let can = reach(&[s]);
            if can.is_empty() {
                continue;
            }
            // Its own stroke, if it has one, counted all of it already.
            for k in of(&BTreeSet::from([s])) {
                load[k] = load[k].saturating_sub(blocks);
            }
            (0..blocks).for_each(|_| give(can.clone(), &mut load, &mut open));
        }
        // Pistons: one block each, however many arrows it has.
        let mut carried = BTreeMap::<(Lane, i32), BTreeSet<usize>>::new();
        for (q, &at) in world.pistons.iter().zip(&layout.pistons) {
            for r in q.roles.iter().filter(|r| r.track.goes(t as i32)) {
                carried.entry(at).or_default().extend(r.carry[t].iter());
            }
        }
        for by in carried.into_values().chain(updaters.iter().map(|by| by[t].iter().collect())) {
            // Stuck to a segment that a stroke takes, it goes there; else a loose one pushes it, and it goes where that goes.
            let mut can = of(&by);
            if can.is_empty() {
                can = reach(&by.into_iter().collect::<Vec<_>>());
            }
            give(can, &mut load, &mut open);
        }
        let mut limit = load.iter().copied().max().unwrap_or(0);
        let shared = loop {
            let (mut now, mut on) = (load.clone(), vec![vec![]; strokes.len()]);
            if (0..open.len()).all(|block| place(block, &open, &mut now, &mut on, limit, &mut vec![false; strokes.len()])) {
                break now;
            }
            limit += 1;
        };
        for (g, blocks) in strokes.iter().zip(shared) {
            g.iter().for_each(|&s| most[s] = most[s].max(blocks));
        }
    }
    // What no stroke reaches moves at least itself.
    most.iter().zip(&own).map(|(&m, &own)| if m > 0 { m } else { own }).collect()
}

/// These, and all that are found from them.
fn closure<I: Iterator<Item = usize>>(from: &[usize], next: impl Fn(usize) -> I) -> BTreeSet<usize> {
    let mut out: BTreeSet<usize> = from.iter().copied().collect();
    let mut front = from.to_vec();
    while let Some(a) = front.pop() {
        front.extend(next(a).filter(|&b| out.insert(b)));
    }
    out
}

/// Puts a block on one of the strokes that can take it, none above `limit`: makes room by moving blocks that are placed (augmenting paths).
fn place(block: usize, open: &[Vec<usize>], load: &mut [usize], on: &mut [Vec<usize>], limit: usize, seen: &mut [bool]) -> bool {
    for &stroke in &open[block] {
        if std::mem::replace(&mut seen[stroke], true) {
            continue;
        }
        if load[stroke] < limit {
            load[stroke] += 1;
            on[stroke].push(block);
            return true;
        }
        for k in 0..on[stroke].len() {
            if place(on[stroke][k], open, load, on, limit, seen) {
                on[stroke][k] = block;
                return true;
            }
        }
    }
    false
}
