//! Dumping and restoring a world, and writing layouts as machines.
use jsim::{fate, Block, Cell, Fate, Machine, Sim, EAST};
use slimestone_tools::construct::bits::Bits;
use slimestone_tools::construct::layout::{self, Kind, Layout};
use slimestone_tools::construct::physics::{Piston, Role, Shot, Track, World};

fn cases() -> Vec<(String, Machine)> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../cases");
    let mut names: Vec<String> = std::fs::read_dir(root).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names.into_iter().filter_map(|n| Some((n.clone(), Machine::load(&format!("{root}/{n}")).ok()?))).collect()
}

fn sorted(mut cells: Vec<Cell>) -> Vec<Cell> {
    cells.sort_unstable();
    cells
}

/// The moving blocks in their order.
fn moving(cells: &[Cell]) -> Vec<Cell> {
    cells.iter().filter(|c| c.moving.is_some()).copied().collect()
}

/// Runs a machine for so long, dumps and restores it, and compares both worlds for 200 ticks. None: all the same.
fn restored(machine: &Machine, after: i32, events_seen: &mut usize) -> Option<String> {
    let (mut a, mut b) = (Sim::new(), Sim::new());
    a.start(machine, 12).unwrap();
    (0..after).for_each(|_| a.tick().unwrap());
    let events = a.events();
    *events_seen += usize::from(!events.is_empty());
    b.restore(&a.cells(), &a.ticks(), 12).unwrap();
    events.into_iter().for_each(|e| b.push_event(e).unwrap());
    for t in 0..=200 {
        if t > 0 {
            let (x, y) = (a.tick(), b.tick());
            if x != y { return Some(format!("tick {t}: {x:?} and {y:?}")); }
        }
        let (ca, cb) = (a.cells(), b.cells());
        if moving(&ca) != moving(&cb) { return Some(format!("tick {t}: moving blocks differ")); }
        if sorted(ca) != sorted(cb) { return Some(format!("tick {t}: cells differ")); }
        if a.ticks() != b.ticks() { return Some(format!("tick {t}: scheduled ticks differ")); }
        if a.events() != b.events() { return Some(format!("tick {t}: events differ")); }
    }
    None
}

#[test]
fn a_restored_world_goes_on_the_same() {
    let mut sim = Sim::new();
    let flyers: Vec<_> = cases().into_iter().filter(|(n, m)| n.starts_with("fmdb_") && n.contains("Horizontal") && matches!(fate(&mut sim, m, 12, 600, 1), Fate::Flies { .. })).collect();
    let (mut passed, mut events, mut dumps) = (0, 0, 0);
    for (name, machine) in &flyers {
        // At 100 ticks as asked, and at some other places in the cycle.
        let bad = [100, 101, 102, 103, 105, 107, 111].into_iter().find_map(|after| {
            dumps += 1;
            restored(machine, after, &mut events).map(|why| format!("dumped at {after}: {why}"))
        });
        match bad {
            None => passed += 1,
            Some(why) => println!("{name}: {why}"),
        }
    }
    println!("restore: {passed} of {} flying machines the same; {events} of {dumps} dumps had waiting events", flyers.len());
    assert!(!flyers.is_empty());
    assert_eq!(passed, flyers.len());
}

/// A layout written by hand, and the machine of `cases/` that it was read from: that, turned so often, after so many ticks.
struct Real {
    name: &'static str,
    turns: usize,
    ticks: i32,
    layout: Layout,
}

/// Pistons as (lane, x, sticky, victim, fire, hold, moves).
fn layout_of(c: i32, segments: &[&[usize]], cells: &[(usize, Kind, (i32, i32), i32)], pistons: &[((i32, i32), i32, bool, usize, i32, i32, &[usize])]) -> Layout {
    let track = |moves: &[usize]| Track::new(c, moves.iter().copied().collect::<Bits>());
    let mut world = World::new(c, segments.iter().map(|m| track(m)).collect());
    world.pistons = pistons.iter().enumerate().map(|(q, &(_, _, sticky, victim, fire, hold, moves))| {
        let role = Role { track: track(moves), shots: vec![Shot { fire, hold }], x: 0, carry: vec![Default::default(); c as usize], wait: Bits::default(), shoves: Bits::default() };
        Piston { leaves: false, sticky, face: if sticky { -1 } else { 1 }, victim, column: q, roles: vec![role] }
    }).collect();
    let cells = cells.iter().map(|&(segment, kind, lane, x)| layout::Cell { segment, kind, lane, x }).collect();
    let mut out = Layout { world, cells, pistons: pistons.iter().map(|p| (p.0, p.1)).collect(), updaters: vec![], counted: None };
    out.settle();
    out
}

