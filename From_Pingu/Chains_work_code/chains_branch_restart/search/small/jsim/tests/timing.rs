//! The times that the rules of the builder (tools/src/construct/physics.rs) rest on, measured in the engine. A move that starts in tick t (all strokes are in
//! the block event phase) is at tick 0 here.
use jsim::{Block::{self, *}, *};

const fn sticky(face: u8) -> Block { Piston { sticky: true, face, extended: false } }
const fn pusher(face: u8) -> Block { Piston { sticky: false, face, extended: false } }
const fn eye(looks: u8) -> Block { Observer { looks, powered: false } }

/// Runs these blocks; `acts`: (before which tick, where, what). Returns the strokes: (tick, piston, extends, blocks moved).
fn run(blocks: &[(Pos, Block)], acts: &[(i32, Pos, Option<Block>)], ticks: i32) -> Vec<(i32, Pos, bool, usize)> {
    let (mut sim, mut out) = (Sim::new(), vec![]);
    sim.place(blocks.iter().map(|b| (b.0, b.1.code())), 12).unwrap();
    for t in 0..ticks {
        for &(_, p, b) in acts.iter().filter(|a| a.0 == t) { sim.set(p, b).unwrap(); }
        sim.tick().unwrap();
        out.extend(sim.strokes().into_iter().map(|s| (t, s.piston, s.extends, s.blocks.len())));
    }
    out
}
/// When this piston goes out and in.
fn of(list: &[(i32, Pos, bool, usize)], p: Pos) -> Vec<(i32, bool, usize)> {
    list.iter().filter(|s| s.1 == p).map(|s| (s.0, s.2, s.3)).collect()
}

/// A pusher at x = 0 that is powered from behind before tick 0 and pushes what is at x = 1.
const FIRST: [(Pos, Block); 1] = [([0, 0, 0], pusher(EAST))];
const GO: (i32, Pos, Option<Block>) = (0, [-1, 0, 0], Some(Redstone));

#[test]
fn a_redstone_block_that_lands_fires_a_piston_three_ticks_after_it_started() {
    let p = [2, 0, 1];
    let got = run(&[&FIRST[..], &[([1, 0, 0], Redstone), (p, pusher(SOUTH))]].concat(), &[GO], 12);
    assert_eq!(of(&got, p), [(3, true, 0)]);
}

#[test]
fn a_piston_retracts_in_the_tick_in_which_its_redstone_leaves() {
    let p = [1, 0, 1];
    let got = run(&[&FIRST[..], &[([1, 0, 0], Redstone), (p, Piston { sticky: false, face: SOUTH, extended: true }), ([1, 0, 2], Head { sticky: false, face: SOUTH })]].concat(), &[GO], 12);
    assert_eq!(of(&got, p), [(0, false, 0)]);
}

#[test]
fn an_observer_fires_four_ticks_after_it_started_for_two_ticks() {
    let p = [2, -1, 0];
    let got = run(&[&FIRST[..], &[([1, 0, 0], eye(UP)), (p, pusher(SOUTH))]].concat(), &[GO], 14);
    assert_eq!(of(&got, p), [(4, true, 0), (6, false, 0)]);
}

#[test]
fn a_block_can_move_again_three_ticks_after_it_started() {
    // The second pusher stands beside, and gets power by hand. If that is too early it still fires when the block lands, as that updates it.
    for at in 1..5 {
        let p = [2, 0, -1];
        let got = run(&[&FIRST[..], &[([1, 0, 0], Glass), (p, pusher(SOUTH))]].concat(), &[GO, (at, [2, 0, -2], Some(Redstone))], 14);
        assert_eq!(of(&got, p), [(at.max(3), true, 1)]);
    }
}

#[test]
fn a_piston_that_retracts_can_fire_and_be_moved_again_three_ticks_later() {
    for after in 1..5 {
        // It updates itself when it is back in.
        let got = run(&FIRST, &[GO, (5, GO.1, None), (5 + after, GO.1, GO.2)], 14);
        assert_eq!(of(&got, [0; 3]), [(0, true, 0), (5, false, 0), (5 + after.max(3), true, 0)]);
        let p = [0, 0, -1];
        let got = run(&[&FIRST[..], &[(p, pusher(SOUTH))]].concat(), &[GO, (5, GO.1, None), (5 + after, [0, 0, -2], Some(Redstone))], 14);
        assert_eq!(of(&got, p), [(5 + after.max(3), true, 1)]);
    }
}

