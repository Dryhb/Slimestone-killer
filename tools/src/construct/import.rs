//! Reads the layout and the timing of a real flyer by running it in the engine.
//!
//! It turns the flyer to +x, waits until it repeats itself with period c, and then watches it for a few periods. Everything moves along +x only, so
//! the blocks of a lane keep their order: what repeats as a whole, repeats for every single block. So every piston does the same in every period,
//! and has one role with all its shots. No pistons take turns, and nothing goes along by chance.
use super::bits::Bits;
use super::layout::{step, Cell, Kind, Lane, Layout, Updater};
use super::physics::{Joint, Piston, Role, Shot, Track, World, OUT};
use jsim::{fate, Block, Fate, Going, Machine, Pos, Sim, EAST, STEP, WEST};
use std::collections::{BTreeMap, BTreeSet};

/// Ticks a flyer gets to show that it repeats itself.
const LONG: i32 = 6000;
/// Where `fate` gives up: it looks for a period once, after so many ticks, and it has to be at most this long.
const SETTLED: i32 = 3000;
const PERIOD: i32 = 600;
/// Periods to watch.
const PERIODS: usize = 3;

/// A cell of the engine, from the lowest corner.
type Shape = (Pos, Block, Option<Going>);

struct Seen {
    block: Block,
    lane: Lane,
    /// x at the start of every tick, whether it starts a move then, and the direction (+1, -1, or 0).
    x: Vec<i32>,
    moved: Vec<bool>,
    step: Vec<i8>,
    /// Which piston moved it then.
    by: Vec<usize>,
    /// Whether it (a piston) fires or retracts then.
    fired: Vec<bool>,
    back: Vec<bool>,
    /// How far it was moved in that tick before it fired or retracted (a piston that is brought and told in one tick).
    early: Vec<[i32; 2]>,
}

/// What was watched: the layout, the machine turned to +x, and after how many ticks of it tick 0 of the layout is.
pub struct Watched {
    pub layout: Layout,
    pub machine: Machine,
    pub start: usize,
}

/// What fate compares: all blocks and scheduled ticks, from the lowest corner, which is given too.
fn look(sim: &mut Sim) -> (Pos, (Vec<Shape>, Vec<(Pos, i32)>)) {
    let (mut cells, ticks) = (sim.cells(), sim.ticks());
    let low = [0, 1, 2].map(|a| cells.iter().map(|c| c.at[a]).min().unwrap_or(0));
    let from = |p: Pos| [p[0] - low[0], p[1] - low[1], p[2] - low[2]];
    cells.sort_unstable();
    (low, (cells.iter().map(|c| (from(c.at), c.block, c.moving)).collect(), ticks.into_iter().map(|t| (from(t.0), t.1)).collect()))
}

/// The period of a flyer that only settles down after a while: `fate` gives up if the first state that comes again does not stay.
fn late(sim: &mut Sim, machine: &Machine, limit: usize) -> Option<(i32, Pos)> {
    sim.start(machine, limit).ok()?;
    for _ in 0..SETTLED {
        sim.tick().ok()?;
    }
    let (mut at, first) = look(sim);
    for p in 1..=PERIOD {
        sim.tick().ok()?;
        let (now, state) = look(sim);
        if state != first {
            continue;
        }
        let by = [0, 1, 2].map(|a| now[a] - at[a]);
        for _ in 0..3 {
            for _ in 0..p {
                sim.tick().ok()?;
            }
            let (next, again) = look(sim);
            if again != first || [0, 1, 2].map(|a| next[a] - at[a] - by[a]) != by {
                return None;
            }
            at = [0, 1, 2].map(|a| at[a] + by[a]);
        }
        return Some((p, by));
    }
    None
}

/// The period and the steps of a flyer, and from which tick on it repeats. An error says what else it does.
fn flight(sim: &mut Sim, machine: &Machine, limit: usize) -> Result<(i32, Pos, i32), String> {
    match fate(sim, machine, limit, LONG, 3) {
        Fate::Flies { period, by, from } => Ok((period, by, from)),
        Fate::Loops { .. } => Err("it does not fly, it loops".into()),
        Fate::Stops { at } => Err(format!("it stops at tick {at}")),
        Fate::Unclear => match late(sim, machine, limit) {
            Some((period, by)) if by != [0; 3] => Ok((period, by, SETTLED)),
            Some(_) => Err("it does not fly, it loops".into()),
            None => Err("it does not repeat itself (or leaves something behind)".into()),
        },
        Fate::Gone(stop) => Err(stop.to_string()),
    }
}

