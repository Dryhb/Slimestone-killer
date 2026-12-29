//! What the constructor knows about a flyer, a timing or a graph.
use super::{open, options::Options, plan, save};
use slimestone_tools::construct::{behaviours::{behaviours, Job}, bits::Bits, build::{known, too_many, trial::Bench}, estimate::{self, Graph}, layout::Kind, physics::{Atom, Piston, Role, Shot, Track, World}, plan::Plan, schedule, timing::{word, Timing, Without}};
use std::collections::BTreeSet;

/// Stops with a reason when there is no answer.
fn answer<T>(result: Result<T, String>) -> T {
    result.unwrap_or_else(|reason| {
        eprintln!("{reason}");
        std::process::exit(1)
    })
}

pub fn free(options: &Options) {
    print!("{}", Timing::free(tracks(options.from(0)), Without::default(), |_, _| true).write());
}

fn tracks(words: &[String]) -> Vec<Track> {
    words.iter().map(|w| Track::new(w.len() as i32, word(w))).collect()
}

fn bits(moves: &Bits, c: i32) -> String {
    (0..c as usize).map(|t| if moves.has(t) { '1' } else { '0' }).collect()
}

/// When a piston fires, and in brackets how many ticks longer than it has to it stays out.
fn shots(shots: &[Shot]) -> String {
    shots.iter().map(|shot| if shot.hold == 0 { shot.fire.to_string() } else { format!("{} (+{})", shot.fire, shot.hold) }).collect::<Vec<_>>().join(" and ")
}

pub fn behave(options: &Options) {
    let words = tracks(options.from(0));
    let world = World::new(words[0].c, words);
    for (victim, word) in world.segments.iter().enumerate() {
        for (tick, pull) in word.moves.iter().flat_map(|t| [(t as i32, false), (t as i32, true)]) {
            let job = Job { victim, tick, pull };
            for does in behaviours(&world, job, &job.volleys(word), None) {
                println!("{victim} {tick:2} {}: fires {}, moves {}{}", if pull { "pull" } else { "push" }, shots(&does.shots),
                    does.courses.iter().map(|moves| bits(moves, word.c)).collect::<Vec<_>>().join(" or "),
                    if does.shoves.is_empty() { String::new() } else { format!(", shoves {}", bits(&does.shoves, word.c)) });
            }
        }
    }
}

/// Has `behaviours` everything that the pistons of real flyers do?
pub fn known(options: &Options) {
    let (mut good, mut bad) = (0, 0);
    for file in options.from(0) {
        let Ok(layout) = open(file).map_err(|reason| println!("skip {reason}")) else { continue };
        let world = &layout.world;
        for (i, q) in world.pistons.iter().enumerate() {
            for fire in q.roles.iter().map(Role::fire).collect::<BTreeSet<_>>() {
                let roles: Vec<_> = q.roles.iter().filter(|r| r.fire() == fire).collect();
                let shots = &roles[0].shots;
                let job = Job { victim: q.victim, tick: shots[0].hits(q.sticky), pull: q.sticky };
                let mut courses: Vec<Bits> = roles.iter().map(|r| r.track.moves.clone()).collect();
                courses.sort();
                courses.dedup();
                if behaviours(world, job, std::slice::from_ref(shots), None).iter().any(|does| does.courses == courses) {
                    good += 1;
                } else {
                    bad += 1;
                    println!("{file}: piston {i}, that fires at {fire}, moves {}", courses.iter().map(|moves| bits(moves, world.c)).collect::<Vec<_>>().join(" or "));
                }
            }
        }
    }
    println!("{good} known, {bad} not");
}

/// Answers one graph after the other, each on a line: what was worked out about the words of one is still there for the next, which is most of the time.
fn estimates() {
    let mut text = String::new();
    for line in std::io::stdin().lines().map(|line| line.expect("text")) {
        if line == "end" {
            println!("{}", Graph::read(&text).map_or("null".into(), |(graph, wish)| estimate::estimate(&graph, &wish).json(&graph)));
            text.clear();
        } else {
            text += &line;
            text.push('\n');
        }
    }
}

pub fn estimate(options: &Options) {
    if options.has("--many") {
        return estimates();
    }
    let (graph, wish) = answer(Graph::read(&std::io::read_to_string(std::io::stdin()).expect("a graph")));
    let got = estimate::estimate(&graph, &wish);
    println!("{}", got.json(&graph));
    if let Some(timing) = got.timing.ok().filter(|_| options.has("--why")) {
        for pick in &timing.picks {
            println!("{} {} at {:2}, by {:?}: {:?}\n    power {:?}", if pick.pull { "pull" } else { "push" }, pick.victim(), pick.t, pick.who, pick.way, pick.sources);
        }
    }
}

