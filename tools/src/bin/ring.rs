//! MOVES [LAPS] [--pushes 2,4] [--out DIR]: a ring for the cycle 3 (MOVES + 1), see `construct/ring.rs`. Writes its timing for `graph-construct build --timing`.
//! `--floor MOVES REST,REST..`: the fewest pistons that the heaviest segment carries per slot, if the segments rest in these. Nothing is built or flown.
use slimestone_tools::construct::ring::{floor, riders, Ring};

fn list(text: &str) -> Result<Vec<usize>, String> {
    text.split(',').map(|n| n.trim().parse().map_err(|_| format!("no number: {n}"))).collect()
}

fn run(args: &[String]) -> Result<(), String> {
    let number = |text: &String| text.parse::<usize>().map_err(|_| format!("no number: {text}"));
    if let [flag, moves, rests] = args {
        if flag == "--floor" {
            let (moves, rests) = (number(moves)?, list(rests)?);
            if moves == 0 || rests.iter().any(|&r| r > moves) { return Err(format!("the slots are 0 to {moves}")); }
            println!("{}", floor(moves, &rests).into_iter().map(|n| n.map_or("impossible".into(), |n| n.to_string())).collect::<Vec<_>>().join(" "));
            return Ok(());
        }
    }
    let (mut plain, mut pushes, mut out) = (vec![], None, None);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--pushes" => pushes = Some(list(args.next().ok_or("--pushes 2,4")?)?),
            "--out" => out = Some(args.next().ok_or("--out DIR")?),
            _ => plain.push(number(arg)?),
        }
    }
    let (moves, laps) = match plain[..] { [moves] => (moves, 1), [moves, laps] => (moves, laps), _ => return Err("MOVES [LAPS] [--pushes 2,4] [--out DIR], or --floor MOVES REST,REST..".into()) };
    let ring = match pushes { Some(pushes) => Ring::with(moves, laps, pushes.into_iter().collect())?, None => Ring::new(moves, laps)? };
    let cycle = 3 * ring.slots();
    println!("{moves} in {cycle} ({:.3} blocks per second), {} segments, {} pistons", 20.0 * moves as f64 / cycle as f64, ring.count(), ring.strokes().len());
    println!("graph: {}", ring.graph());
    let most = riders(ring.slots(), &ring.rests(), &ring.strokes()).ok_or("its neighbours cannot carry all pistons")?.into_iter().flatten().max().unwrap_or(0);
    println!("every segment carries {most} pistons, so {} blocks are left for glue and power at push limit 12", 12usize.saturating_sub(most));
    println!("{} rungs, {} pistons without one; the glue has to climb {} blocks along x in all", ring.rungs().len(), ring.alone(), ring.climb());
    if let Some(tight) = ring.tight() { println!("push limit {tight} if every row of rungs finds room (not built, not flown)"); }
    if let Some(dir) = out {
        std::fs::create_dir_all(dir).map_err(|e| format!("{dir}: {e}"))?;
        for (pinned, end) in [(false, "free"), (true, "pinned")] {
            let file = format!("{dir}/ring_{moves}in{cycle}_{}s_{end}.txt", ring.count());
            std::fs::write(&file, ring.timing(pinned).write()).map_err(|e| format!("{file}: {e}"))?;
            println!("{file}");
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(why) = run(&args) {
        eprintln!("{why}");
        std::process::exit(2);
    }
}
