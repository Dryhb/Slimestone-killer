//! Writes `web/data.js`: every machine that has a graph, for the page `web/index.html`. Our own flyers first, then the known ones that the importer reads.
use jsim::Machine;
use slimestone_tools::catalog;
use slimestone_tools::construct::{import::watched, layout::Layout};
use slimestone_tools::entry::{brought, entry, measure, parts, remark};
use slimestone_tools::pl;

fn main() {
    let root = catalog::folder().join("..");
    let mut out = vec![];
    // Flying every push limit takes minutes: what was measured before is taken from here.
    let mut limits = pl::Cache::load(root.join("search/limits.tsv"));
    for (folder, note, kind) in [("flyers", "built from a graph here", "own"), ("search/suite", "built by speed sweep", "search"), ("search/ring", "found by ring search", "search"), ("search/best", "found by search.py", "search")] {
        let Ok(all) = std::fs::read_dir(root.join(folder)) else { continue };
        let mut files: Vec<_> = all.map(|f| f.expect("a file").path()).filter(|p| p.extension().is_some_and(|e| e == "layout")).collect();
        files.sort();
        for file in files {
            let text = std::fs::read_to_string(&file).expect("a file");
            let layout = Layout::read(&text).expect("a layout");
            // Every push limit is flown: what the graph alone says can be one too low, and some stop flying above a limit.
            out.push(entry(&file.file_stem().unwrap_or_default().to_string_lossy(), note, kind, &layout, &limits.get(&text, || pl::of_layout(&layout))));
        }
    }
    for known in catalog::all().expect("the catalog").iter().filter(|k| k.flat() && k.in26 && k.file.is_some() && k.blocks < 200) {
        if let Ok((m, w)) = known.machine().and_then(|m| watched(&m, 12).map(|w| (m, w))) { out.push(entry(&known.title(), &format!("fmdb catalog, {} {}", known.who, known.date), "catalog", &w.layout, &limits.get(&format!("{:?}{:?}{:?}", m.blocks, m.start, m.later), || pl::of_machine(&m, &w.layout)))); }
    }
    // Pingu's machines, as blocks and their start. The name has a push limit that they fly with (or it is given below).
    let mut pingu: Vec<_> = std::fs::read_dir(root.join("search/pingu")).map(|all| all.map(|f| f.expect("a file").path()).filter(|p| p.extension().is_some_and(|e| e == "txt")).collect()).unwrap_or_default();
    pingu.sort();
    for file in pingu {
        let name = file.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let pl: usize = name.rsplit_once("-PL").and_then(|(_, n)| n.parse().ok()).unwrap_or(11);
        match Machine::load(file.to_str().expect("a path")).and_then(|m| watched(&m, pl).map(|w| (m, w))) {
            Ok((m, w)) => {
                let l = &w.layout;
                let short = format!("pingu_{}in{}_pl{pl}_{}b", l.world.steps(), l.world.c, l.cells.len() + l.pistons.len() + l.updaters.len());
                out.push(entry(&short, &format!("by Pingu, {name}"), "pingu", l, &limits.get(&format!("{:?}{:?}{:?}", m.blocks, m.start, m.later), || pl::of_machine(&m, l))));
            }
            Err(why) => eprintln!("{name}: {why}"),
        }
    }
    // Machines of others that are kept in the bank (they come as pull requests): a machine file, a layout, or a bundle of them. The first line of a
    // machine says what it is: "# ...". A bad one is named and left out: it must not stop the website.
    let mut others: Vec<_> = std::fs::read_dir(root.join("search/imported")).map(|all| all.map(|f| f.expect("a file").path()).filter(|p| p.extension().is_some_and(|e| e == "txt" || e == "layout" || e == "bundle")).collect()).unwrap_or_default();
    others.sort();
    for file in others {
        let stem = file.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let ending = file.extension().unwrap_or_default().to_string_lossy().into_owned();
        let machines = match std::fs::read_to_string(&file).map_err(|e| e.to_string()).and_then(|text| parts(&stem, &ending, &text)) {
            Ok(machines) => machines,
            Err(why) => { eprintln!("{stem}: {why}"); continue; }
        };
        for (name, is_layout, text) in machines {
            // A panic leaves the cache as it was: it only takes what was measured to the end.
            let one = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let note = text.lines().next().and_then(|l| l.strip_prefix("# ")).unwrap_or("imported");
                let (machine, lowest, layout) = measure(&brought(&text, is_layout)?)?;
                let note = &remark(&machine, lowest, note);
                let measured = limits.get(&format!("{:?}{:?}{:?}", machine.blocks, machine.start, machine.later), || pl::of_machine(&machine, &layout));
                // Two machines with one name could not both be picked on the page.
                let mut own = name.clone();
                for n in 2.. {
                    let made = entry(&own, note, "imported", &layout, &measured);
                    let head = &made[..made.find(",\"note\"").unwrap_or(made.len())];
                    if !out.iter().any(|e| e.starts_with(head)) {
                        return Ok::<_, String>(made);
                    }
                    own = format!("{name}_{n}");
                }
                unreachable!()
            }));
            match one.unwrap_or_else(|_| Err("the engine could not read it".into())) {
                Ok(entry) => out.push(entry),
                Err(why) => eprintln!("{name}: {why}"),
            }
        }
    }
    limits.save().expect("cannot write search/limits.tsv");
    let path = root.join("web/data.js");
    std::fs::write(&path, format!("const MACHINES = [\n{}\n];\n", out.join(",\n"))).expect("cannot write web/data.js");
    println!("{} machines in web/data.js", out.len());
}
