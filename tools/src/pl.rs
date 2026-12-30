//! The push limits that a machine works with, and how that is written:
//!
//! | written | works with a push limit |
//! |---|---|
//! | `PL12` | of 12 or more |
//! | `PL12#` | of exactly 12 |
//! | `PL13-30` | from 13 to 30 |
//! | `PL9.12.15` | of 9, 12 or 15 |
//! | `PL9-10.13-15` | from 9 to 10 or from 13 to 15 |
//! | `PL12.17+` | of 12, or of 17 or more (a list whose last part has no end) |
use crate::construct::{import::watched, layout::Layout};
use jsim::Machine;
use std::{collections::BTreeMap, path::PathBuf};

/// All that decides what comes out: the engine and how its result is read. A change to one of these measures everything anew.
const CODE: &[&str] = &[
    include_str!("../../engine/c/jsim.c"), include_str!("../../engine/c/engine/umrun.h"), include_str!("../../engine/c/engine/umengine.h"),
    include_str!("../../engine/c/engine/umvox.h"), include_str!("../../engine/c/engine/ument.h"), include_str!("../../engine/c/engine/blockshapes.h"),
    include_str!("../../engine/c/engine/mthtables.h"), include_str!("../../jsim/src/lib.rs"), include_str!("pl.rs"), include_str!("construct/import.rs"),
    include_str!("construct/export.rs"), include_str!("construct/layout.rs"), include_str!("construct/text.rs"), include_str!("construct/physics.rs"),
];

/// FNV-1a: the same with every Rust version, so the file also holds on the machine that publishes the website.
fn hash(parts: &[&str]) -> u64 {
    parts.iter().flat_map(|p| p.bytes().chain([0])).fold(0xcbf29ce484222325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3))
}

/// What was measured before, in a file with a line "key lowest label" each, so that only new and changed machines are flown.
pub struct Cache {
    path: PathBuf,
    code: String,
    old: BTreeMap<u64, Measured>,
    used: BTreeMap<u64, Measured>,
}

impl Cache {
    pub fn load(path: PathBuf) -> Cache {
        let old = std::fs::read_to_string(&path).unwrap_or_default().lines().filter_map(|line| {
            let mut words = line.split(' ');
            let key = u64::from_str_radix(words.next()?, 16).ok()?;
            Some((key, words.next()?.parse().ok().zip(words.next().map(String::from))))
        }).collect();
        Cache { path, code: format!("{:016x}", hash(CODE)), old, used: BTreeMap::new() }
    }

    /// `machine` says all about what is measured: the text of its file.
    pub fn get(&mut self, machine: &str, measure: impl FnOnce() -> Measured) -> Measured {
        let key = hash(&[&self.code, machine]);
        let found = self.old.get(&key).cloned().unwrap_or_else(measure);
        self.used.insert(key, found.clone());
        found
    }

    /// Keeps what was asked for this time: what is gone or changed drops out.
    pub fn save(&self) -> std::io::Result<()> {
        let lines: String = self.used.iter().map(|(key, m)| match m {
            Some((lowest, label)) => format!("{key:016x} {lowest} {label}\n"),
            None => format!("{key:016x} -\n"),
        }).collect();
        std::fs::write(&self.path, lines)
    }
}

/// The label for a set of limits, ascending. All were tried up to `top`, and `top` is more than the machine has blocks: so one that works there works
/// with every higher limit too.
pub fn label(works: &[usize], top: usize) -> String {
    let mut runs: Vec<(usize, usize)> = vec![];
    for &n in works {
        match runs.last_mut() {
            Some(run) if run.1 + 1 == n => run.1 = n,
            _ => runs.push((n, n)),
        }
    }
    let alone = runs.len() == 1;
    let parts: Vec<String> = runs.iter().map(|&(a, b)| match () {
        _ if b >= top && alone => format!("{a}"),
        _ if b >= top => format!("{a}+"),
        _ if a == b && alone => format!("{a}#"),
        _ if a == b => format!("{a}"),
        _ => format!("{a}-{b}"),
    }).collect();
    if parts.is_empty() { "PL?".into() } else { format!("PL{}", parts.join(".")) }
}

/// The lowest of the limits that work, and their label.
pub type Measured = Option<(usize, String)>;

fn measured(top: usize, works: impl Fn(usize) -> bool) -> Measured {
    let all: Vec<usize> = (1..=top).filter(|&n| works(n)).collect();
    Some((*all.first()?, label(&all, top)))
}

/// More than any stroke of so many blocks can move, with a few more for what a start puts there.
fn above(blocks: usize) -> usize {
    blocks + 8
}

/// Every limit that a layout flies with.
pub fn of_layout(layout: &Layout) -> Measured {
    measured(above(layout.cells.len() + layout.pistons.len() + layout.updaters.len()), |n| layout.flies(n, 2, 16))
}

/// Every limit at which a machine with its start flies at the speed of `layout`.
pub fn of_machine(machine: &Machine, layout: &Layout) -> Measured {
    let speed = (layout.world.c, layout.world.steps());
    measured(above(machine.blocks.len()), |n| watched(machine, n).is_ok_and(|w| (w.layout.world.c, w.layout.world.steps()) == speed))
}

#[cfg(test)]
mod tests {
    use super::label;

    #[test]
    fn written_as_agreed() {
        assert_eq!(label(&[12, 13, 14], 14), "PL12");
        assert_eq!(label(&[12], 40), "PL12#");
        assert_eq!(label(&[13, 14, 15], 40), "PL13-15");
        assert_eq!(label(&[9, 12, 15], 40), "PL9.12.15");
        assert_eq!(label(&[9, 10, 13, 14, 15], 40), "PL9-10.13-15");
        assert_eq!(label(&[12, 17, 18], 18), "PL12.17+");
        assert_eq!(label(&[], 18), "PL?");
    }
}