/// The same machine flying to +x. Only turns about the vertical, as up and down differ. The update order does not turn with it, so it is run again,
/// and tried in a mirror if it does not fly as before.
fn turned(sim: &mut Sim, machine: &Machine, limit: usize) -> Result<(Machine, i32, i32, i32), String> {
    let (period, by, _) = flight(sim, machine, limit)?;
    let turn: fn(Pos) -> Pos = match by {
        [0, y, 0] => return Err(format!("it flies {}", if y > 0 { "up" } else { "down" })),
        [x, 0, 0] if x > 0 => |p| p,
        [_, 0, 0] => |[x, y, z]| [-x, y, -z],
        [0, 0, z] if z > 0 => |[x, y, z]| [z, y, -x],
        [0, 0, _] => |[x, y, z]| [-z, y, x],
        _ => return Err(format!("it flies diagonally, by {by:?}")),
    };
    let steps = by.iter().map(|a| a.abs()).sum::<i32>();
    let mirrors: [fn(Pos) -> Pos; 2] = [|p| p, |[x, y, z]| [x, y, -z]];
    let mut why = String::new();
    for mirror in mirrors {
        let to = |p| mirror(turn(p));
        let way = |d: u8| (0..6).find(|&e| STEP[e as usize] == to(STEP[d as usize])).expect("a direction");
        let out = machine.mapped(to, way);
        match flight(sim, &out, limit) {
            Ok((c, by, from)) if by == [steps, 0, 0] && c == period => return Ok((out, c, steps, from)),
            Ok((c, by, _)) => why = format!("turned to +x it flies differently: by {by:?} in {c} gt, not {steps} in {period}"),
            Err(e) => why = format!("turned to +x: {e}"),
        }
    }
    Err(why)
}

/// What is at a place, if it is a block to follow: a moving block is what it carries, and heads are left out.
fn blocks_at(sim: &mut Sim) -> Vec<(Pos, Block)> {
    sim.cells().into_iter().filter_map(|c| {
        let block = c.moving.map_or(c.block, |g| g.block);
        (!matches!(block, Block::Head { .. })).then_some((c.at, block))
    }).collect()
}

/// The block without what changes while it flies.
fn still(block: Block) -> Block {
    match block {
        Block::Observer { looks, .. } => Block::Observer { looks, powered: false },
        Block::Piston { sticky, face, .. } => Block::Piston { sticky, face, extended: false },
        // For Core_tnt's 5-bit type blocks, ignore powered/lit/open/connection bits that toggle in flight.
        Block::Other(code) => match code & 31 {
            8 | 9 | 13 | 19 => Block::Other(code & 31),
            _ => block,
        },
        other => other,
    }
}

/// Follows every block, heads left out, for `ticks` ticks after `warm` ticks.
fn watch(sim: &mut Sim, machine: &Machine, limit: usize, warm: usize, ticks: usize) -> Result<Vec<Seen>, String> {
    let engine = |e: jsim::Stop| e.to_string();
    sim.start(machine, limit).map_err(engine)?;
    for _ in 0..warm {
        sim.tick().map_err(engine)?;
    }
    let (mut seen, mut at) = (Vec::new(), BTreeMap::<Pos, usize>::new());
    for (p, block) in blocks_at(sim) {
        at.insert(p, seen.len());
        seen.push(Seen { block: still(block), lane: (p[1], p[2]), x: vec![p[0]], moved: vec![], step: vec![], by: vec![], fired: vec![], back: vec![], early: vec![] });
    }
    for _ in 0..ticks {
        sim.tick().map_err(engine)?;
        let n = seen.len();
        let (mut by, mut step_now, mut fired, mut back) = (vec![usize::MAX; n], vec![0i8; n], vec![false; n], vec![false; n]);
        let strokes = sim.strokes();
        let mut early = vec![[0; 2]; n];
        for stroke in strokes {
            let piston = *at.get(&stroke.piston).ok_or("lost a piston")?;
            if stroke.extends { fired[piston] = true } else { back[piston] = true }
            early[piston][usize::from(!stroke.extends)] = i32::from(step_now[piston]);
            let dir = if stroke.extends { stroke.face } else { stroke.face ^ 1 };
            let d = STEP[dir as usize];
            if !stroke.blocks.is_empty() && (d[1] != 0 || d[2] != 0) {
                return Err(format!("a piston that faces sideways moves blocks at {:?} x {}", seen[piston].lane, seen[piston].x[0]));
            }
            let dx = d[0] as i8;
            let mut moves = vec![];
            for p in stroke.blocks {
                let id = at.remove(&p).ok_or("lost a block")?;
                if by[id] != usize::MAX {
                    return Err("a block moves twice in one tick".into());
                }
                by[id] = piston;
                step_now[id] = dx;
                moves.push(([p[0] + d[0], p[1] + d[1], p[2] + d[2]], id));
            }
            // At once: a later stroke of this tick may be of a piston that this one brought.
            for (to, id) in moves {
                if at.insert(to, id).is_some() {
                    return Err("a block moves into another one".into());
                }
            }
        }
        let now = blocks_at(sim);
        if now.len() != at.len() || now.iter().any(|&(p, b)| at.get(&p).is_none_or(|&id| seen[id].block != still(b))) {
            return Err("the strokes do not explain where the blocks went".into());
        }
        for (p, &id) in &at {
            let s = &mut seen[id];
            s.x.push(p[0]);
            s.moved.push(by[id] != usize::MAX);
            s.step.push(step_now[id]);
            s.by.push(by[id]);
            s.fired.push(fired[id]);
            s.back.push(back[id]);
            s.early.push(early[id]);
        }
    }
    Ok(seen)
}