pub fn options(options: &Options) {
    println!("{}", schedule::options(options.count(0, "MOVES"), options.count(1, "CYCLE"), options.count(2, "RESTS"), options.maybe(3) == Some("even")));
}

pub fn timing(options: &Options) {
    let layout = answer(open(options.word(0, "FLYER")));
    // Apart from the timing, so that `build` can read that.
    eprintln!("loads {:?}", layout.loads());
    print!("{}", answer(Timing::of(&layout)).write());
}

pub fn ranking(options: &Options) {
    let mut found: Vec<([usize; 3], Vec<usize>, &str)> = options.from(0).iter().map(|file| {
        let mut loads = answer(open(file)).loads();
        loads.sort_unstable_by(|a, b| b.cmp(a));
        let most = loads[0];
        ([most, too_many(&loads, most - 1), too_many(&loads, most.saturating_sub(2))], loads, file.as_str())
    }).collect();
    found.sort();
    for ([most, next, after], loads, file) in found {
        println!("PL {most}, {next} too many for {}, {after} for {} {loads:?} {file}", most - 1, most.saturating_sub(2));
    }
}

pub fn check(options: &Options) {
    let (mut good, mut bad, mut skipped) = (0, 0, 0);
    for file in options.from(0) {
        let layout = match open(file) {
            Ok(layout) => layout,
            Err(reason) => {
                skipped += 1;
                println!("skip {reason}");
                continue;
            }
        };
        let problems = layout.problems();
        if problems.is_empty() { good += 1 } else { bad += 1 }
        println!("{} {file}: {} segments, {} pistons, cycle {}, load {}", if problems.is_empty() { "ok  " } else { "BAD " },
            layout.world.segments.len(), layout.pistons.len(), layout.world.c, layout.limit());
        problems.iter().take(6).for_each(|p| println!("      {p}"));
    }
    println!("{good} accepted, {bad} rejected, {skipped} skipped");
}

pub fn read(options: &Options) {
    for file in options.from(0) {
        match open(file).and_then(|layout| known::missing(&layout)) {
            Ok(missing) if missing.is_empty() => println!("whole {file}"),
            Ok(missing) => {
                println!("PART  {file}: {} pistons", missing.len());
                for why in &missing { println!("      {why}"); }
            }
            Err(reason) => println!("NOT   {file}: {reason}"),
        }
    }
}

pub fn parts(options: &Options) {
    for file in options.from(1) {
        let bench = Bench::new(plan(options.word(0, "TIMING")), &[open(file).unwrap()]).expect("a flyer with this timing");
        println!("{:?}", bench.parts(0).expect("a flyer that can be read"));
    }
}

pub fn pistons(options: &Options) {
    let l = answer(open(options.word(0, "FLYER")));
    let (riders, c) = (l.riders(), l.world.c as usize);
    for (s, load) in l.loads().into_iter().enumerate() {
        let own = |glue: bool| l.cells.iter().filter(|c| c.segment == s && (c.kind == Kind::Glue) == glue).count();
        println!("segment {s}: load {load} = {} glue + {} power + {} pistons, per move {:?}", own(true), own(false), load - own(true) - own(false),
            l.world.segments[s].moves.iter().map(|t| riders[s * c + t]).collect::<Vec<_>>());
        println!("   word {}, cells {:?}", l.world.segments[s].moves.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(" "), l.cells.iter().filter(|c| c.segment == s).map(|c| (c.kind == Kind::Glue, c.x, c.lane.0, c.lane.1)).collect::<Vec<_>>());
    }
    for (q, &(lane, x)) in l.world.pistons.iter().zip(&l.pistons) {
        println!("{} {} at {lane:?} x {x}", if q.sticky { "pull" } else { "push" }, q.victim);
        for r in &q.roles {
            println!("   fires {} contact {} carry {:?} wait {:?}", shots(&r.shots), l.world.contact(q, r), r.carry, r.wait);
        }
        for (a, at, y) in l.atoms() {
            if (at.0 - lane.0).abs() + (at.1 - lane.1).abs() <= 1 && (y - x).abs() < 4 && !matches!(a, Atom::Piston(_)) {
                println!("      {a:?} {} {} carries {:?} fires {}", at == lane, y - x, l.world.carried(a, &q.roles[0], at != lane, y - x), l.world.fires(a, q, &q.roles[0], at != lane, y - x));
            }
        }
    }
}

