//! Rings: words and arrows for the fastest cycles, c = 3 (m + 1), worked out with slots and not searched for.
//!
//! A cycle of m + 1 slots of 3 gt. Every segment rests in one of them, and every piston fires in one of them (a pulse of no ticks) and is carried in all
//! others: no time is left over. So what matters is only which slot each segment rests in. Four facts follow, all of them tested below:
//!
//! 1. **Floor.** Of n segments r rest in slot t. All n m pistons but the n - r that fire then have to be carried by the n - r that move:
//!    (n (m - 1) + r) / (n - r) each. `floor` says so for every slot. The words of FM-987 made longer (4 in 15, two segments rest in the last slot) have a
//!    floor of 7 there, whatever is built with them. With one resting segment in every slot it is m, the least there is.
//! 2. **Neighbours.** Where X rests one slot after V, X can push V in any slot, and V can pull X in any: X and V hand the piston over to each other when they
//!    rest, and nobody carries it twice. But such a pair alone is a ramp: 1, 3, 5, 7 pistons for m = 4.
//! 3. **Ring.** With m + 1 segments that each rest one slot after the one before, the ramps of both neighbours add up to exactly m pistons in every slot, however
//!    the moves are shared out between pushes and pulls. Every segment only touches two others. (A graph in which all touch all has the
//!    same words and as few riders, but pays for it with glue: `c4_3in12_pl19`.)
//! 4. **Rungs.** A piston with a pulse of no ticks needs an update when its power has gone. If X pushes V and V pulls X in the same slot, both pistons are carried
//!    at the same ticks, so they stay side by side for ever and update each other, and one redstone block on V can power both. All pistons
//!    are in such pairs only if m is even and the pushes are the 2nd, 4th, .. move of V after its rest.
//!
//! What it costs: from the block of V that a rung pushes to the block of X that it pulls it is a step back along x. Once around the ring that is 2 m + 1
//! blocks (`climb`), which the glue of the segments has to make good. That, and not the riders, decides the push limit.
use super::bits::Bits;
use super::physics::{Track, MOVE};
use super::timing::{Timing, Without};
use std::collections::{BTreeMap, BTreeSet};

/// A piston that `source` brings and that moves `victim` in one slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stroke {
    pub victim: usize,
    pub source: usize,
    pub pull: bool,
    pub slot: usize,
}

/// Segments that rest one slot after each other, all the way around, `laps` times.
#[derive(Clone, Debug)]
pub struct Ring {
    pub moves: usize,
    pub laps: usize,
    /// Which moves of a segment are pushes, by the one that rests after it: 1 is the first one after its own rest. The one before it pulls the others.
    pub pushes: BTreeSet<usize>,
}

impl Ring {
    /// The one with as many rungs as there can be.
    pub fn new(moves: usize, laps: usize) -> Result<Self, String> {
        Self::with(moves, laps, (1..=moves).filter(|k| k % 2 == 0).collect())
    }

    pub fn with(moves: usize, laps: usize, pushes: BTreeSet<usize>) -> Result<Self, String> {
        if moves < 2 || laps == 0 {
            return Err("a ring takes 2 moves or more, and one lap or more".into());
        }
        if pushes.iter().any(|k| !(1..=moves).contains(k)) {
            return Err(format!("a segment has the moves 1 to {moves}"));
        }
        Ok(Ring { moves, laps, pushes })
    }

    pub fn slots(&self) -> usize {
        self.moves + 1
    }
    pub fn count(&self) -> usize {
        self.slots() * self.laps
    }
    /// The slot in which each segment rests.
    pub fn rests(&self) -> Vec<usize> {
        (0..self.count()).map(|s| s % self.slots()).collect()
    }

    pub fn strokes(&self) -> Vec<Stroke> {
        let n = self.count();
        (0..n).flat_map(|victim| (1..=self.moves).map(move |k| {
            let pull = !self.pushes.contains(&k);
            Stroke { victim, source: (victim + if pull { n - 1 } else { 1 }) % n, pull, slot: (victim + k) % self.slots() }
        })).collect()
    }