/// Is it a piston that does something?
fn is_piston(s: &Seen) -> bool {
    matches!(s.block, Block::Piston { .. }) && s.fired.contains(&true)
}
fn glue(s: &Seen) -> bool {
    matches!(s.block, Block::Slime | Block::Honey)
}

/// Which block is where at the start.
type Places = BTreeMap<(Lane, i32), usize>;

/// Segments: glue of one kind that touches and always moves together. Returns how each moves, whether it is slime, and per block its segment.
fn segments(seen: &[Seen], place: &Places, c: usize) -> (Vec<Track>, Vec<bool>, Vec<usize>) {
    let mut segment = vec![usize::MAX; seen.len()];
    let (mut segments, mut slime) = (vec![], vec![]);
    for i in 0..seen.len() {
        if !glue(&seen[i]) || segment[i] != usize::MAX {
            continue;
        }
        segment[i] = segments.len();
        let mut front = vec![i];
        while let Some(j) = front.pop() {
            for d in 0..6 {
                if let Some(&k) = place.get(&step(seen[j].lane, seen[j].x[0], d)) {
                    if segment[k] == usize::MAX && seen[k].block == seen[i].block && seen[k].step == seen[i].step {
                        segment[k] = segments.len();
                        front.push(k);
                    }
                }
            }
        }
        let moves: Bits = (0..c).filter(|&t| seen[i].moved[t]).collect();
        let back: Bits = (0..c).filter(|&t| seen[i].step[t] < 0).collect();
        segments.push(Track::with_back(c as i32, moves, back));
        slime.push(seen[i].block == Block::Slime);
    }
    (segments, slime, segment)
}

/// The number in `DIRECTIONS` of a direction of the engine (down, up, north, south, west, east).
fn direction(d: u8) -> u8 {
    [3, 2, 5, 4, 1, 0][d as usize]
}

