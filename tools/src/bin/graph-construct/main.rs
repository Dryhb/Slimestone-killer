//! The graph constructor on the command line. `graph-construct` alone lists what it can do.
mod fuzz;
mod known;
mod make;
mod options;
mod race;
mod show;
mod squeeze;

use jsim::Machine;
use slimestone_tools::construct::{export::GAME as LIMIT, import, layout::Layout, plan::Plan, timing::Timing};
use options::Options;

struct Command {
    name: &'static str,
    /// What comes after the name, and what it is for.
    usage: &'static str,
    help: &'static str,
    /// Its options: those that stand alone, and those with a value.
    flags: &'static [&'static str],
    values: &'static [&'static str],
    run: fn(&Options),
}

const COMMANDS: &[Command] = &[
    Command {
        name: "build", usage: "[--from FLYER] [--timing TIMING] [--steps N | --patience N] [--seed N] [--seeds N] [-o OUT] [--why]",
        help: "makes a flyer for a timing (from standard input if there is no --timing, or that of the flyer). With --seeds it compares so many builds. --why: what came to nothing, and why",
        flags: &["--why"], values: &["--from", "--timing", "--steps", "--patience", "--seed", "--seeds", "-o"], run: make::build,
    },
    Command {
        name: "graph", usage: "GRAPH [CYCLE] [-o OUT] [--steps N] [--seed N] [--quick]",
        help: "estimates a graph like \"A>B 3, B<A 1\" (A pushes B 3 times per cycle, B pulls A once), finds a timing and builds it. CYCLE in gt, or else the fastest one that works. --quick: a small build",
        flags: &["--quick"], values: &["-o", "--steps", "--seed"], run: make::graph,
    },
    Command {
        name: "evolve", usage: "MOVES CYCLE [GRAPH]... [--segments 2-6] [--seconds N] [--slack 2] [--seed N] [--jobs N] [--save DIR] [--log FILE]",
        help: "looks for light flyers by changing graphs, each of them judged by the flyer that comes out. --log: adds a line for every graph", flags: &[], values: &["--segments", "--seconds", "--slack", "--seed", "--jobs", "--save", "--log"], run: make::evolve,
    },
    Command {
        name: "explore", usage: "FLYER SECONDS [SEED] [OUT] [--without BLOCK,BLOCK] [--same | --keep] [--lock SEGMENT,SEGMENT] [--why]",
        help: "looks for a lighter flyer of the same speed, whose graph changes a little at a time: not at all with --same, no segment goes with --keep, and the segments that --lock names (as `timing` numbers them) stay as they are. The blocks to leave out: slime honey piston sticky redstone observer quasi (a timing has a line \"without quasi sticky\" for that)",
        flags: &["--same", "--keep", "--why"], values: &["--without", "--lock"], run: make::explore,
    },
    Command { name: "free", usage: "WORD...", help: "the timing in which any segment may make the moves of any other", flags: &[], values: &[], run: show::free },
    Command { name: "behaviours", usage: "WORD...", help: "what pistons can do between segments with these words", flags: &[], values: &[], run: show::behave },
    Command { name: "known", usage: "FLYER...", help: "does `behaviours` have what the pistons of these flyers do?", flags: &[], values: &[], run: show::known },
    Command {
        name: "estimate", usage: "[--why | --many]", help: "the push limit that a graph should need and a timing for it, as JSON (the graph on standard input: see construct/estimate.rs). --why: its pistons. --many: stays open, for graphs that each end with a line \"end\"; one line per answer, null for what is no graph",
        flags: &["--why", "--many"], values: &[], run: show::estimate,
    },
    Command {
        name: "options", usage: "MOVES CYCLE RESTS [even]", help: "all words, and the pushes and pulls that are possible between any two of them, as JSON",
        flags: &[], values: &[], run: show::options,
    },
    Command { name: "timing", usage: "FLYER", help: "the timing of a flyer, as `build` reads it", flags: &[], values: &[], run: show::timing },
    Command {
        name: "close", usage: "FLYER...", help: "the PL of each flyer, and how many blocks are too many for the next two push limits, the lowest first",
        flags: &[], values: &[], run: show::ranking,
    },
    Command { name: "check", usage: "FLYER...", help: "does the constructor's physics accept these flyers?", flags: &[], values: &[], run: show::check },
    Command {
        name: "read", usage: "FLYER...", help: "can the builder go on from these flyers? If not, what it would have to build anew, and why",
        flags: &[], values: &[], run: show::read,
    },
    Command {
        name: "parts", usage: "TIMING FLYER...", help: "per segment: glue that a piston or power block needs, other glue, power, pistons",
        flags: &[], values: &[], run: show::parts,
    },
    Command { name: "pistons", usage: "FLYER", help: "what every piston of a flyer does, and the blocks around it", flags: &[], values: &[], run: show::pistons },
    Command { name: "world", usage: "FLYER", help: "a flyer and all pistons that its timing allows, with what each does, as JSON", flags: &[], values: &[], run: show::world },
    Command {
        name: "catalog", usage: "[TEXT]... [--check] [--flat] [--most PL] [--fast BPS] [--jobs N]",
        help: "the known machines, the lightest first, those with all these texts in their name, makers or blocks. --flat: only straight ahead. --most, --fast: only up to this push limit, from this speed on. --check: flies them in the engine and compares with what fmdb saw",
        flags: &["--check", "--flat"], values: &["--most", "--fast", "--jobs"], run: known::catalog,
    },
    Command { name: "fly", usage: "FLYER...", help: "what the engine says: do they fly from every tick of the cycle, at many places, and what starts them", flags: &[], values: &[], run: show::fly },
    Command { name: "convert", usage: "FLYER OUT", help: "a layout (.layout) as a machine with its trigger, or the other way round", flags: &[], values: &[], run: show::convert },
    Command { name: "spots", usage: "TIMING", help: "all pistons that a timing allows, with the glue and the power that they need", flags: &[], values: &[], run: show::spots },
    Command {
        name: "squeeze", usage: "DIR [--full] [--seeds N] [--ms N] [--only TEXT] [--mix NAME=N,NAME=N]...",
        help: "compares squeezers: the usual mix and each other one (how many turns each squeezer gets) do a small build of every timing DIR/*.txt and go on from saved flyers (target/squeeze, built when missing) for a short time, or with --full do the usual builds; then a mix that is clearly worse is dropped early",
        flags: &["--full"], values: &["--seeds", "--ms", "--only", "--mix"], run: squeeze::squeeze,
    },
    Command {
        name: "race", usage: "TARGETS FILE... [--seeds N] [--cap SECONDS] [--only TEXT] [--hard] [--patience N] | --targets FILE...",
        help: "how long it takes until a flyer for a timing FILE has a known PL. TARGETS has lines \"name PL PL\": what a usual build gets, and a long one (--hard). With --patience it stops by itself instead, after N times the work that the lowest PL took, and shows the PLs. --targets measures those two PLs (5 usual builds, the middle one; the best of 2 with 14 times the steps)",
        flags: &["--hard", "--targets"], values: &["--seeds", "--cap", "--only", "--patience"], run: race::race,
    },
    Command { name: "fuzz", usage: "N FLYER... [--why]", help: "changes each flyer N times at random: does the physics agree with the simulator?", flags: &["--why"], values: &[], run: fuzz::fuzz },
];


