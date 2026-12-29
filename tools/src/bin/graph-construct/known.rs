//! The catalog of known machines.
use super::{options::Options, LIMIT};
use jsim::{Fate, Sim};
use slimestone_tools::catalog::{self, Known, Seen};
use std::sync::{atomic::{AtomicUsize, Ordering::Relaxed}, Mutex};

/// So long a machine may take to get going, as in fmdb.
const TICKS: i32 = 6000;

/// The lightest known machine that is as fast, in words.
pub fn record(speed: f64) -> String {
    catalog::record(speed).map_or(format!("the catalog has nothing that flies {speed:.2} blocks per second straight ahead"), |known| {
        format!("the lightest in the catalog from {speed:.2} blocks per second on: {} with PL {} and {:.2} blocks per second, by {}", known.title(), known.limit, known.speed(), known.who)
    })
}

fn line(known: &Known) -> String {
    format!("{:10} PL {:3} {:6.3} b/s {:3} gt {:>12} {:5} blocks  {} {}  {}", known.title(), known.limit, known.speed(), known.cycle, format!("{:?}", known.by).replace(' ', ""), known.blocks, known.date, known.who,
        if known.note == "-" { "" } else { &known.note })
}

pub fn catalog(options: &Options) {
    let mut all = catalog::all().unwrap_or_else(|e| panic!("{e}"));
    let (most, fast) = (options.number("--most").unwrap_or(usize::MAX), options.number("--fast").unwrap_or(0.0));
    all.retain(|known| {
        let text = format!("{} {} {} {}", known.title(), known.name, known.who, known.kinds).to_lowercase();
        options.from(0).iter().all(|word| text.contains(&word.to_lowercase())) && (!options.has("--flat") || known.flat()) && known.limit <= most && known.speed() >= fast - 0.005
    });
    all.sort_by(|a, b| a.limit.cmp(&b.limit).then(b.speed().total_cmp(&a.speed())).then(a.id.cmp(&b.id)));
    if !options.has("--check") {
        all.iter().for_each(|known| println!("{}", line(known)));
        return println!("{} ways to fly", all.len());
    }
    let (next, seen) = (AtomicUsize::new(0), Mutex::new(vec![]));
    std::thread::scope(|scope| for _ in 0..options.number("--jobs").unwrap_or_else(|| (slimestone_tools::default_jobs() / 2).max(1)) {
        scope.spawn(|| {
            let mut sim = Sim::new();
            while let Some((i, known)) = Some(next.fetch_add(1, Relaxed)).and_then(|i| Some((i, all.get(i)?))) {
                let what = known.check(&mut sim, LIMIT, TICKS);
                seen.lock().unwrap().push((i, what));
            }
        });
    });
    let mut seen = seen.into_inner().unwrap();
    seen.sort_by_key(|one| one.0);
    let mut count = std::collections::BTreeMap::new();
    for (i, what) in seen {
        let known = &all[i];
        let (kind, text) = match what {
            Err(e) => ("cannot be read", e),
            Ok(Seen::Blocks) => ("blocks that the engine here does not know, or too many", String::new()),
            Ok(Seen::Same { limit, ways: 8 }) if limit == known.limit => ("the same", String::new()),
            Ok(Seen::Same { limit, ways }) if limit == known.limit => ("the same, but not in all of the 8 ways to turn and mirror it", format!("{ways}")),
            Ok(Seen::Same { limit, .. }) => ("the same, but another push limit", format!("{limit}")),
            Ok(Seen::Other { limit, ways, start }) => ("the same with another start", format!("PL {limit}, {ways} of 8 ways, {start:?}")),
            Ok(Seen::Differs(Fate::Gone(stop))) => ("too much for the engine here", stop.to_string()),
            Ok(Seen::Differs(fate)) if !known.in26 => ("not as in the catalog, but fmdb did not see that in 26.3 either", format!("{fate:?}")),
            Ok(Seen::Differs(fate)) if known.note.contains("walls") => ("not the same, but walls are only glass here", format!("{fate:?}")),
            Ok(Seen::Differs(fate)) => ("DIFFERENT from what fmdb saw in 26.3", format!("{fate:?}")),
        };
        *count.entry(kind).or_insert(0) += 1;
        if kind != "the same" { println!("{}\n      {kind} {text}", line(known)); }
    }
    for (kind, n) in count { println!("{n:5} {kind}"); }
}