pub fn world(options: &Options) {
    let layout = answer(open(options.word(0, "FLYER")));
    let plan = answer(Timing::of(&layout).and_then(|timing| Plan::new(&timing)));
    let list = |bits: &Bits| format!("{:?}", bits.iter().collect::<Vec<_>>());
    let all = |parts: Vec<String>| format!("[{}]", parts.join(","));
    let piston = |q: &Piston| {
        let roles = q.roles.iter().map(|r| {
            let carry = r.carry.iter().map(|c| format!("[{},{:?}]", c.any, c.iter().collect::<Vec<_>>())).collect();
            format!(r#"{{"moves":{},"shots":[{}],"x":{},"carry":{},"wait":{},"shoves":{}}}"#, list(&r.track.moves), r.shots.iter().map(|shot| format!("[{},{}]", shot.fire, shot.hold)).collect::<Vec<_>>().join(","), r.x, all(carry), list(&r.wait), list(&r.shoves))
        }).collect();
        format!(r#"{{"victim":{},"sticky":{},"face":{},"column":{},"roles":{}}}"#, q.victim, q.sticky, q.face, q.column, all(roles))
    };
    let shares = plan.groups.iter().flat_map(|g| g.shares.iter().map(move |s| (g, s))).map(|(g, s)| {
        format!(r#"{{"victim":{},"arrow":{},"pull":{},"moves":{},"shoves":{},"pistons":{},"spots":{:?}}}"#, g.victim, s.arrow, plan.world.pistons[s.spots[0]].sticky, list(&s.moves), list(&s.shoves), s.pistons, s.spots)
    }).collect();
    let groups = plan.groups.iter().map(|g| format!(r#"{{"victim":{},"counts":{:?}}}"#, g.victim, g.counts)).collect();
    println!(r#"{{"c":{},"segments":{},"slime":{:?},"cells":{},"pistons":{},"at":{},"spots":{},"plates":{:?},"shares":{},"groups":{}}}"#, layout.world.c,
        all(layout.world.segments.iter().map(|s| list(&s.moves)).collect()), layout.world.slime,
        all(layout.cells.iter().map(|c| format!(r#"[{},"{:?}",{},{},{}]"#, c.segment, c.kind, c.lane.0, c.lane.1, c.x)).collect()),
        all(layout.world.pistons.iter().map(piston).collect()), all(layout.pistons.iter().map(|&((y, z), x)| format!("[{y},{z},{x}]")).collect()),
        all(plan.world.pistons.iter().map(piston).collect()), plan.spots.iter().map(|s| s.plate).collect::<Vec<_>>(), all(shares), all(groups));
}

pub fn spots(options: &Options) {
    let plan = plan(options.word(0, "TIMING"));
    for group in &plan.groups {
        println!("segment {}, moves {:?}", group.victim, group.moves);
        for share in &group.shares {
            println!("  {} {:?}: {:?}", share.arrow, share.moves, share.spots);
        }
    }
    for (i, (spot, q)) in plan.spots.iter().zip(&plan.world.pistons).enumerate() {
        println!("{i}: {} {} fires {}, contact {}, covers {:?}", if q.sticky { "pull" } else { "push" }, q.victim, q.roles.iter().map(|r| shots(&r.shots)).collect::<Vec<_>>().join(" or "), spot.contact, spot.covers);
        println!("     {:?}", spot.feeds);
    }
}

/// A layout as a machine that a player can build, or the other way round.
pub fn convert(options: &Options) {
    save(&answer(open(options.word(0, "FLYER"))), options.word(1, "OUT"));
}

/// What the engine says about layouts: from every tick of the cycle at many places, and whether blocks at rest can be started.
pub fn fly(options: &Options) {
    for file in options.from(0) {
        let layout = match open(file) { Ok(layout) => layout, Err(reason) => { println!("skip {reason}"); continue; } };
        let (limit, flies) = (layout.limit().max(super::LIMIT), |limit| layout.flies(limit, 16, 30));
        let start = layout.machine().map_or("no way found to start it from rest".into(), |machine| format!("starts by {:?}{}", machine.start, machine.later.iter().map(|(at, t)| format!(", {t:?} after {at} gt")).collect::<String>()));
        println!("{file}: every {} gt, {} moves, PL {}, {} problems, {}, {start}", layout.world.c, layout.world.steps(), layout.limit(), layout.problems().len(), if flies(limit) { "flies" } else { "DOES NOT FLY" });
        if let Some((tick, cell)) = layout.stray(limit, 4) { println!("   after tick {tick} this is not where it should be: {cell:?}"); }
    }
}
