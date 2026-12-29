//! Imports the machines of the catalog that fly straight ahead, checks that the layout says where the engine has the blocks, and lists what `problems` finds.
use jsim::{Block, Sim};
use slimestone_tools::catalog::{self, Known};
use slimestone_tools::construct::import::{watched, Watched};
use slimestone_tools::construct::layout::{Kind, Lane, Layout};
use slimestone_tools::construct::side_by_side;
use std::collections::{BTreeMap, BTreeSet};

/// Cycles after the watched ones for which the engine has to agree.
const MORE: usize = 10;

/// What a kind of the layout looks like in the engine, without flags.
fn fits(kind: Kind, block: Block, slime: bool) -> bool {
    match (kind, block) {
        (Kind::Glue, Block::Slime) => slime,
        (Kind::Glue, Block::Honey) => !slime,
        (Kind::Redstone, Block::Redstone) | (Kind::Stone, Block::Sandstone) | (Kind::Glass, Block::Glass) | (Kind::Terracotta, Block::Terracotta(_)) => true,
        (Kind::Lamp, Block::Other(c)) => c & 31 == 9,
        // DIRECTIONS +x -x +y -y +z -z of the output, against where the engine's observer looks.
        (Kind::Observer(d), Block::Observer { looks, .. }) => [4, 5, 0, 1, 2, 3][d as usize] == looks,
        (Kind::Idle(..), Block::Piston { extended: false, .. }) => true,
        _ => false,
    }
}

/// Runs the engine afresh and compares blocks, pistons and strokes of pistons with what the layout says, at every tick.
fn predicted(w: &Watched) -> Result<usize, String> {
    let (layout, c) = (&w.layout, w.layout.world.c);
    let mut sim = Sim::new();
    sim.start(&w.machine, 12).map_err(|e| e.to_string())?;
    for _ in 0..w.start {
        sim.tick().map_err(|e| e.to_string())?;
    }
    let ticks = (3 + MORE) as i32 * c;
    for t in 0..=ticks {
        let (mut blocks, mut pistons) = (BTreeMap::new(), BTreeSet::new());
        let cargo: BTreeSet<_> = layout.cells.iter().filter(|c| matches!(c.kind, Kind::Idle(..))).map(|c| (c.lane, c.x + layout.world.segments[c.segment].made(t))).collect();
        for cell in sim.cells() {
            let block = cell.moving.map_or(cell.block, |g| g.block);
            match block {
                Block::Head { .. } => {}
                Block::Piston { .. } if !cargo.contains(&((cell.at[1], cell.at[2]), cell.at[0])) => { pistons.insert((cell.at[1], cell.at[2], cell.at[0])); }
                _ => { blocks.insert(((cell.at[1], cell.at[2]), cell.at[0]), block); }
            }
        }
        let cells = &layout.cells;
        let agree = cells.len() == blocks.len() && cells.iter().all(|cell| {
            let at: (Lane, i32) = (cell.lane, cell.x + layout.world.segments[cell.segment].made(t));
            blocks.get(&at).is_some_and(|&b| fits(cell.kind, b, layout.world.slime[cell.segment]))
        });
        if !agree {
            return Err(format!("blocks differ at tick {t}"));
        }
        // The updaters do what their pistons do.
        let actors: Vec<_> = layout.pistons.iter().zip(&layout.world.pistons).map(|(&(lane, x), p)| (lane, x, &p.roles[0]))
            .chain(layout.updaters.iter().map(|u| (u.lane, u.x, layout.updater_role(u)))).collect();
        let mine: BTreeSet<_> = actors.iter().map(|&((y, z), x, role)| (y, z, x + role.at(t))).collect();
        if mine != pistons {
            return Err(format!("pistons differ at tick {t}"));
        }
        if t == ticks {
            break;
        }
        sim.tick().map_err(|e| e.to_string())?;
        let mut got: Vec<_> = sim.strokes().iter().map(|s| (s.piston, s.extends)).collect();
        got.sort_unstable();
        let mut want: Vec<_> = actors.iter().flat_map(|&((y, z), x, role)| {
            let now = move |of: i32| (of - t).rem_euclid(c) == 0;
            role.shots.iter().flat_map(move |shot| [(now(shot.fire), true), (now(shot.back()), false)])
                .filter(|e| e.0).map(move |e| ([x + role.at(t), y, z], e.1))
        }).collect();
        want.sort_unstable();
        want.dedup();
        if got != want {
            return Err(format!("strokes differ at tick {t}: {got:?}, not {want:?}"));
        }
    }
    Ok(ticks as usize)
}