    /// Pairs of a push and a pull that stay side by side: see the fourth fact above.
    pub fn rungs(&self) -> Vec<(Stroke, Stroke)> {
        let all = self.strokes();
        all.iter().filter(|p| !p.pull).filter_map(|p| {
            all.iter().find(|q| q.pull && q.slot == p.slot && (q.victim, q.source) == (p.source, p.victim)).map(|q| (*p, *q))
        }).collect()
    }

    /// Pistons that need something else to update them.
    pub fn alone(&self) -> usize {
        self.strokes().len() - 2 * self.rungs().len()
    }

    /// So many blocks further along x the segments have to reach, all together, to close the ring with rungs.
    pub fn climb(&self) -> i32 {
        let (rests, slots) = (self.rests(), self.slots());
        (0..self.count()).map(|v| {
            let x = (v + 1) % self.count();
            -behind(slots, rests[v], rests[x], (rests[v] + 2) % slots)
        }).sum()
    }

    /// The push limit if nothing is in the way of anything: the pistons, and per rung a block of glue on both of its segments and a redstone block, all of it in one
    /// upright row between two segments, and then the glue that closes the ring. A row goes one block down, so that takes `climb` blocks in all. It
    /// is no promise, as five rows around one place do not find room at once; nor is it a proof that less is impossible, as a redstone block may
    /// power two rungs. None if not all pistons are in rungs.
    pub fn tight(&self) -> Option<usize> {
        let rungs = self.moves / 2;
        (self.alone() == 0).then(|| self.moves + 3 * rungs + (self.climb() as usize).div_ceil(self.count()))
    }

    /// What `graph-construct build --timing` reads. `pinned`: every arrow makes exactly the moves that it has here, or else any so many.
    pub fn timing(&self, pinned: bool) -> Timing {
        let slots = self.slots();
        let c = MOVE * slots as i32;
        let words = self.rests().into_iter().map(|rest| Track::new(c, (0..slots).filter(|&t| t != rest).map(|t| t * MOVE as usize).collect())).collect();
        let mut pins: BTreeMap<_, Bits> = BTreeMap::new();
        for s in self.strokes() {
            pins.entry((s.victim, s.source, s.pull)).or_default().add(s.slot * MOVE as usize);
        }
        let arrows = pins.iter().map(|(&arrow, ticks)| (arrow, Some(ticks.count()))).collect();
        Timing { c, words, dots: vec![], arrows, pins: if pinned { pins } else { BTreeMap::new() }, extra: BTreeMap::new(), without: Without::default() }
    }

    /// Its graph as text, for `graph` and `evolve`. These choose words of their own.
    pub fn graph(&self) -> String {
        let name = |s: usize| if s < 26 { char::from(b'A' + s as u8).to_string() } else { format!("S{s}") };
        let arrows = self.timing(false).arrows;
        arrows.iter().map(|(&(victim, source, pull), moves)| {
            format!("{}{}{} {}", name(source), if pull { '<' } else { '>' }, name(victim), moves.unwrap_or(0))
        }).collect::<Vec<_>>().join(", ")
    }
}

/// How often something that rests in this slot of every cycle has moved before slot t.
fn made(slots: usize, rest: usize, t: usize) -> i32 {
    (0..t).filter(|k| k % slots != rest).count() as i32
}

/// A rung in some slot: how much further along x than the block of V that it pushes is the block of X that it pulls, both at tick 0.
fn behind(slots: usize, v: usize, x: usize, slot: usize) -> i32 {
    // It fires right behind the one, and the other one is beside it from the slot after that on.
    let piston = made(slots, v, slot) - 1;
    piston - made(slots, x, slot + 1)
}

/// The fewest pistons that the heaviest of the segments that move carries, per slot, when they rest in these. None: all rest then, and nobody carries the
/// pistons, which have no time to wait. It takes one piston for every move: one that fires twice or shoves is not in this.
pub fn floor(moves: usize, rests: &[usize]) -> Vec<Option<usize>> {
    let n = rests.len();
    (0..=moves).map(|t| {
        let rest = rests.iter().filter(|&&r| r == t).count();
        (rest < n).then(|| (n * (moves - 1) + rest).div_ceil(n - rest))
    }).collect()
}