#[test]
fn a_pusher_that_pushes_its_own_power_away_stays_out_for_three_ticks() {
    // The redstone is beside it, on slime that it pushes.
    let start = [([0, 0, 0], pusher(EAST)), ([1, 0, 0], Slime), ([1, 0, 1], Slime), ([0, 0, 1], Redstone)];
    let got = run(&start, &[(0, [0, 0, -1], Some(Sandstone))], 12);
    assert_eq!(of(&got, [0; 3]), [(0, true, 3), (3, false, 0)]);
}

#[test]
fn a_sticky_piston_pulls_after_a_pulse_of_two_ticks_if_it_went_into_air() {
    let blocks = [([0, 0, 0], sticky(EAST)), ([2, 0, 0], Glass)];
    for out in 1..6 {
        let got = run(&blocks, &[GO, (out, GO.1, None)], 14);
        assert_eq!(of(&got, [0; 3]), [(0, true, 0), (out, false, 1)], "{out}");
    }
}

#[test]
fn a_sticky_piston_drops_what_it_pushed_after_a_short_pulse() {
    let blocks = [([0, 0, 0], sticky(EAST)), ([1, 0, 0], Glass)];
    let pulled: Vec<usize> = (1..6).map(|out| run(&blocks, &[GO, (out, GO.1, None)], 14)[1].3).collect();
    assert_eq!(pulled, [0, 0, 1, 1, 1]);
}

#[test]
fn quasi_power_needs_an_update() {
    // Redstone lands above the cell above the piston: nothing tells the piston.
    let (first, up) = ([0, 2, 0], [-1, 2, 0]);
    let blocks = [(first, pusher(EAST)), ([1, 2, 0], Redstone), ([2, 0, 0], pusher(SOUTH))];
    let go = (0, up, GO.2);
    assert_eq!(of(&run(&blocks, &[go], 14), [2, 0, 0]), []);
    assert_eq!(of(&run(&blocks, &[go, (8, [2, -1, 0], Some(Sandstone))], 14), [2, 0, 0]), [(8, true, 0)]);
}

#[test]
fn a_push_that_is_blocked_is_lost_if_nothing_updates_the_piston_later() {
    // Two blocks in a row: the far one is on its way when the piston gets its power, and lands where the piston does not notice.
    let p = [0, 0, 5];
    let blocks = [(p, pusher(EAST)), ([1, 0, 5], Glass), ([2, 0, 4], Glass), ([2, 0, 3], pusher(SOUTH))];
    for (at, fires) in [(0, false), (1, false), (2, false), (3, true)] {
        let got = run(&blocks, &[(0, [2, 0, 2], Some(Redstone)), (at, [-1, 0, 5], Some(Redstone))], 30);
        assert_eq!(of(&got, p).len(), usize::from(fires), "{at} {got:?}");
    }
}

/// A piston beside redstone that another piston pushes away in the same tick, after it fired itself: `first` says which of them gets its update first.
fn zero(face: u8, sticky: bool, ahead: Pos, first: bool) -> Vec<(i32, Pos, bool, usize)> {
    // The other one, at x = 0, pushes the redstone at x = 1. The one that is looked at is beside that.
    let (p, other) = ([1, 1, 0], [0, 0, 0]);
    let blocks = [(other, pusher(EAST)), ([1, 0, 0], Redstone), (p, Piston { sticky, face, extended: false }), (ahead, Glass)];
    let mut sim = Sim::new();
    sim.place(blocks.iter().map(|b| (b.0, b.1.code())), 12).unwrap();
    // The other one gets power from outside; the looked at one an update.
    let machine = Machine { blocks: blocks.to_vec(), start: if first { vec![Trigger::Update(p), Trigger::Power(other, 9)] } else { vec![Trigger::Power(other, 9), Trigger::Update(p)] }, later: vec![] };
    sim.start(&machine, 12).unwrap();
    let mut out = vec![];
    for t in 0..8 {
        sim.tick().unwrap();
        out.extend(sim.strokes().into_iter().map(|s| (t, s.piston, s.extends, s.blocks.len())));
    }
    out
}

