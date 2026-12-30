//! A machine as an entry of the website's `MACHINES`, and machines from files that anyone brings.
use crate::{construct::{import::watched, layout::{Kind, Layout}}, pl::Measured};
use jsim::{Block, Machine, Trigger};

/// One machine as the page reads it. `measured`: what the engine says of its push limit (`pl.rs`), the lowest and all of them as written.
pub fn entry(name: &str, note: &str, kind: &str, layout: &Layout, measured: &Measured) -> String {
    // The words of an imported file are a stranger's, and the page puts them in as HTML.
    let (name, note) = if kind == "imported" { (clean(name, 60), clean(note, 120)) } else { (name.into(), note.into()) };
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
            Kind::NoteBlock => ("note_block", 0),
            Kind::Trapdoor => ("iron_trapdoor", 0),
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
    // Without an engine result there is only what the graph says, which is marked as unsure.
    let (limit, pl) = measured.clone().unwrap_or_else(|| (layout.limit(), format!("PL{}?", layout.limit())));
    format!(r#"{{"name":{name:?},"note":{note:?},"kind":{kind:?},"tags":{tags:?},"c":{},"steps":{},"limit":{},"pl":{pl:?},"loads":{loads:?},"lengths":{lengths:?},"slime":{slime:?},"flies":{},"problems":{},"words":{words:?},"cells":[{}],"pistons":[{}],"updaters":[{}]}}"#,
        w.c, w.steps(), limit,
        // An imported machine was flown in the engine, which decides. The model's own check does not know all that it does.
        kind == "imported" || layout.broken().is_none(), probs.len(), cells.join(","), pistons.join(","), updaters.join(","))
}

/// Only characters that are harmless in the page.
fn clean(text: &str, most: usize) -> String {
    text.chars().filter(|&c| c.is_ascii_alphanumeric() || " _.,()+-".contains(c)).take(most).collect::<String>().trim().into()
}

/// The largest file and machine that anyone may bring.
const MOST_BYTES: usize = 64 << 10;
const MOST_BLOCKS: usize = 500;

/// A file that someone brought: a machine `.txt`, or a `.layout`. Lines that start with "#" are left out.
pub fn brought(text: &str, is_layout: bool) -> Result<Machine, String> {
    if text.len() > MOST_BYTES {
        return Err("the file is too large".into());
    }
    let text: String = text.lines().filter(|l| !l.trim_start().starts_with('#')).map(|l| format!("{l}\n")).collect();
    let machine = if is_layout {
        Layout::read(&text)?.machine().ok_or("no way was found to start this layout from rest")?
    } else {
        Machine::read(&text, "")?
    };
    if machine.blocks.len() > MOST_BLOCKS {
        return Err(format!("more than {MOST_BLOCKS} blocks"));
    }
    Ok(machine)
}

/// The most machines in one `.bundle`.
const MOST_PARTS: usize = 50;

/// The machines in a file of `search/imported`: a `.txt` or a `.layout` is one; a `.bundle` has several, each under a line "=== NAME.txt" or
/// "=== NAME.layout". Returns the name, whether it is a layout, and the text.
pub fn parts(name: &str, ending: &str, text: &str) -> Result<Vec<(String, bool, String)>, String> {
    if ending != "bundle" {
        return Ok(vec![(name.into(), ending == "layout", text.into())]);
    }
    let mut out: Vec<(String, bool, String)> = vec![];
    for line in text.lines() {
        if let Some(head) = line.strip_prefix("=== ") {
            let (part, ending) = head.trim().rsplit_once('.').unwrap_or((head, ""));
            out.push((part.into(), ending == "layout", String::new()));
        } else if let Some(last) = out.last_mut() {
            last.2 += line;
            last.2.push('\n');
        }
    }
    if out.is_empty() || out.len() > MOST_PARTS {
        return Err(format!("a bundle has 1 to {MOST_PARTS} machines, each under a line \"=== NAME.txt\""));
    }
    Ok(out)
}

/// The push limit of the game.
const GAME: usize = 12;

/// The highest push limit that is tried.
const MOST: usize = 64;

/// What may start a machine whose file does not say: a piston is updated or pulsed, or a block is put beside it and taken away again.
fn starts(machine: &Machine) -> Vec<(Vec<Trigger>, Vec<(i32, Trigger)>)> {
    let pistons: Vec<_> = machine.blocks.iter().filter(|(_, b)| matches!(b, Block::Piston { .. })).map(|&(p, _)| p).collect();
    let mut out: Vec<(Vec<Trigger>, Vec<(i32, Trigger)>)> = pistons.iter().flat_map(|&p| [(vec![Trigger::Update(p)], vec![]), (vec![Trigger::Pulse(p)], vec![])]).collect();
    for &[x, y, z] in &pistons {
        for at in [[x + 1, y, z], [x - 1, y, z], [x, y + 1, z], [x, y - 1, z], [x, y, z + 1], [x, y, z - 1]] {
            if machine.blocks.iter().all(|&(p, _)| p != at) {
                for facing in 2..6 {
                    out.push((vec![Trigger::Poke(at, Some(Block::Terracotta(facing)))], vec![(6, Trigger::Poke(at, None))]));
                }
            }
        }
    }
    out
}

/// What has to be said besides the push limit: some machines only fly because a stroke is too heavy, and so not with the game's push limit.
pub fn remark(machine: &Machine, limit: usize, note: &str) -> String {
    if limit < GAME && watched(machine, GAME).is_err() {
        // In front, as a note is cut off at its end.
        format!("The start found does not work at push limit {GAME}. {note}")
    } else {
        note.into()
    }
}

/// Keeps the first error that says more than that it did not fly.
fn tell(told: &mut Option<String>, e: String) {
    if !e.starts_with("it stops at") && !e.contains("loops") {
        told.get_or_insert(e);
    }
}

/// Starts a machine in the engine, and finds the lowest push limit that it flies with. Returns it with that limit and its layout.
pub fn measure(machine: &Machine) -> Result<(Machine, usize, Layout), String> {
    let machine = if machine.start.is_empty() {
        // What went wrong with a start that did make it move says more than that nothing was found.
        let mut told = None;
        let found = starts(machine).into_iter().find_map(|(start, later)| {
            let tried = Machine { blocks: machine.blocks.clone(), start, later };
            match watched(&tried, MOST) {
                Ok(_) => Some(tried),
                Err(e) => { tell(&mut told, e); None }
            }
        });
        // Nothing simple did it: look further (`starting.rs`).
        let found = found.or_else(|| {
            let simple = starts(machine).into_iter().map(|(start, later)| start.into_iter().map(|t| (0, t)).chain(later).collect()).collect();
            crate::starting::search(machine, simple, |tried, limit| watched(tried, limit).map_err(|e| tell(&mut told, e)).ok().map(|_| tried.clone()))
        });
        found.ok_or_else(|| told.unwrap_or_else(|| "none of the starts that were tried makes it fly: if you know one, add a line like \"update X Y Z\" to a .txt of its blocks".into()))?
    } else {
        machine.clone()
    };
    let mut why = String::new();
    for limit in 1..=MOST {
        match watched(&machine, limit) {
            Ok(w) => return Ok((machine, limit, w.layout)),
            Err(e) => why = e,
        }
    }
    Err(why)
}