/// A pusher, a sticky piston and an observer, one step in 9 ticks.
fn with_observer() -> Real {
    use Kind::{Glue, Observer, Redstone};
    let cells = [(0, Glue, (0, 2), 0), (1, Redstone, (0, 0), 1), (1, Glue, (0, 0), 2), (1, Observer(4), (1, 1), 2), (1, Glue, (0, 1), 2)];
    let pistons: [((i32, i32), i32, bool, usize, i32, i32, &[usize]); 2] = [((0, 1), 0, false, 1, 3, 2, &[0]), ((0, 2), 2, true, 0, 7, 1, &[3])];
    Real { name: "25_9GT_ENGINE", turns: 2, ticks: 21, layout: layout_of(9, &[&[0], &[3]], &cells, &pistons) }
}

/// Four pushers and redstone blocks, two steps in 12 ticks.
fn with_redstone() -> Real {
    use Kind::{Glue, Redstone};
    let glue = |segment, lane, x| (segment, Glue, lane, x);
    let cells = [
        glue(0, (1, 1), 0), glue(0, (1, 2), 0), glue(0, (1, 2), 1), glue(0, (1, 2), 2), (1, Redstone, (0, 0), 1), glue(0, (1, 2), 3), glue(0, (0, 2), 4),
        (0, Redstone, (2, 2), 3), glue(0, (1, 2), 4), glue(0, (1, 1), 4), glue(1, (0, 1), 2), glue(1, (0, 0), 2), glue(1, (1, 0), 2),
    ];
    let pistons: [((i32, i32), i32, bool, usize, i32, i32, &[usize]); 4] =
        [((0, 2), 2, false, 0, 3, 2, &[0, 9]), ((1, 1), 2, false, 0, 6, 2, &[0, 3]), ((1, 0), 0, false, 1, 9, 2, &[3, 6]), ((0, 1), 1, false, 1, 0, 2, &[6, 9])];
    Real { name: "fmdb_FM-1173_Unidirectional_Horizontal_3.333_bps", turns: 1, ticks: 33, layout: layout_of(12, &[&[3, 6], &[0, 9]], &cells, &pistons) }
}

/// The machine of a case, turned in quarters around the y axis.
fn turned(name: &str, turns: usize) -> Machine {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../cases");
    Machine::load(&format!("{root}/{name}")).unwrap().turned(turns, false)
}

/// At every tick of the cycle the snapshot is the world that the real machine has then.
#[test]
fn snapshots_are_what_the_real_machine_does() {
    for real in [with_observer(), with_redstone()] {
        let machine = turned(real.name, real.turns);
        let run = |ticks: i32| {
            let mut sim = Sim::new();
            sim.start(&machine, 12).unwrap();
            (0..ticks).for_each(|_| sim.tick().unwrap());
            sim
        };
        // Where the layout is: by the corner of all blocks at tick 0.
        let low = |cells: Vec<Cell>| {
            let blocks = cells.into_iter().filter(|c| !matches!(c.moving.map_or(c.block, |g| g.block), Block::Head { .. }));
            blocks.fold([i32::MAX; 3], |low, c| [0, 1, 2].map(|a| low[a].min(c.at[a])))
        };
        let mut built = Sim::new();
        real.layout.snapshot(0).load(&mut built, [0; 3], 12).unwrap();
        let (there, here) = (low(run(real.ticks).cells()), low(built.cells()));
        let by = [0, 1, 2].map(|a| there[a] - here[a]);
        let mut lost = 0;
        for t in 0..real.layout.world.c {
            let mut a = run(real.ticks + t);
            real.layout.snapshot(t).load(&mut built, by, 12).unwrap();
            assert_eq!(sorted(built.cells()), sorted(a.cells()), "{} tick {t}", real.name);
            let order = |mut ticks: Vec<([i32; 3], i32)>| { ticks.sort_unstable(); ticks };
            assert_eq!(order(built.ticks()), order(a.ticks()), "{} tick {t}: scheduled ticks", real.name);
            // Every event that the snapshot has is one that the real world has. That may have more: pushes that come to nothing.
            let (mine, theirs) = (built.events(), a.events());
            assert!(mine.iter().all(|e| theirs.contains(e)), "{} tick {t}: events {mine:?}, real {theirs:?}", real.name);
            lost += theirs.len() - mine.len();
            // The next tick is the same: the same strokes, and the same world after it. The order of events that were queued between
            // two ticks is not in the timing, so neither is that of their strokes.
            built.tick().unwrap();
            a.tick().unwrap();
            let strokes = |sim: &mut Sim| { let mut of = sim.strokes(); of.sort_by_key(|s| s.piston); of };
            assert_eq!(strokes(&mut built), strokes(&mut a), "{} tick {t}: strokes", real.name);
            assert_eq!(sorted(built.cells()), sorted(a.cells()), "{} after tick {t}", real.name);
        }
        println!("{}: all {} snapshots as the real machine; it has {lost} events more, which move nothing", real.name, real.layout.world.c);
    }
}

