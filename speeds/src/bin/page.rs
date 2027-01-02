//! page: writes speeds/web/data.js with the engine of every target (speeds/best if the page can read it, else speeds/found), and links
//! the page's other files from web/ beside it. Serve speeds/web.
use slimestone_tools::construct::layout::Layout;
use slimestone_tools::entry::{brought, entry, measure};
use std::path::Path;

fn main() {
    std::fs::create_dir_all("speeds/web").unwrap();
    for file in std::fs::read_dir("web").expect("run from the root").flatten() {
        let to = Path::new("speeds/web").join(file.file_name());
        if file.file_name() != "data.js" && !to.exists() {
            std::os::unix::fs::symlink(Path::new("../../web").join(file.file_name()), to).unwrap();
        }
    }
    let mut sim = jsim::Sim::new();
    let mut out = vec![];
    for (b, targets) in [(1, "speeds/targets.txt"), (2, "speeds/targets2.txt"), (3, "speeds/targets3.txt")] {
    speeds::MOVES.store(b, std::sync::atomic::Ordering::Relaxed);
    for t in std::fs::read_to_string(targets).unwrap().lines() {
        let best = std::fs::read_to_string(format!("speeds/best/{b}in{t}.txt")).ok().and_then(|text| {
            let (_, _, layout) = measure(&brought(&text, false).ok()?).ok()?;
            Some((text, layout, "optimized"))
        });
        let one = best.or_else(|| {
            let text = std::fs::read_to_string(format!("speeds/found/{b}in{t}.layout")).ok()?;
            let layout = Layout::read(&text).ok()?;
            Some((text, layout, "first found"))
        });
        let Some((text, layout, how)) = one else { continue };
        // Only the limits that were flown are written: from the lowest that works up to the game's 12.
        let _ = &text;
        let t: i32 = t.parse().unwrap();
        let measured = layout.machine().filter(|m| speeds::flies(&mut sim, m, t, speeds::LIMIT)).map(|m| {
            let low = speeds::lowest(&mut sim, &m, t, speeds::LIMIT);
            (low, format!("PL{low}-12"))
        });
        out.push(entry(&format!("{b}in{t}"), &format!("speed hunt, {b} blocks in {t} gt, {how}"), "search", &layout, &measured));
    }
    }
    // The 3-block engines there were before: the search found none.
    for line in std::fs::read_to_string("web/data.js").unwrap().lines() {
        if ["FM-986", "3in14_pl15", "3in14_exp_pl15_48b"].iter().any(|name| line.replace("\": \"", "\":\"").starts_with(&format!("{{\"name\":\"{name}\""))) {
            out.push(line.trim_end_matches(',').to_string());
        }
    }
    std::fs::write("speeds/web/data.js", format!("const MACHINES = [\n{}\n];\n", out.join(",\n"))).unwrap();
    println!("{} machines in speeds/web/data.js, {} optimized", out.len(), out.iter().filter(|e| e.contains(", optimized")).count());
}