/// All blocks but pistons. Those that are not glue get their segment here (lone blocks pushed without glue get their own segment).
fn blocks(seen: &[Seen], place: &Places, segment: &mut [usize], segments: &mut Vec<Track>, slime: &mut Vec<bool>, c: usize) -> Result<Vec<Cell>, String> {
    let mut cells = vec![];
    for (i, s) in seen.iter().enumerate() {
        let kind = match s.block {
            Block::Slime | Block::Honey => Kind::Glue,
            Block::Redstone => Kind::Redstone,
            // The engine says where it looks, the output is on the other side.
            Block::Observer { looks, .. } => Kind::Observer(direction(looks) ^ 1),
            Block::Sandstone => Kind::Stone,
            Block::Other(code) if code & 31 == 8 => Kind::NoteBlock,
            Block::Other(code) if code & 31 == 9 => Kind::Lamp,
            Block::Other(code) if code & 31 == 13 => Kind::Trapdoor,
            Block::Glass => Kind::Glass,
            Block::Terracotta(_) => Kind::Terracotta,
            Block::Piston { sticky, face, .. } if !s.fired.contains(&true) => Kind::Idle(direction(face), sticky),
            Block::Piston { .. } => continue,
            other => return Err(format!("it has {}", name(other))),
        };
        cells.push((i, kind));
    }
    // Another block goes along with glue that touches it, or with any block behind it.
    let mut left: Vec<(usize, Kind)> = cells.iter().copied().filter(|c| c.1 != Kind::Glue).collect();
    while !left.is_empty() {
        let before = left.len();
        left.retain(|&(i, kind)| {
            let s = &seen[i];
            let with = |d: u8| place.get(&step(s.lane, s.x[0], d)).copied().filter(|&j| segment[j] != usize::MAX && seen[j].step == s.step);
            // An observer between two such goes with the one that it watches: nothing of another segment may be there.
            let eye = match kind { Kind::Observer(out) => with(out ^ 1).filter(|&j| glue(&seen[j])), _ => None };
            let holds = eye.or_else(|| (0..6).filter(|_| kind != Kind::Terracotta).filter_map(with).find(|&j| glue(&seen[j]))).or_else(|| with(1));
            !holds.is_some_and(|j| { segment[i] = segment[j]; true })
        });
        if left.len() == before {
            // Remaining blocks move without touching any glue segment: group adjacent ones with identical step traces into their own segment.
            let remaining: BTreeSet<usize> = left.iter().map(|&(i, _)| i).collect();
            for &(i, _) in &left {
                if segment[i] != usize::MAX { continue; }
                let moves: Bits = (0..c).filter(|&t| seen[i].moved[t]).collect();
                let back: Bits = (0..c).filter(|&t| seen[i].step[t] < 0).collect();
                let id = segments.len();
                segments.push(Track::with_back(c as i32, moves, back));
                slime.push(false);
                segment[i] = id;
                let mut front = vec![i];
                while let Some(j) = front.pop() {
                    for d in 0..6 {
                        if let Some(&k) = place.get(&step(seen[j].lane, seen[j].x[0], d)) {
                            if segment[k] == usize::MAX && remaining.contains(&k) && seen[k].step == seen[i].step {
                                segment[k] = id;
                                front.push(k);
                            }
                        }
                    }
                }
            }
            break;
        }
    }
    Ok(cells.into_iter().map(|(i, kind)| Cell { segment: segment[i], kind, lane: seen[i].lane, x: seen[i].x[0] }).collect())
}

fn name(block: Block) -> String {
    match block {
        Block::Other(code) => match code & 31 {
            8 => "a note block".into(),
            9 => "a redstone lamp".into(),
            13 => "a trapdoor".into(),
            15 => "sand".into(),
            16 => "an anvil".into(),
            17 => "a slab".into(),
            18 => "a fence gate".into(),
            19 => "a cobblestone wall".into(),
            20 => "a rail".into(),
            21 => "a powered rail".into(),
            22 => "an activator rail".into(),
            23 => "a detector rail".into(),
            24 => "tnt".into(),
            25 => "obsidian".into(),
            26 => "a coral fan".into(),
            27 => "leaves".into(),
            _ => format!("an unknown block (state {code})"),
        },
        other => format!("{other:?}"),
    }
}

