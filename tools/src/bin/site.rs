//! Writes `web/data.js`: every machine that has a graph, for the page `web/index.html`. Our own flyers first, then the known ones that the importer reads.
use jsim::Machine;
use slimestone_tools::catalog;
use slimestone_tools::construct::{import::watched, layout::{Kind, Layout}};

fn one(name: &str, note: &str, kind: &str, layout: &Layout) -> String {
    let w = &layout.world;
    let words: Vec<String> = w.segments.iter().map(|s| (0..w.c).map(|t| if s.back.has(t as usize) { '-' } else if s.goes(t) { '1' } else { '0' }).collect()).collect();
    let loads = layout.loads();
    let lengths: Vec<i32> = (0..w.segments.len()).map(|s| {
        let xs: Vec<i32> = layout.cells.iter().filter(|c| c.segment == s).map(|c| c.x).collect();
        if xs.is_empty() { 0 } else { xs.iter().max().unwrap() - xs.iter().min().unwrap() + 1 }
    }).collect();
    let cells: Vec<_> = layout.cells.iter().map(|c| {
        let (kind, face) = match c.kind {
            Kind::Glue => (if w.slime[c.segment] { "slime" } else { "honey" }, 0),
            Kind::Observer(d) => ("observer", d),
            Kind::Idle(d, sticky) => ("idle", d + if sticky { 6 } else { 0 }),
            Kind::Redstone => ("redstone", 0),
            Kind::Stone => ("sandstone", 0),
            Kind::Lamp => ("redstone_lamp", 0),
            Kind::Glass => ("glass", 0),
            Kind::Terracotta => ("terracotta", 0),
        };
        format!("[{kind:?},{},{face},{},{},{}]", c.segment, c.x, c.lane.0, c.lane.1)
    }).collect();
    let pistons: Vec<_> = w.pistons.iter().zip(&layout.pistons).map(|(q, &((y, z), x))| {
        let r = &q.roles[0];
        let moves: Vec<usize> = r.track.moves.iter().collect();
        let back: Vec<usize> = r.track.back.iter().collect();
        let shots: Vec<[i32; 2]> = r.shots.iter().map(|s| [s.fire, s.back() - s.fire]).collect();
        let by: Vec<usize> = r.sources(q.victim, r.shots[0]).map_or(vec![], |s| s.iter().collect());
        format!(r#"{{"victim":{},"pull":{},"sticky":{},"leaves":{},"face":{},"at":[{},{y},{z}],"moves":{moves:?},"back":{back:?},"shots":{shots:?},"by":{by:?}}}"#,
            q.victim, q.sticky, q.sticky || q.leaves, q.leaves, u8::from(q.face != 1), x + r.x)
    }).collect();
    let updaters: Vec<_> = layout.updaters.iter().map(|u| format!(r#"{{"of":{},"face":{},"sticky":{},"at":[{},{},{}]}}"#, u.of, u.face, u.sticky, u.x, u.lane.0, u.lane.1)).collect();
    let zero = w.pistons.iter().flat_map(|q| &q.roles[0].shots).any(|s| s.zero());
    let backward = w.segments.iter().any(|s| !s.back.is_empty());
    let leaves = w.pistons.iter().any(|q| q.leaves);
    let mut tags: Vec<&str> = vec![kind];
    if kind == "pingu" { tags = vec!["Pingu-compute"]; }
    if !layout.updaters.is_empty() { tags.push("updaters"); }
    if zero { tags.push("0-tick"); }
    if leaves { tags.push("sticky-push"); }
    if backward { tags.push("backward"); }
    let probs = layout.problems();
    let slime: Vec<bool> = w.slime.clone();
    format!(r#"{{"name":{name:?},"note":{note:?},"kind":{kind:?},"tags":{tags:?},"c":{},"steps":{},"limit":{},"loads":{loads:?},"lengths":{lengths:?},"slime":{slime:?},"flies":{},"problems":{},"words":{words:?},"cells":[{}],"pistons":[{}],"updaters":[{}]}}"#,
        w.c, w.steps(), layout.limit(), layout.broken().is_none(), probs.len(), cells.join(","), pistons.join(","), updaters.join(","))
}

fn main() {
    let root = catalog::folder().join("..");
    let mut out = vec![];
    for (folder, note, kind) in [("flyers", "built from a graph here", "own"), ("search/suite", "built by speed sweep", "search"), ("search/ring", "found by ring search", "search"), ("search/best", "found by search.py", "search")] {
        let Ok(all) = std::fs::read_dir(root.join(folder)) else { continue };
        let mut files: Vec<_> = all.map(|f| f.expect("a file").path()).filter(|p| p.extension().is_some_and(|e| e == "layout")).collect();
        files.sort();
        for file in files {
            let layout = Layout::read(&std::fs::read_to_string(&file).expect("a file")).expect("a layout");
            out.push(one(&file.file_stem().unwrap_or_default().to_string_lossy(), note, kind, &layout));
        }
    }
    for known in catalog::all().expect("the catalog").iter().filter(|k| k.flat() && k.in26 && k.file.is_some() && k.blocks < 200) {
        if let Ok(w) = known.machine().and_then(|m| watched(&m, 12)) { out.push(one(&known.title(), &format!("fmdb catalog, {} {}", known.who, known.date), "catalog", &w.layout)); }
    }
    // Pingu's machines, as blocks and their start. The page shows the PL that the engine needs, which is in the name (or given below).
    let mut pingu: Vec<_> = std::fs::read_dir(root.join("search/pingu")).map(|all| all.map(|f| f.expect("a file").path()).filter(|p| p.extension().is_some_and(|e| e == "txt")).collect()).unwrap_or_default();
    pingu.sort();
    for file in pingu {
        let name = file.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let pl: usize = name.rsplit_once("-PL").and_then(|(_, n)| n.parse().ok()).unwrap_or(11);
        match Machine::load(file.to_str().expect("a path")).and_then(|m| watched(&m, pl)) {
            Ok(w) => {
                let l = &w.layout;
                let short = format!("pingu_{}in{}_pl{pl}_{}b", l.world.steps(), l.world.c, l.cells.len() + l.pistons.len() + l.updaters.len());
                let entry = one(&short, &format!("by Pingu, {name}"), "pingu", l);
                out.push(entry.replacen(&format!("\"limit\":{},", w.layout.limit()), &format!("\"limit\":{pl},"), 1));
            }
            Err(why) => eprintln!("{name}: {why}"),
        }
    }
    let path = root.join("web/data.js");
    std::fs::write(&path, format!("const MACHINES = [\n{}\n];\n", out.join(",\n"))).expect("cannot write web/data.js");
    println!("{} machines in web/data.js", out.len());
}