#[test]
fn layouts_fly_and_give_machines() {
    for real in [with_observer(), with_redstone()] {
        let (name, layout) = (real.name, real.layout);
        println!("{name}: limit {}, problems {:?}", layout.limit(), layout.problems());
        assert_eq!(layout.stray(12, 30), None, "{name}");
        let start = std::time::Instant::now();
        assert!(layout.flies(12, 8, 30), "{name}");
        println!("{name}: flies, {:?}; broken {:?}", start.elapsed(), layout.broken());
        let start = std::time::Instant::now();
        let machine = layout.machine().unwrap_or_else(|| panic!("{name}: no machine"));
        println!("{name}: machine with {} blocks, start {:?}, found in {:?}", machine.blocks.len(), machine.start, start.elapsed());
        assert!(matches!(fate(&mut Sim::new(), &machine, layout.limit(), 600, 4), Fate::Flies { .. }));
        // Without any one of its redstone blocks or observers it does not fly.
        for (i, cell) in layout.cells.iter().enumerate().filter(|(_, c)| matches!(c.kind, Kind::Redstone | Kind::Observer(_))) {
            let mut broken = layout.clone();
            broken.cells.remove(i);
            broken.settle();
            assert!(!broken.flies(12, 8, 30), "{name} without {cell:?}");
            let start = std::time::Instant::now();
            assert!(broken.machine().is_none(), "{name} without {cell:?} gives a machine");
            println!("{name} without {:?} at {:?}: does not fly, no machine ({:?})", cell.kind, cell.lane, start.elapsed());
        }
    }
}

/// An observer that moves again 3, 4 or 5 ticks after a move: before it fired, when it just got power, and while it had it.
#[test]
fn an_observer_that_moves_again_soon_is_as_in_the_snapshot() {
    let pusher = Block::Piston { sticky: false, face: EAST, extended: false };
    for g in [3, 4, 5] {
        let cell = layout::Cell { segment: 0, kind: Kind::Observer(3), lane: (0, 1), x: 1 };
        let world = World::new(20, vec![Track::new(20, [0, g].into_iter().collect())]);
        let layout = Layout { world, cells: vec![cell], pistons: vec![], updaters: vec![], counted: None };
        let blocks = [([0, 0, 0], pusher), ([1, 0, 0], Block::Slime), ([1, 0, 1], Block::Observer { looks: jsim::UP, powered: false })];
        let mut sim = Sim::new();
        sim.place(blocks.iter().map(|b| (b.0, b.1.code())), 12).unwrap();
        for t in 0..12 {
            // A redstone block sends the first pusher off, and a second pusher takes the observer on.
            if t == 0 { sim.set([-1, 0, 0], Some(Block::Redstone)).unwrap(); }
            if t == 1 { sim.set([1, 0, 1], Some(pusher)).unwrap(); }
            if t == g { sim.set([1, 0, 2], Some(Block::Redstone)).unwrap(); }
            sim.tick().unwrap();
            let real = sim.cells().into_iter().find(|c| matches!(c.moving.map_or(c.block, |g| g.block), Block::Observer { .. })).unwrap();
            let snapshot = layout.snapshot(t as i32 + 1);
            assert_eq!(snapshot.cells, [real], "gap {g}, end of tick {t}");
            let order = |mut ticks: Vec<([i32; 3], i32)>| { ticks.sort_unstable(); ticks };
            assert_eq!(order(snapshot.ticks), order(sim.ticks()), "gap {g}, end of tick {t}: scheduled ticks");
        }
    }
}