/// What a piston does in a period: one arrow normally, or two if a sticky piston both pushes (one way) and pulls (the other).
fn piston_arrows(s: &Seen, seen: &[Seen], segment: &mut [usize], segments: &mut Vec<Track>, slime: &mut Vec<bool>, c: usize) -> Result<Vec<Piston>, String> {
    let Block::Piston { sticky, face, .. } = s.block else { unreachable!("only for pistons") };
    let (face, at) = (if face == EAST { 1 } else { -1 }, format!("at {:?} x {}", s.lane, s.x[0]));
    // Where it is when it fires (0) or retracts (1).
    let now = |t: usize, which: usize| s.x[t] + s.early[t][which];
    let find_hit = |t: usize, from: i32, ahead: i32| {
        seen.iter().position(|b| b.lane == s.lane && b.x[t] == from + ahead && b.moved[t] && std::ptr::eq(&seen[b.by[t]], s))
    };
    let ensure_seg = |hit: usize, segment: &mut [usize], segments: &mut Vec<Track>, slime: &mut Vec<bool>| {
        if segment[hit] == usize::MAX {
            let moves: Bits = (0..c).filter(|&t| seen[hit].moved[t]).collect();
            let back: Bits = (0..c).filter(|&t| seen[hit].step[t] < 0).collect();
            let id = segments.len();
            segments.push(Track::with_back(c as i32, moves, back));
            slime.push(false);
            segment[hit] = id;
        }
        segment[hit]
    };
    let (mut push_shots, mut pull_shots) = (vec![], vec![]);
    let (mut push_victim, mut pull_victim) = (None, None);
    for fire in (0..c).filter(|&t| s.fired[t]) {
        let back = (fire..fire + c).find(|&t| s.back[t]).ok_or_else(|| format!("a piston stays out {at}"))?;
        let shot = Shot { fire: fire as i32, hold: (back - fire) as i32 - OUT };
        let pushed = find_hit(fire, now(fire, 0), face);
        let pulled = sticky.then(|| find_hit(back, now(back, 1), 2 * face)).flatten();
        if pushed.is_none() && pulled.is_none() {
            return Err(format!("a piston fires at nothing {at}"));
        }
        if let Some(hit) = pushed {
            let of = ensure_seg(hit, segment, segments, slime);
            let contact = now(fire, 0) + face - (seen[hit].x[fire] - seen[hit].x[0]);
            debug_assert_eq!(seen[hit].x[fire] - seen[hit].x[0], segments[of].made(fire as i32));
            if push_victim.replace((of, contact)).is_some_and(|v| v != (of, contact)) {
                return Err(format!("a piston has several victims {at}"));
            }
            push_shots.push(shot);
        }
        if let Some(hit) = pulled {
            let of = ensure_seg(hit, segment, segments, slime);
            let contact = now(back, 1) + 2 * face - (seen[hit].x[back] - seen[hit].x[0]);
            debug_assert_eq!(seen[hit].x[back] - seen[hit].x[0], segments[of].made(back as i32));
            if pull_victim.replace((of, contact)).is_some_and(|v| v != (of, contact)) {
                return Err(format!("a piston has several victims {at}"));
            }
            pull_shots.push(shot);
        }
    }
    let track = Track::with_back(c as i32, (0..c).filter(|&t| s.moved[t]).collect(), (0..c).filter(|&t| s.step[t] < 0).collect());
    let mut out = vec![];
    if let Some((victim, _)) = push_victim {
        let role = Role { track: track.clone(), shots: push_shots, x: 0, carry: vec![], wait: Bits::default(), shoves: Bits::default() };
        out.push(Piston { sticky: false, leaves: sticky && pull_victim.is_none(), face, victim, column: 0, roles: vec![role] });
    }
    if let Some((victim, _)) = pull_victim {
        let role = Role { track, shots: pull_shots, x: 0, carry: vec![], wait: Bits::default(), shoves: Bits::default() };
        out.push(Piston { sticky: true, leaves: false, face, victim, column: 0, roles: vec![role] });
    }
    Ok(out)
}

/// Where pistons take blocks of other segments along with their victims. `victims`: per block that is a piston.
fn joints(seen: &[Seen], segment: &[usize], victims: &BTreeMap<usize, usize>, c: usize) -> Vec<Joint> {
    // Per tick, piston and segment: how many blocks went, and whether there was glue among them. Then all of the segment went.
    let mut strokes: BTreeMap<(usize, usize, usize), (usize, bool)> = BTreeMap::new();
    for (i, s) in seen.iter().enumerate().filter(|(_, s)| !is_piston(s)) {
        for t in (0..c).filter(|&t| s.moved[t]) {
            let (blocks, all) = strokes.entry((t, s.by[t], segment[i])).or_default();
            *blocks += 1;
            *all |= glue(s);
        }
    }
    let mut together: Vec<Joint> = vec![];
    for ((tick, piston, with), (blocks, all)) in strokes {
        let (of, blocks) = (victims[&piston], (!all).then_some(blocks));
        if of != with {
            match together.iter_mut().find(|j| (j.of, j.with, j.tick) == (of, with, tick)) {
                Some(j) => j.blocks = j.blocks.zip(blocks).map(|(a, b)| a.max(b)),
                None => together.push(Joint { of, with, tick, blocks }),
            }
        }
    }
    together
}