/// How many pistons every segment carries in every slot. A victim carries a piston while it touches that, and its source in the slots that are left. None if a
/// source cannot, as it changes its distance to the piston when it rests: then others would have to help.
pub fn riders(slots: usize, rests: &[usize], strokes: &[Stroke]) -> Option<Vec<Vec<usize>>> {
    let mut out = vec![vec![0; slots]; rests.len()];
    // The slots from a up to the one before b.
    let from = |a: usize, b: usize| (0..(b + slots - a % slots) % slots).map(|k| (a + k) % slots).collect::<Bits>();
    for s in strokes {
        let (v, x, fire) = (rests[s.victim], rests[s.source], s.slot);
        if v == fire {
            return None;
        }
        // A block that is pushed touches the piston from its rest until that fires, one that is pulled after that until it rests.
        let touched = if s.pull { from(fire + 1, v) } else { from(v + 1, fire) };
        let left = Bits::all(slots).minus(&Bits::one(fire)).minus(&touched);
        let ways = if x == fire { vec![from(fire + 1, fire)] } else {
            let (after, before) = (from(fire + 1, x), from(x + 1, fire));
            vec![after.clone(), before.clone(), after.or(&before)]
        };
        let carried = ways.into_iter().filter(|way| left.within(way)).min_by_key(Bits::count)?;
        touched.iter().for_each(|t| out[s.victim][t] += 1);
        carried.iter().for_each(|t| out[s.source][t] += 1);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::construct::layout::Layout;

    /// All ways to share out the moves of a segment.
    fn all(moves: usize, laps: usize) -> impl Iterator<Item = Ring> {
        (0..1 << moves).map(move |set: usize| Ring::with(moves, laps, (1..=moves).filter(|k| set >> (k - 1) & 1 == 1).collect()).unwrap())
    }

    #[test]
    fn a_ring_carries_the_same_in_every_slot() {
        for ring in (2..7).flat_map(|moves| (1..3).flat_map(move |laps| all(moves, laps))) {
            let riders = riders(ring.slots(), &ring.rests(), &ring.strokes()).expect("neighbours can carry all pistons");
            for (list, rest) in riders.iter().zip(ring.rests()) {
                assert!(list.iter().enumerate().all(|(t, &n)| n == if t == rest { 0 } else { ring.moves }), "{ring:?}: {list:?}");
            }
            assert!(floor(ring.moves, &ring.rests()).iter().all(|&n| n == Some(ring.moves)));
        }
    }

    #[test]
    fn a_pair_alone_is_a_ramp() {
        let to = |victim, source, pull| move |slot| Stroke { victim, source, pull, slot };
        let strokes: Vec<Stroke> = (0..4).map(to(1, 0, false)).chain((1..5).map(to(0, 1, true))).collect();
        assert_eq!(riders(5, &[0, 4], &strokes).unwrap(), [[0, 1, 3, 5, 7], [7, 5, 3, 1, 0]]);
    }

    #[test]
    fn the_words_say_how_heavy_it_gets() {
        // 4 in 15 with the words of FM-987, with four different rests, and a ring.
        assert_eq!(floor(4, &[4, 4, 3, 0]), [5, 3, 3, 5, 7].map(Some));
        assert_eq!(floor(4, &[0, 1, 2, 3]), [5, 5, 5, 5, 3].map(Some));
        assert_eq!(floor(4, &[0, 1, 2, 3, 4]), [Some(4); 5]);
        assert_eq!(floor(4, &[2, 2]), [Some(3), Some(3), None, Some(3), Some(3)]);
    }

    #[test]
    fn only_every_second_push_makes_rungs_of_all() {
        for moves in 2..7 {
            let best: Vec<Ring> = all(moves, 1).filter(|ring| ring.alone() == 0).collect();
            assert_eq!(best.len(), usize::from(moves % 2 == 0));
            assert!(best.iter().all(|ring| ring.pushes == Ring::new(moves, 1).unwrap().pushes));
        }
    }

    #[test]
    fn the_climb_is_the_same_for_every_rung() {
        for moves in 2..7 {
            let ring = Ring::new(moves, 1).unwrap();
            assert_eq!(ring.climb(), 2 * moves as i32 + 1);
            let (slots, rests) = (ring.slots(), ring.rests());
            for v in 0..ring.count() {
                let x = (v + 1) % ring.count();
                let steps: BTreeSet<i32> = (0..slots).filter(|&t| t != rests[v] && t != rests[x]).map(|t| behind(slots, rests[v], rests[x], t)).collect();
                assert_eq!(steps.len(), 1, "a row of rungs has to be straight: {steps:?}");
            }
        }
    }

    #[test]
    fn how_light_it_could_get() {
        assert_eq!([2, 4, 6].map(|moves| Ring::new(moves, 1).unwrap().tight()), [Some(7), Some(12), Some(17)]);
        assert_eq!(Ring::new(3, 1).unwrap().tight(), None);
    }

    #[test]
    fn a_timing_is_read_as_it_was_written() {
        for ring in [Ring::new(4, 1).unwrap(), Ring::new(2, 2).unwrap(), Ring::with(3, 1, [2].into()).unwrap()] {
            for pinned in [false, true] {
                let timing = ring.timing(pinned);
                assert_eq!(timing.pins.is_empty(), !pinned);
                assert!(Timing::read(&timing.write()).unwrap() == timing);
            }
        }
        // Moves that the victim does not make, and more than the arrow has.
        let text = Ring::new(2, 1).unwrap().timing(false).write();
        assert!(Timing::read(&format!("{text}pin 0 push 1 0\n")).is_err());
        assert!(Timing::read(&format!("{text}pin 0 push 1 3 6\n")).is_err());
        assert!(Timing::read(&format!("{text}pin 0 push 1 6\n")).is_ok());
    }

    /// The rungs of FM-987, as they are in `search/suite/fm987_4in15_4in15_pl16.layout`: for each one block of glue on both segments and a redstone block on V,
    /// above its glue. Asks the tables of `physics` only, not the engine.
    #[test]
    fn the_tables_accept_a_row_of_rungs() {
        for moves in [2, 4, 6] {
            let ring = Ring::new(moves, 1).unwrap();
            let (slots, rests, timing) = (ring.slots(), ring.rests(), ring.timing(false));
            // It is only a part of a machine: that segments miss moves and blocks is no surprise. All else is wrong.
            let wrong = |text: &str| -> Vec<String> {
                Layout::read(text).unwrap().problems().into_iter().filter(|p| !p.contains(" is hit ") && !p.ends_with(" pieces")).collect()
            };
            for v in 0..ring.count() {
                let x = (v + 1) % ring.count();
                let mut text: String = timing.write().lines().filter(|l| l.starts_with("word")).map(|l| format!("{l} slime\n")).collect();
                let rows: Vec<usize> = ring.rungs().iter().filter(|r| r.0.victim == v).map(|r| r.0.slot).collect();
                assert_eq!(rows.len(), moves / 2);
                for (z, &slot) in rows.iter().enumerate() {
                    let ticks = (0..slots).filter(|&t| t != slot).map(|t| (3 * t).to_string()).collect::<Vec<_>>().join(",");
                    // At tick 0, with the block of V at 0. Until it fires a piston makes all moves.
                    let push = made(slots, rests[v], slot) - 1 - slot as i32;
                    text += &format!("cell {v} Glue 1 {z} 0\ncell {v} Redstone 2 {z} 0\ncell {x} Glue 0 {z} {}\n", behind(slots, rests[v], rests[x], slot));
                    text += &format!("piston {v} 0 1 {} 1 {z} {push}\nrole {}:-1 0 {ticks} - -\n", 2 * z, 3 * slot);
                    text += &format!("piston {x} 1 -1 {} 0 {z} {}\nrole {}:-1 0 {ticks} - -\n", 2 * z + 1, push + 1, 3 * slot);
                }
                assert!(wrong(&text).is_empty(), "{moves} moves, segment {v}: {:?}\n{text}", wrong(&text));
                // Every block of it is needed, and in its place.
                let blocks: Vec<&str> = text.lines().filter(|l| l.starts_with("cell")).collect();
                for block in blocks {
                    let (rest, x) = block.rsplit_once(' ').unwrap();
                    let moved = format!("{rest} {}", x.parse::<i32>().unwrap() + 1);
                    assert!(!wrong(&text.replacen(&format!("{block}\n"), "", 1)).is_empty(), "without {block}");
                    assert!(!wrong(&text.replacen(block, &moved, 1)).is_empty(), "with {moved}");
                }
            }
        }
    }
}
