//! The known Java machines (`catalog/`, out of fmdb: see `py/update_catalog.py`).
use jsim::{fate, Block, Fate, Machine, Pos, Sim, Trigger};
use std::path::PathBuf;

/// One way in which a known machine flies.
#[derive(Clone, Debug)]
pub struct Known {
    pub id: usize,
    pub mode: usize,
    /// Its blocks and start, if the engine knows all of them.
    pub file: Option<PathBuf>,
    /// So far it gets in a cycle of so many gt.
    pub by: Pos,
    /// (There is one with a counter: 10^146.)
    pub cycle: f64,
    /// The push limit that it needs.
    pub limit: usize,
    /// Did fmdb see the same in its engine for 26.3?
    pub in26: bool,
    pub blocks: usize,
    pub kinds: String,
    pub who: String,
    pub date: String,
    pub note: String,
    pub name: String,
}

pub fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../catalog")
}

/// All of them, by number.
pub fn all() -> Result<Vec<Known>, String> {
    let path = folder().join("index.tsv");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut lines = text.lines();
    let names: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
    lines.map(|line| {
        let parts: Vec<&str> = line.split('\t').collect();
        let get = |name: &str| names.iter().position(|n| *n == name).and_then(|i| parts.get(i).copied()).ok_or_else(|| format!("no {name} in: {line}"));
        let number = |name: &str| get(name)?.parse::<i32>().map_err(|e| format!("{name}: {e} in: {line}"));
        let in26 = get("in26")? == "yes";
        Ok(Known {
            id: number("id")? as usize, mode: number("mode")? as usize, file: Some(get("file")?).filter(|f| *f != "-").map(|f| folder().join("machines").join(f)),
            by: [number("x")?, number("y")?, number("z")?], cycle: get("cycle")?.parse().map_err(|_| format!("bad cycle in: {line}"))?, limit: number(if in26 { "pl26" } else { "pl" })? as usize, in26,
            blocks: number("blocks")? as usize, kinds: get("kinds")?.into(), who: get("by")?.into(), date: get("date")?.into(), note: get("note")?.into(), name: get("name")?.into(),
        })
    }).collect()
}

/// "FM-2", or "FM-407.2" for its second way to fly.
pub fn find(name: &str) -> Result<Known, String> {
    let bad = || format!("{name}: there is no such machine in the catalog");
    let (id, mode) = name.strip_prefix("FM-").map(|n| n.split_once('.').unwrap_or((n, "1"))).ok_or_else(bad)?;
    let (id, mode): (usize, usize) = (id.parse().map_err(|_| bad())?, mode.parse().map_err(|_| bad())?);
    all()?.into_iter().find(|known| (known.id, known.mode) == (id, mode)).ok_or_else(bad)
}

/// What became of a known machine in the engine here.
#[derive(Clone, Debug, PartialEq)]
pub enum Seen {
    /// As the catalog says, in so many of the eight ways to turn and mirror it, with a stroke of so many blocks at most.
    Same { limit: usize, ways: usize },
    /// The same with another start.
    Other { limit: usize, ways: usize, start: Trigger },
    Differs(Fate),
    /// There are blocks that the engine does not know.
    Blocks,
}

impl Known {
    /// In blocks per second, as fmdb counts it.
    pub fn speed(&self) -> f64 {
        f64::from(self.by.iter().map(|n| n.abs()).sum::<i32>()) * 20.0 / self.cycle.max(1.0)
    }
    /// Straight ahead, neither up nor down?
    pub fn flat(&self) -> bool {
        self.by[1] == 0 && (self.by[0] == 0) != (self.by[2] == 0)
    }
    pub fn title(&self) -> String {
        format!("FM-{}{}", self.id, if self.mode > 1 { format!(".{}", self.mode) } else { String::new() })
    }
    pub fn machine(&self) -> Result<Machine, String> {
        let file = self.file.as_ref().ok_or_else(|| format!("{}: its blocks are not here ({})", self.title(), self.note))?;
        Machine::load(file.to_str().ok_or("a strange path")?)
    }

    /// Flies it at this push limit, in all eight ways to turn and mirror it.
    pub fn check(&self, sim: &mut Sim, limit: usize, ticks: i32) -> Result<Seen, String> {
        if self.file.is_none() { return Ok(Seen::Blocks); }
        let machine = self.machine()?;
        let mut run = |machine: &Machine, ticks: i32| {
            let ways: Vec<(Fate, usize)> = (0..8).map(|way| {
                let turned = machine.turned(way % 4, way > 3);
                let mut by = self.by;
                if way > 3 { by[0] = -by[0]; }
                (0..way % 4).for_each(|_| by = [-by[2], by[1], by[0]]);
                let fate = fate(sim, &turned, limit, ticks, 2);
                let right = matches!(fate, Fate::Flies { period, by: far, .. } if (0..3).all(|a| f64::from(period) * f64::from(by[a]) == f64::from(far[a]) * self.cycle));
                (fate, if right { most(sim, &turned, limit, fate).max(1) } else { 0 })
            }).collect();
            (ways[0].0, ways.iter().filter(|way| way.1 > 0).count(), ways.iter().map(|way| way.1).max().unwrap_or(0))
        };
        let (first, ways, limit) = run(&machine, ticks);
        if ways > 0 { return Ok(Seen::Same { limit, ways }); }
        for start in starts(&machine) {
            let (_, ways, limit) = run(&Machine { start: vec![start.clone()], later: vec![], blocks: machine.blocks.clone() }, ticks.min(1000));
            if ways > 0 { return Ok(Seen::Other { limit, ways, start }); }
        }
        Ok(Seen::Differs(first))
    }
}

/// What may set it off, one block at a time.
fn starts(machine: &Machine) -> Vec<Trigger> {
    machine.blocks.iter().flat_map(|&(p, block)| match block {
        Block::Piston { .. } => vec![Trigger::Update(p), Trigger::Extend(p)],
        Block::Observer { .. } => vec![Trigger::Fire(p)],
        _ => vec![],
    }).collect()
}

/// The most blocks that a stroke moves until it has repeated itself.
fn most(sim: &mut Sim, machine: &Machine, limit: usize, fate: Fate) -> usize {
    let Fate::Flies { period, from, .. } = fate else { return 0 };
    if sim.start(machine, limit).is_err() { return 0; }
    // A start may push right away.
    let first = sim.strokes().iter().map(|s| s.blocks.len()).max().unwrap_or(0);
    (0..from + period).map(|_| if sim.tick().is_ok() { sim.strokes().iter().map(|s| s.blocks.len()).max().unwrap_or(0) } else { 0 }).max().unwrap_or(0).max(first)
}

/// The lightest known machine that is at least as fast and flies straight ahead in 26.3.
pub fn record(speed: f64) -> Option<Known> {
    all().ok()?.into_iter().filter(|known| known.in26 && known.flat() && known.speed() > speed - 0.005).min_by_key(|known| (known.limit, known.blocks))
}
