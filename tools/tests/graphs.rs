//! From a graph to blocks that fly in the engine.
use slimestone_tools::construct::{build::{self, explore}, export::GAME, graph, layout::Layout, plan::Plan, timing::{Timing, Without}};

fn make(text: &str, cycle: f64) -> Option<Layout> {
    let (graph, _) = graph::read([text], Some(cycle)).unwrap();
    graph::construct(&graph, None, &|plan| build::build(plan, build::usual_steps(plan) / 8, 1, None)).layout
}

#[test]
fn small_graphs_become_machines_that_fly() {
    // The third number: the push limit that a small build surely gets. Last: does one trigger start it?
    for (text, cycle, most, starts) in [
        ("A>B, B<A", 9.0, 7, true),
        ("A>B, B>C, C>A", 9.0, 8, true),
        ("A>B, B>C, C>D, D>A", 12.0, 8, true),
        ("A<B, B<C, C<A", 9.0, 8, false),
        ("A>B 2, B<A 2", 16.0, 12, true),
    ] {
        let layout = make(text, cycle).unwrap_or_else(|| panic!("nothing for {text}"));
        assert_eq!(layout.problems(), Vec::<String>::new(), "{text}");
        assert!(layout.limit() <= most, "{text}: {}", layout.limit());
        assert!(layout.flies(GAME, 8, 30), "{text} does not fly");
        let machine = layout.machine();
        assert!(!starts || machine.is_some(), "{text} does not start");
        // What is written is what was built.
        let again = Layout::read(&layout.write()).unwrap();
        assert_eq!((again.write(), again.loads(), again.problems()), (layout.write(), layout.loads(), vec![]), "{text}");
    }
}

#[test]
fn a_puller_does_not_wait_for_itself() {
    // Its only power would be on the segment that it pulls.
    assert!(make("A>B, B<A", 12.0).is_none_or(|layout| layout.flies(GAME, 4, 20)));
    let text = "word 0000000100 slime\nword 1000000000 slime\ncell 0 Glue 32768 32768 32767\ncell 0 Glue 32768 32769 32768\ncell 0 Glue 32768 32769 32767\ncell 1 Glue 32769 32767 32768\ncell 1 Glue 32769 32768 32768\ncell 0 Redstone 32768 32769 32769\ncell 1 Redstone 32769 32767 32767\npiston 0 1 -1 0 32768 32768 32768\nrole 3:3 0 0 - -\npiston 1 0 1 1 32769 32768 32767\nrole 0:2 0 7 - -\n";
    let layout = Layout::read(text).unwrap();
    assert!(!layout.problems().is_empty() && !layout.flies(GAME, 1, 10));
}

#[test]
fn the_explorer_makes_a_flyer_lighter() {
    let start = make("A>B, B<A", 10.0).unwrap();
    let rules = explore::Rules { keep: false, same: false, locked: vec![] };
    let (best, _) = explore::explore(&start, Without::default(), &rules, 4.0, 1, &|_, _| ());
    assert!(best.limit() <= start.limit() && best.broken().is_none(), "{:?}", best.broken());
}

#[test]
fn graphs_are_read_as_they_are_written() {
    let text = "A-dot1, C-dot1, A>B 2, B<A 1, C>A 3, dot1>B 1";
    let (one, names) = graph::read([text], None).unwrap();
    let (two, _) = graph::read([&graph::write(&one, &names)[..]], None).unwrap();
    assert_eq!((one.count, &one.arrows, one.moves), (two.count, &two.arrows, two.moves));
    assert_eq!((one.count, one.dots.len(), one.moves), (3, 1, 4.0));
    for bad in ["A>A 1", "A>B 0", "A>B, C>D", "A-B", ""] { assert!(graph::read([bad], None).is_err(), "{bad}"); }
}

/// Known machines, built anew from their timing alone, are not heavier than what somebody found by hand.
#[test]
fn known_machines_are_built_as_light() {
    for (name, limit) in [("FM-1738", 3), ("FM-1179", 11), ("FM-1180", 12), ("FM-1183", 7), ("FM-987", 12)] {
        let machine = slimestone_tools::catalog::find(name).unwrap().machine().unwrap();
        let known = slimestone_tools::construct::import::layout(&machine, 12).unwrap();
        assert_eq!(known.limit(), limit, "{name}");
        let plan = Plan::new(&Timing::of(&known).unwrap()).unwrap();
        let best = (1..=4).filter_map(|seed| build::build(&plan, build::usual_steps(&plan), seed, None)).min_by_key(|l| l.limit()).unwrap();
        assert!(best.broken().is_none() && best.limit() <= limit, "{name}: {}", best.limit());
    }
}