/// The layout of a flyer in the engine, with what is needed to check it. An error says why the constructor cannot describe it.
pub fn watched(machine: &Machine, limit: usize) -> Result<Watched, String> {
    let sim = &mut Sim::new();
    let (machine, period, steps, from) = turned(sim, machine, limit)?;
    let (c, start) = (period as usize, (from + period) as usize);
    let seen = watch(sim, &machine, limit, start, PERIODS * c)?;
    // All of it has to repeat, or it was not in its steady state.
    let repeats = |s: &Seen| (c..PERIODS * c).all(|t| (s.moved[t], s.fired[t], s.back[t]) == (s.moved[t - c], s.fired[t - c], s.back[t - c]));
    if !seen.iter().all(repeats) || seen.iter().any(|s| s.x[c] - s.x[0] != steps) {
        return Err("it does not repeat itself block by block".into());
    }
    let place: Places = seen.iter().enumerate().map(|(i, s)| ((s.lane, s.x[0]), i)).collect();
    let (mut segments, mut slime, mut segment) = segments(&seen, &place, c);
    let cells = blocks(&seen, &place, &mut segment, &mut segments, &mut slime, c)?;
    // The number of every piston, by its block.
    let (mut pistons, mut places, mut victims, mut numbers) = (vec![], vec![], BTreeMap::new(), Vec::<(usize, usize)>::new());
    // Those that move nothing are no arrows: each of them updates another one.
    let moves: BTreeSet<usize> = seen.iter().flat_map(|s| s.by.iter().copied()).collect();
    for (i, s) in seen.iter().enumerate().filter(|(i, s)| is_piston(s) && moves.contains(i)) {
        if !matches!(s.block, Block::Piston { face: EAST | WEST, .. }) {
            return Err(format!("a piston that faces sideways moves blocks at {:?} x {}", s.lane, s.x[0]));
        }
        let arrows = piston_arrows(s, &seen, &mut segment, &mut segments, &mut slime, c)?;
        victims.insert(i, arrows[0].victim);
        numbers.push((i, pistons.len()));
        for piston in arrows {
            pistons.push(piston);
            places.push((s.lane, s.x[0]));
        }
    }
    let updaters = seen.iter().enumerate().filter(|(i, s)| is_piston(s) && !moves.contains(i)).map(|(_, s)| {
        let Block::Piston { sticky, face, .. } = s.block else { unreachable!("only for pistons") };
        let same = |&&(i, _): &&(usize, usize)| { let o = &seen[i]; (&o.moved, &o.fired, &o.back) == (&s.moved, &s.fired, &s.back) };
        let far = |i: usize| (seen[i].lane.0 - s.lane.0).abs() + (seen[i].lane.1 - s.lane.1).abs() + (seen[i].x[0] - s.x[0]).abs();
        let matched = numbers.iter().filter(same).min_by_key(|(i, _)| far(*i)).map(|&(_, q)| q);
        let (of, role) = if let Some(q) = matched {
            (q, None)
        } else {
            let at = format!("at {:?} x {}", s.lane, s.x[0]);
            let mut shots = vec![];
            for fire in (0..c).filter(|&t| s.fired[t]) {
                let back = (fire..fire + c).find(|&t| s.back[t]).ok_or_else(|| format!("a piston stays out {at}"))?;
                shots.push(Shot { fire: fire as i32, hold: (back - fire) as i32 - OUT });
            }
            let track = Track::with_back(c as i32, (0..c).filter(|&t| s.moved[t]).collect(), (0..c).filter(|&t| s.step[t] < 0).collect());
            let nearest = numbers.iter().min_by_key(|(i, _)| far(*i)).map(|&(_, q)| q).unwrap_or(0);
            (nearest, Some(Role { track, shots, x: 0, carry: vec![], wait: Bits::default(), shoves: Bits::default() }))
        };
        Ok(Updater { of, face: direction(face), sticky, lane: s.lane, x: s.x[0], role })
    }).collect::<Result<Vec<_>, String>>()?;
    if segments.iter().map(|s| s.made(period)).collect::<BTreeSet<_>>() != BTreeSet::from([steps]) {
        return Err("a segment falls behind".into());
    }
    let together = joints(&seen, &segment, &victims, c);
    let mut layout = Layout { world: World { slime, pistons, together, ..World::new(period, segments) }, cells, pistons: places, updaters, counted: None };
    layout.relays();
    layout.settle();
    layout.shoves();
    Ok(Watched { layout, machine, start })
}

/// The layout of a flyer in the engine. An error says why the constructor cannot describe it.
pub fn layout(machine: &Machine, limit: usize) -> Result<Layout, String> {
    watched(machine, limit).map(|w| w.layout)
}
