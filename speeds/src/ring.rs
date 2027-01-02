//! Rings of segments in which each moves the next one a few gt later, and the builder of `tools` on one thread.
use slimestone_tools::construct::build::{build_in, crew::{Crew, Line}};
use slimestone_tools::construct::{layout::Layout, plan::Plan, timing::Timing};
use std::future::Future;
use std::task::{Context, Poll, Waker};

/// A crew of one builder has nobody to talk to: one thread per build.
struct Alone;
impl Line for Alone {
    fn tell(&self, _: usize, _: &[u8]) {}
    fn hear(&self, _: usize) -> Option<Vec<u8>> {
        None
    }
}

pub fn random(seed: &mut u64) -> usize {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 8) as usize
}

/// The delays of a trigger that goes `moves` times round a ring and takes `t` gt for that, so that each segment moves `moves` times per
/// cycle: as few segments as possible (`extra` more if that did not do). The delays in order, `moves` times the number of segments.
pub fn delays(t: i32, moves: usize, extra: usize, seed: &mut u64) -> Option<Vec<i32>> {
    if moves >= 2 && t % moves as i32 != 0 && random(seed) % 5 != 0 {
        return laps(t, moves as i32, extra, seed);
    }
    let segments = (t as usize).div_ceil(6 * moves).max(2) + extra;
    let n = segments * moves;
    let mut all = vec![];
    for sixes in 0..=n {
        for fours in 0..=n - sixes {
            if 6 * sixes + 4 * fours + 3 * (n - sixes - fours) == t as usize {
                all.push((sixes, fours, n - sixes - fours));
            }
        }
    }
    if all.is_empty() {
        return None;
    }
    let (sixes, fours, threes) = all[random(seed) % all.len()];
    let mut out = [vec![6; sixes], vec![4; fours], vec![3; threes]].concat();
    for i in (1..out.len()).rev() {
        out.swap(i, random(seed) % (i + 1));
    }
    Some(out)
}

/// Rounds of the ring that are alike but for one segment, as the planner takes long ones only then: that one has two kinds of delay
/// over the rounds, the others the same delay in every round, mostly 3 or 6.
fn laps(t: i32, rounds: i32, extra: usize, seed: &mut u64) -> Option<Vec<i32>> {
    for _ in 0..200 {
        // The delays of the odd segment: one kind, but another one in some of the rounds.
        let (one, other) = [(3, 4), (3, 4), (4, 3), (6, 3), (3, 6)][random(seed) % 5];
        let mut odd = vec![one; rounds as usize];
        for _ in 0..1 + random(seed) % (rounds as usize / 2) {
            odd[random(seed) % rounds as usize] = other;
        }
        let rest = t - odd.iter().sum::<i32>();
        if rest < 3 * rounds || rest % rounds != 0 {
            continue;
        }
        let half = (rest / rounds) as usize;
        let (least, most) = (half.div_ceil(6), half / 3);
        if least > most {
            continue;
        }
        // Few segments first, more of them after failures.
        let others = (least + random(seed) % (2 + extra * 2)).min(most);
        let mut all = vec![];
        for sixes in 0..=others {
            let fours_and_threes = others - sixes;
            let Some(fours) = half.checked_sub(6 * sixes + 3 * fours_and_threes) else { continue };
            if fours <= fours_and_threes {
                all.push((sixes, fours, fours_and_threes - fours));
            }
        }
        // Those with few fours, most of the time.
        all.sort_by_key(|x| x.1);
        if all.is_empty() {
            continue;
        }
        let (sixes, fours, threes) = all[(random(seed) % all.len()).min(random(seed) % all.len())];
        let mut lap: Vec<i32> = [vec![6; sixes], vec![4; fours], vec![3; threes]].concat();
        for i in (1..lap.len()).rev() {
            lap.swap(i, random(seed) % (i + 1));
        }
        let at = random(seed) % (lap.len() + 1);
        let mut out = vec![];
        for d in odd {
            out.extend_from_slice(&lap[..at]);
            out.push(d);
            out.extend_from_slice(&lap[at..]);
        }
        return Some(out);
    }
    None
}

/// The timing of such a ring: after each delay the next segment moves the one that follows it (a delay of 6: pulls it).
pub fn timing(delays: &[i32], moves: usize) -> String {
    let (c, n) = (delays.iter().sum::<i32>() as usize, delays.len() / moves);
    let (mut words, mut at) = (vec![vec![b'0'; c]; n], 0);
    let mut arrows = std::collections::BTreeMap::new();
    for (i, d) in delays.iter().enumerate() {
        words[i % n][at] = b'1';
        at += *d as usize;
        *arrows.entry(((i + 1) % n, *d == 6, i % n)).or_insert(0) += 1;
    }
    let mut out: String = words.into_iter().map(|w| format!("word {}\n", String::from_utf8(w).unwrap())).collect();
    for ((victim, pull, source), count) in arrows {
        out += &format!("arrow {victim} {} {source} {count}\n", if pull { "pull" } else { "push" });
    }
    out
}

pub fn plan(ring: &[i32], moves: usize) -> Option<Plan> {
    Timing::read(&timing(ring, moves)).and_then(|x| Plan::new(&x)).ok()
}

/// One build on this thread, with about so many steps.
pub fn build(plan: &Plan, steps: usize, seed: u64, known: Option<&Layout>) -> Option<Layout> {
    let line = Alone;
    let crew = Crew { line: &line, me: 0, count: 1 };
    let mut work = std::pin::pin!(build_in(&crew, plan, steps.max(1), seed, known, &|_, _| ()));
    match work.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(built) => built,
        Poll::Pending => None,
    }
}