/// A layout (see construct/text.rs), or a machine: blocks at rest and what starts them, or the name of one in the catalog, such as FM-2.
fn open(file: &str) -> Result<Layout, String> {
    if file.ends_with(".layout") {
        return std::fs::read_to_string(file).map_err(|e| e.to_string()).and_then(|text| Layout::read(&text)).map_err(|e| format!("{file}: {e}"));
    }
    let machine = if file.starts_with("FM-") { slimestone_tools::catalog::find(file).and_then(|known| known.machine()) } else { Machine::load(file) };
    machine.and_then(|machine| import::layout(&machine, LIMIT)).map_err(|e| format!("{file}: {e}"))
}

/// Writes a layout, or else what a player has to build and to start, if there is such a thing.
fn save(layout: &Layout, file: &str) {
    let text = if file.ends_with(".layout") { Some(layout.write()) } else { layout.machine().map(|machine| machine.write()) };
    match text {
        Some(text) => std::fs::write(file, text).unwrap_or_else(|e| panic!("{file}: {e}")),
        None => println!("no way found to start it from blocks at rest, so {file} is not written (a name that ends with .layout always works)"),
    }
}

fn timing(file: &str) -> Result<Timing, String> {
    Timing::read(&std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?)
}

fn plan(file: &str) -> Plan {
    timing(file).and_then(|t| Plan::new(&t)).unwrap_or_else(|e| panic!("{file}: {e}"))
}

fn main() {
    // For any command: see `set_sharp`.
    let (strict, args): (Vec<String>, Vec<String>) = std::env::args().skip(1).partition(|arg| arg == "--strict");
    slimestone_tools::construct::physics::set_sharp(strict.is_empty());
    let mut args = args.into_iter();
    let name = args.next().unwrap_or_default();
    let Some(command) = COMMANDS.iter().find(|c| c.name == name) else {
        eprintln!("--strict, with any command: no piston may push what lands in the same tick. Without it the engine says whether that works\n");
        for c in COMMANDS { eprintln!("graph-construct {} {}\n    {}", c.name, c.usage, c.help); }
        std::process::exit(2)
    };
    match Options::read(args, command.flags, command.values) {
        Ok(options) => (command.run)(&options),
        Err(mistake) => {
            eprintln!("{mistake}\ngraph-construct {} {}", command.name, command.usage);
            std::process::exit(2)
        }
    }
}