#[test]
fn a_piston_whose_power_another_one_pushes_away_goes_out_and_in_in_one_tick() {
    let p = [1, 1, 0];
    assert_eq!(of(&zero(SOUTH, false, [1, 1, 1], true), p), [(0, true, 1), (0, false, 0)]);
    // A sticky one pulls what is two ahead, and leaves what it pushed.
    assert_eq!(of(&zero(SOUTH, true, [1, 1, 2], true), p), [(0, true, 0), (0, false, 1)]);
    assert_eq!(of(&zero(SOUTH, true, [1, 1, 1], true), p), [(0, true, 1), (0, false, 0)]);
    // If the power goes first nothing happens.
    assert_eq!(of(&zero(SOUTH, false, [1, 1, 1], false), p), []);
}

#[test]
fn a_piston_that_went_out_and_in_in_one_tick_can_be_moved_three_ticks_later() {
    for after in 1..5 {
        let (p, other, mover) = ([1, 1, 0], [0, 0, 0], [1, 1, -1]);
        let blocks = vec![(other, pusher(EAST)), ([1, 0, 0], Redstone), (p, pusher(EAST)), (mover, pusher(SOUTH))];
        let machine = Machine { blocks, start: vec![Trigger::Update(p), Trigger::Power(other, 9)], later: vec![(after, Trigger::Power(mover, 9))] };
        let mut sim = Sim::new();
        sim.start(&machine, 12).unwrap();
        let mut got = vec![];
        for t in 0..10 {
            sim.tick().unwrap();
            got.extend(sim.strokes().into_iter().filter(|s| s.piston == mover).map(|s| (t, s.extends, s.blocks.len())));
        }
        assert_eq!(got.first(), Some(&(after.max(3), true, 1)), "{after}");
    }
}

#[test]
fn a_sticky_piston_with_a_short_pulse_makes_the_block_in_front_land_when_it_comes_in() {
    // How many ticks after the push the block in front and the one behind that are at rest, per length of the pulse.
    let rest = |sticky: bool, out: i32| {
        let p = Piston { sticky, face: EAST, extended: false };
        let mut sim = Sim::new();
        sim.start(&Machine { blocks: vec![([0; 3], p), ([1, 0, 0], Slime), ([2, 0, 0], Glass)], start: vec![Trigger::Power([0; 3], out)], later: vec![] }, 12).unwrap();
        let mut lands = [None; 2];
        for t in 0..10 {
            sim.tick().unwrap();
            for (k, x) in [2, 3].into_iter().enumerate() {
                if lands[k].is_none() && sim.cells().iter().any(|c| c.at == [x, 0, 0] && c.moving.is_none()) { lands[k] = Some(t); }
            }
        }
        lands
    };
    for out in [1, 2] {
        assert_eq!(rest(false, out), [Some(2), Some(2)], "{out}");
        assert_eq!(rest(true, out), [Some(out.min(2)), Some(2)], "{out}");
    }
}

#[test]
fn a_sticky_piston_with_a_short_pulse_makes_an_observer_fire_earlier() {
    let fire_at = |sticky: bool, out: i32| {
        let p = Piston { sticky, face: EAST, extended: false };
        let mut sim = Sim::new();
        sim.start(&Machine { blocks: vec![([0; 3], p), ([1, 0, 0], eye(UP)), ([2, -1, 0], pusher(SOUTH))], start: vec![], later: vec![(1, Trigger::Power([0; 3], out))] }, 12).unwrap();
        let mut fired = vec![];
        for t in 0..10 {
            sim.tick().unwrap();
            if sim.strokes().iter().any(|s| s.piston == [2, -1, 0] && s.extends) { fired.push(t); }
        }
        fired
    };
    assert_eq!(fire_at(false, 1), [5]);
    assert_eq!(fire_at(true, 1), [4]);
    assert_eq!(fire_at(true, 2), [5]);
    assert_eq!(fire_at(true, 0), [2]);
}