/// Each known machine imported, several at a time.
fn imported() -> Vec<(Known, Result<Watched, String>)> {
    let known: Vec<Known> = catalog::all().unwrap().into_iter().filter(|k| k.flat() && k.in26 && k.file.is_some() && k.blocks < 200).collect();
    let jobs = slimestone_tools::default_jobs();
    let parts = side_by_side((0..jobs).map(|j| {
        let known = &known;
        move || known.iter().skip(j).step_by(jobs).map(|k| (k.clone(), k.machine().and_then(|m| watched(&m, 12)))).collect::<Vec<_>>()
    }).collect());
    let mut all: Vec<_> = parts.into_iter().flatten().collect();
    all.sort_by_key(|a| (a.0.id, a.0.mode));
    all
}

/// The kinds of the atoms in a problem, or its words without numbers.
fn group(problem: &str) -> String {
    let atoms: Vec<&str> = ["Glue", "Solid", "Slick", "Wire", "Power", "Point", "Under", "Quasi", "Eye", "Through", "Piston"].into_iter()
        .flat_map(|a| std::iter::repeat_n(a, problem.matches(&format!("{a}(")).count())).collect();
    if !atoms.is_empty() {
        return atoms.join(" + ");
    }
    ["two blocks at", "misses segment", "nobody carries it", "cannot go along", "has no power", "is hit", "pieces"].into_iter()
        .find(|k| problem.contains(k)).unwrap_or(problem).to_string()
}

#[test]
fn layouts() {
    let all = imported();
    let (mut wrong, mut groups) = (vec![], BTreeMap::<String, (usize, BTreeSet<String>, String)>::new());
    let mut errors = BTreeMap::<String, usize>::new();
    println!("name | c segments steps pistons problems | or why not");
    for (known, result) in &all {
        let name = &known.title();
        match result {
            Err(e) => {
                println!("{name} | {e}");
                let kind: String = e.split(" at [").next().unwrap().split(" at (").next().unwrap().split(" in lane").next().unwrap().chars().filter(|c| !c.is_ascii_digit()).collect();
                *errors.entry(kind).or_default() += 1;
            }
            Ok(w) => {
                let layout: &Layout = &w.layout;
                let (c, steps, problems) = (layout.world.c, layout.world.steps(), layout.problems());
                let zero = layout.world.pistons.iter().flat_map(|p| &p.roles[0].shots).filter(|shot| shot.zero()).count();
                let flies = layout.broken().is_none();
                println!("{name} | c {c} segments {} steps {steps} pistons {} updaters {} zero {zero} flies {flies} problems {}", layout.world.segments.len(), layout.pistons.len(), layout.updaters.len(), problems.len());
                for p in problems.iter().take(3) { println!("      {p}"); }
                for p in &problems {
                    let entry = groups.entry(group(p)).or_insert_with(|| (0, BTreeSet::new(), name.clone()));
                    entry.0 += 1;
                    entry.1.insert(name.clone());
                }
                if let Err(e) = predicted(w) {
                    wrong.push(format!("{name}: {e}"));
                }
                let speed = 20.0 * f64::from(steps) / f64::from(c);
                if (speed - known.speed()).abs() > 0.01 {
                    wrong.push(format!("{name}: {speed} blocks per second"));
                }
            }
        }
    }
    println!("\nerrors: {errors:#?}\n\nproblems: count, machines, example");
    for (kind, (count, machines, example)) in &groups {
        println!("{kind} | {count} | {} | {example}", machines.len());
    }
    let ok = all.iter().filter(|a| a.1.is_ok()).count();
    println!("\n{} machines, {ok} layouts, {} predictions or speeds wrong", all.len(), wrong.len());
    assert!(wrong.is_empty(), "{wrong:#?}");
    let fly = all.iter().filter_map(|a| a.1.as_ref().ok()).filter(|w| w.layout.broken().is_none()).count();
    println!("{fly} of them fly");
    assert!(ok >= 160 && fly >= 156, "only {ok} layouts, {fly} fly");
}

/// Machines with updaters, pulses of no ticks and sticky pistons that leave their block. The rules accept them, also after writing and reading.
#[test]
fn updaters() {
    for (name, updaters, zero, leaves) in [("FM-1388", 2, 3, 0), ("FM-1787", 1, 3, 0), ("FM-1743", 0, 0, 1)] {
        let first = watched(&catalog::find(name).unwrap().machine().unwrap(), 12).unwrap().layout;
        let again = Layout::read(&first.write()).unwrap();
        assert_eq!(first.write(), again.write(), "{name}");
        for layout in [&first, &again, &first.later(2)] {
            let pistons = &layout.world.pistons;
            let count = pistons.iter().flat_map(|p| &p.roles[0].shots).filter(|shot| shot.zero()).count();
            assert_eq!((layout.updaters.len(), count, pistons.iter().filter(|p| p.leaves).count()), (updaters, zero, leaves), "{name}");
            assert_eq!((layout.problems(), layout.broken()), (vec![], None), "{name}");
        }
        // Without its updaters it does not fly like that.
        if updaters > 0 { assert!(Layout { updaters: vec![], ..first }.broken().is_some(), "{name}"); }
    }
}
