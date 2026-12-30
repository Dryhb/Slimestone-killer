//! Minecraft Java 26.3 slimestone, run by the C engine. Time is in game ticks (gt).
use std::collections::HashMap;
use std::fmt::Write;

pub type Pos = [i32; 3];

/// Directions as the game numbers them: down, up, north (-z), south, west (-x), east.
pub const DOWN: u8 = 0;
pub const UP: u8 = 1;
pub const NORTH: u8 = 2;
pub const SOUTH: u8 = 3;
pub const WEST: u8 = 4;
pub const EAST: u8 = 5;
pub const STEP: [Pos; 6] = [[0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0]];
const NAMES: [&str; 6] = ["down", "up", "north", "south", "west", "east"];

pub fn step(p: Pos, d: u8) -> Pos {
    let s = STEP[d as usize];
    [p[0] + s[0], p[1] + s[1], p[2] + s[2]]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Block {
    Sandstone,
    Glass,
    Terracotta(u8),
    Redstone,
    Slime,
    Honey,
    /// Looks this way; its power comes out on the other side.
    Observer { looks: u8, powered: bool },
    Piston { sticky: bool, face: u8, extended: bool },
    Head { sticky: bool, face: u8 },
    /// A block on its way.
    Moving { sticky: bool, face: u8 },
    /// Note block, lamp, trapdoor: as the engine has it.
    Other(u32),
}

impl Block {
    /// The state as the engine packs it (Core_tnt): type (5) | direction (3) | b1 | b2 | b3 | (bit 11 free) | x (9).
    pub fn code(self) -> u32 {
        let pack = |t: u32, d: u8, one: bool, two: bool| t | u32::from(d) << 5 | u32::from(one) << 8 | u32::from(two) << 9;
        match self {
            Block::Sandstone => 1,
            Block::Glass => 2,
            Block::Terracotta(d) => pack(3, d, false, false),
            Block::Redstone => 4,
            Block::Slime => 5,
            Block::Honey => 6,
            Block::Observer { looks, powered } => pack(7, looks, powered, false),
            Block::Piston { sticky, face, extended } => pack(10, face, extended, sticky),
            Block::Head { sticky, face } => pack(11, face, false, sticky),
            Block::Moving { sticky, face } => pack(12, face, false, sticky),
            Block::Other(code) => code,
        }
    }
    pub fn from_code(code: u32) -> Self {
        let (d, one, two) = ((code >> 5 & 7) as u8, code >> 8 & 1 == 1, code >> 9 & 1 == 1);
        match code & 31 {
            1 => Block::Sandstone,
            2 => Block::Glass,
            3 => Block::Terracotta(d),
            4 => Block::Redstone,
            5 => Block::Slime,
            6 => Block::Honey,
            7 => Block::Observer { looks: d, powered: one },
            10 => Block::Piston { sticky: two, face: d, extended: one },
            11 if !one => Block::Head { sticky: two, face: d },
            12 => Block::Moving { sticky: two, face: d },
            _ => Block::Other(code),
        }
    }
}

/// How a machine is started.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trigger {
    /// This block gets one neighbour update. An observer sees something.
    Update(Pos),
    /// This observer fires.
    Fire(Pos),
    /// Somebody places this block (None: breaks what is there).
    Poke(Pos, Option<Block>),
    /// A redstone block that is there for one tick.
    Pulse(Pos),
    /// What is at this place has power from outside for so many ticks. 0: a pulse that is over within the tick.
    Power(Pos, i32),
    /// This piston extends as if it had power, and looks whether it has any a tick later.
    Extend(Pos),
}

impl Trigger {
    /// The same with another place, and what it places turned.
    fn mapped(&self, to: &impl Fn(Pos) -> Pos, block: &impl Fn(Block) -> Block) -> Self {
        match *self {
            Trigger::Update(p) => Trigger::Update(to(p)),
            Trigger::Fire(p) => Trigger::Fire(to(p)),
            Trigger::Pulse(p) => Trigger::Pulse(to(p)),
            Trigger::Poke(p, b) => Trigger::Poke(to(p), b.map(block)),
            Trigger::Power(p, ticks) => Trigger::Power(to(p), ticks),
            Trigger::Extend(p) => Trigger::Extend(to(p)),
        }
    }
}

/// Blocks at rest and what starts them. As text: a line `x y z name key=value ..` per block, as `umcases` reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Machine {
    pub blocks: Vec<(Pos, Block)>,
    pub start: Vec<Trigger>,
    /// What else is done to it, after so many ticks, the first ones first. As text: "at 3 update 1 0 2".
    pub later: Vec<(i32, Trigger)>,
}

fn block_text(b: Block) -> String {
    let bit = u8::from;
    match b {
        Block::Sandstone => "sandstone".into(),
        Block::Glass => "glass".into(),
        Block::Terracotta(d) => format!("cyan_glazed_terracotta facing={}", NAMES[d as usize]),
        Block::Redstone => "redstone_block".into(),
        Block::Slime => "slime_block".into(),
        Block::Honey => "honey_block".into(),
        Block::Observer { looks, powered } => format!("observer facing={} powered={}", NAMES[looks as usize], bit(powered)),
        Block::Piston { sticky, face, extended } => format!("piston sticky={} facing={} extended={}", bit(sticky), NAMES[face as usize], bit(extended)),
        Block::Head { sticky, face } => format!("piston_head sticky={} facing={} short=0", bit(sticky), NAMES[face as usize]),
        Block::Other(c) if c & 31 == 8 => format!("note_block instrument={} note={} powered={}", ["harp", "basedrum", "hat", "bass", "snare"][(c >> 12 & 7).min(4) as usize], c >> 15 & 31, c >> 8 & 1),
        Block::Other(c) if c & 31 == 9 => format!("redstone_lamp lit={}", c >> 8 & 1),
        Block::Other(c) if c & 31 == 13 => format!("iron_trapdoor facing={} half={} open={} powered={}", NAMES[(c >> 5 & 7) as usize], if c >> 9 & 1 == 1 { "top" } else { "bottom" }, c >> 10 & 1, c >> 8 & 1),
        Block::Other(c) if c & 31 == 15 => "sand".into(),
        Block::Other(c) if c & 31 == 16 => format!("anvil facing={}", NAMES[(c >> 5 & 7) as usize]),
        Block::Other(c) if c & 31 == 17 => format!("oak_slab type={}", ["bottom", "top", "double"][(c >> 12 & 3).min(2) as usize]),
        Block::Other(c) if c & 31 == 18 => format!("oak_fence_gate facing={} open={} powered={} in_wall={}", NAMES[(c >> 5 & 7) as usize], c >> 9 & 1, c >> 8 & 1, c >> 10 & 1),
        Block::Other(c) if c & 31 == 19 => {
            let ws = ["none", "low", "tall"];
            let x = c >> 12;
            format!("cobblestone_wall up={} north={} east={} south={} west={}", c >> 8 & 1, ws[(x & 3).min(2) as usize], ws[(x >> 2 & 3).min(2) as usize], ws[(x >> 4 & 3).min(2) as usize], ws[(x >> 6 & 3).min(2) as usize])
        }
        Block::Other(c) if (20..=23).contains(&(c & 31)) => {
            let shapes = ["north_south", "east_west", "ascending_east", "ascending_west", "ascending_north", "ascending_south", "south_east", "south_west", "north_west", "north_east"];
            let sh = shapes[(c >> 12 & 15).min(9) as usize];
            match c & 31 {
                20 => format!("rail shape={sh}"),
                21 => format!("powered_rail shape={sh} powered={}", c >> 8 & 1),
                22 => format!("activator_rail shape={sh} powered={}", c >> 8 & 1),
                _ => format!("detector_rail shape={sh} powered={}", c >> 8 & 1),
            }
        }
        Block::Other(c) if c & 31 == 24 => "tnt".into(),
        Block::Other(c) if c & 31 == 25 => "obsidian".into(),
        Block::Other(c) if c & 31 == 26 => "dead_tube_coral_fan".into(),
        Block::Other(c) if c & 31 == 27 => format!("oak_leaves distance={} persistent={}", c >> 12 & 7, c >> 8 & 1),
        Block::Moving { .. } | Block::Other(_) => unreachable!("only blocks at rest are written"),
    }
}

fn read_block(name: &str, more: &[&str]) -> Result<Option<Block>, String> {
    let get = |key: &str| more.iter().find_map(|m| m.strip_prefix(key)?.strip_prefix('=')).ok_or(format!("{name} without {key}"));
    let dir = || get("facing").and_then(|v| NAMES.iter().position(|n| *n == v).map(|d| d as u8).ok_or(format!("bad direction {v}")));
    let bit = |key: &str| get(key).map(|v| v == "1");
    let number = |key: &str| get(key).and_then(|v| v.parse::<u32>().map_err(|e| e.to_string()));
    Ok(Some(match name {
        "air" => return Ok(None),
        "sandstone" => Block::Sandstone,
        "glass" => Block::Glass,
        "cyan_glazed_terracotta" => Block::Terracotta(dir()?),
        "redstone_block" => Block::Redstone,
        "slime_block" => Block::Slime,
        "honey_block" => Block::Honey,
        "observer" => Block::Observer { looks: dir()?, powered: bit("powered")? },
        "piston" => Block::Piston { sticky: bit("sticky")?, face: dir()?, extended: bit("extended")? },
        "piston_head" => Block::Head { sticky: bit("sticky")?, face: dir()? },
        "note_block" => {
            let i = ["harp", "basedrum", "hat", "bass", "snare"].iter().position(|i| Ok(*i) == get("instrument")).ok_or("bad instrument")? as u32;
            Block::Other(8 | number("powered")? << 8 | i << 12 | number("note")? << 15)
        }
        "redstone_lamp" => Block::Other(9 | number("lit")? << 8),
        "iron_trapdoor" => Block::Other(13 | u32::from(dir()?) << 5 | number("powered")? << 8 | u32::from(get("half")? == "top") << 9 | number("open")? << 10),
        "sand" => Block::Other(15),
        "anvil" => Block::Other(16 | u32::from(dir()?) << 5),
        "oak_slab" => {
            let t = ["bottom", "top", "double"].iter().position(|t| Ok(*t) == get("type")).ok_or("bad slab type")? as u32;
            Block::Other(17 | t << 12)
        }
        "oak_fence_gate" => Block::Other(18 | u32::from(dir()?) << 5 | number("powered")? << 8 | number("open")? << 9 | number("in_wall")? << 10),
        "cobblestone_wall" => {
            let ws = |k: &str| get(k).and_then(|v| ["none", "low", "tall"].iter().position(|s| *s == v).map(|i| i as u32).ok_or(format!("bad wall side {v}")));
            let x = ws("north")? | ws("east")? << 2 | ws("south")? << 4 | ws("west")? << 6;
            Block::Other(19 | number("up")? << 8 | x << 12)
        }
        name @ ("rail" | "powered_rail" | "activator_rail" | "detector_rail") => {
            let shapes = ["north_south", "east_west", "ascending_east", "ascending_west", "ascending_north", "ascending_south", "south_east", "south_west", "north_west", "north_east"];
            let sh = get("shape").and_then(|v| shapes.iter().position(|s| *s == v).map(|i| i as u32).ok_or(format!("bad rail shape {v}")))?;
            let (ty, pw) = match name {
                "rail" => (20, 0),
                "powered_rail" => (21, number("powered")?),
                "activator_rail" => (22, number("powered")?),
                _ => (23, number("powered")?),
            };
            Block::Other(ty | pw << 8 | sh << 12)
        }
        "tnt" => Block::Other(24),
        "obsidian" => Block::Other(25),
        "dead_tube_coral_fan" => Block::Other(26),
        "oak_leaves" => Block::Other(27 | number("persistent")? << 8 | number("distance")? << 12),
        _ => return Err(format!("unknown block {name}")),
    }))
}

impl Machine {
    pub fn read(blocks: &str, start: &str) -> Result<Self, String> {
        let mut out = Machine::default();
        let place = |part: &[&str]| -> Result<Pos, String> {
            let n = |i: usize| part.get(i).and_then(|p| p.parse().ok()).ok_or(format!("bad line: {}", part.join(" ")));
            Ok([n(0)?, n(1)?, n(2)?])
        };
        let block = |part: &[&str]| -> Result<(Pos, Option<Block>), String> { Ok((place(part)?, read_block(part.get(3).ok_or("no block")?, &part[4..])?)) };
        let lines = |text: &str| text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(str::to_owned).collect::<Vec<_>>();
        for line in lines(blocks).iter().chain(&lines(start)) {
            let part: Vec<&str> = line.split_ascii_whitespace().collect();
            let bad = || format!("bad line: {line}");
            let (at, part) = if part[0] == "at" { (part.get(1).and_then(|n| n.parse().ok()).ok_or_else(bad)?, part.get(2..).filter(|p| !p.is_empty()).ok_or_else(bad)?) } else { (0, &part[..]) };
            let mut add = |t: Trigger| if at > 0 { out.later.push((at, t)) } else { out.start.push(t) };
            match part[0] {
                "update" => add(Trigger::Update(place(&part[1..])?)),
                "fire" => add(Trigger::Fire(place(&part[1..])?)),
                "pulse" => add(Trigger::Pulse(place(&part[1..])?)),
                "extend" => add(Trigger::Extend(place(&part[1..])?)),
                "power" => add(Trigger::Power(place(&part[1..])?, part.get(4).and_then(|n| n.parse().ok()).ok_or_else(bad)?)),
                "poke" => { let (p, b) = block(&part[1..])?; add(Trigger::Poke(p, b)); }
                "noauto" => {}
                _ => if let (p, Some(b)) = block(&part)? { out.blocks.push((p, b)); },
            }
        }
        out.later.sort_by_key(|one| one.0);
        Ok(out)
    }
    /// One file with both: the triggers are the lines that start with a word.
    pub fn load(path: &str) -> Result<Self, String> {
        let text = |p: &str| std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"));
        if std::path::Path::new(path).is_dir() { return Self::read(&text(&format!("{path}/start.txt"))?, &text(&format!("{path}/trigger.txt"))?); }
        Self::read(&text(path)?, "")
    }
    pub fn write(&self) -> String {
        let mut out = String::new();
        for (p, b) in &self.blocks { writeln!(out, "{} {} {} {}", p[0], p[1], p[2], block_text(*b)).unwrap(); }
        let all = self.start.iter().map(|t| (0, t)).chain(self.later.iter().map(|(at, t)| (*at, t)));
        for (at, t) in all {
            if at > 0 { write!(out, "at {at} ").unwrap(); }
            let line = match t {
                Trigger::Power(p, ticks) => format!("power {} {} {} {ticks}", p[0], p[1], p[2]),
                Trigger::Extend(p) => format!("extend {} {} {}", p[0], p[1], p[2]),
                Trigger::Update(p) => format!("update {} {} {}", p[0], p[1], p[2]),
                Trigger::Fire(p) => format!("fire {} {} {}", p[0], p[1], p[2]),
                Trigger::Pulse(p) => format!("pulse {} {} {}", p[0], p[1], p[2]),
                Trigger::Poke(p, b) => format!("poke {} {} {} {}", p[0], p[1], p[2], b.map_or("air".into(), block_text)),
            };
            writeln!(out, "{line}").unwrap();
        }
        out
    }
    /// The same somewhere else. The game gives some orders by the place, so it may do other things there.
    #[must_use]
    pub fn moved(&self, by: Pos) -> Self {
        let to = |p: Pos| [p[0] + by[0], p[1] + by[1], p[2] + by[2]];
        self.mapped(to, |d| d)
    }
    /// So many quarter turns around the vertical axis, x to z, after swapping east and west if `mirror`. Updates go around in a fixed order,
    /// so in Java a machine may fly one way and not the other.
    #[must_use]
    pub fn turned(&self, turns: usize, mirror: bool) -> Self {
        let first = if mirror { self.mapped(|p| [-p[0], p[1], p[2]], |d| match d { WEST => EAST, EAST => WEST, d => d }) } else { self.clone() };
        (0..turns % 4).fold(first, |m, _| m.mapped(|p| [-p[2], p[1], p[0]], |d| match d { EAST => SOUTH, SOUTH => WEST, WEST => NORTH, NORTH => EAST, d => d }))
    }
    /// With other places and directions.
    #[must_use]
    pub fn mapped(&self, to: impl Fn(Pos) -> Pos, turn: impl Fn(u8) -> u8) -> Self {
        let block = |b: Block| match b {
            Block::Terracotta(d) => Block::Terracotta(turn(d)),
            Block::Observer { looks, powered } => Block::Observer { looks: turn(looks), powered },
            Block::Piston { sticky, face, extended } => Block::Piston { sticky, face: turn(face), extended },
            Block::Head { sticky, face } => Block::Head { sticky, face: turn(face) },
            other => other,
        };
        Machine {
            blocks: self.blocks.iter().map(|&(p, b)| (to(p), block(b))).collect(),
            start: self.start.iter().map(|t| t.mapped(&to, &block)).collect(),
            later: self.later.iter().map(|(at, t)| (*at, t.mapped(&to, &block))).collect(),
        }
    }
}

#[repr(C)]
struct Raw {
    _private: [u8; 0],
}
extern "C" {
    fn js_new() -> *mut Raw;
    fn js_free(j: *mut Raw);
    fn js_reset(j: *mut Raw, x: i32, y: i32, z: i32, limit: i32);
    fn js_put(j: *mut Raw, x: i32, y: i32, z: i32, bs: u32) -> i32;
    fn js_set(j: *mut Raw, x: i32, y: i32, z: i32, bs: u32) -> i32;
    fn js_update(j: *mut Raw, x: i32, y: i32, z: i32) -> i32;
    fn js_fire(j: *mut Raw, x: i32, y: i32, z: i32) -> i32;
    fn js_power(j: *mut Raw, x: i32, y: i32, z: i32, kind: i32) -> i32;
    fn js_extend(j: *mut Raw, x: i32, y: i32, z: i32) -> i32;
    fn js_check(j: *mut Raw, x: i32, y: i32, z: i32) -> i32;
    fn js_tick(j: *mut Raw) -> i32;
    fn js_quiet(j: *mut Raw) -> i32;
    fn js_cells(j: *mut Raw, out: *mut i32, cap: i32) -> i32;
    fn js_ticks(j: *mut Raw, out: *mut i32, cap: i32) -> i32;
    fn js_moves(j: *mut Raw, out: *mut i32, cap: i32) -> i32;
    fn js_events(j: *mut Raw, out: *mut i32, cap: i32) -> i32;
    fn js_entities(j: *mut Raw, lx: i32, ly: i32, lz: i32, out: *mut i32, cap: i32) -> i32;
    fn js_put_moving(j: *mut Raw, x: i32, y: i32, z: i32, bs: u32, moved: u32, how: i32) -> i32;
    fn js_put_tick(j: *mut Raw, x: i32, y: i32, z: i32, delay: i32) -> i32;
    fn js_put_event(j: *mut Raw, x: i32, y: i32, z: i32, kind: i32, b0: i32, b1: i32) -> i32;
}

/// Why the engine gave up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// Something that the engine does not know.
    Unknown,
    /// Too large for its box.
    Large,
}
impl std::fmt::Display for Stop {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self { Stop::Unknown => "the engine does not know what happens then", Stop::Large => "too large for the engine" })
    }
}

/// A block in the world. One that is on its way: what it is, and how far (0 to 2 halves), which way, whether pushed, and whether it is the piston itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cell {
    pub at: Pos,
    pub block: Block,
    pub moving: Option<Going>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Going {
    pub block: Block,
    pub progress: u8,
    pub direction: u8,
    pub extending: bool,
    pub source: bool,
}

/// A piston pushed or pulled these blocks (the places before the move).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stroke {
    pub piston: Pos,
    pub face: u8,
    pub extends: bool,
    pub blocks: Vec<Pos>,
}

/// A block event that waits for the next tick: where, for which block, and its two numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    pub at: Pos,
    pub block: u8,
    pub data: [u8; 2],
}

/// A world.
pub struct Sim {
    raw: *mut Raw,
    buffer: Vec<i32>,
    /// What is still to be done to it from outside, and after how many ticks: the last one first.
    plan: Vec<(i32, Act)>,
    now: i32,
}
/// Something that is done to a world between two ticks.
#[derive(Clone, Debug)]
enum Act {
    Does(Trigger),
    Unpower(Pos),
    Check(Pos),
}
// SAFETY: the C side keeps everything in the struct behind the pointer (and one thread-local buffer that is only used within a call).
unsafe impl Send for Sim {}
impl Drop for Sim {
    fn drop(&mut self) {
        // SAFETY: it came from js_new and is freed once.
        unsafe { js_free(self.raw) }
    }
}
impl Default for Sim {
    fn default() -> Self { Self::new() }
}

fn done(code: i32) -> Result<(), Stop> {
    match code { 0 => Ok(()), 253 => Err(Stop::Unknown), _ => Err(Stop::Large) }
}

impl Sim {
    pub fn new() -> Self {
        // SAFETY: no conditions.
        let raw = unsafe { js_new() };
        assert!(!raw.is_null(), "no memory for the engine");
        Sim { raw, buffer: vec![0; 1 << 16], plan: vec![], now: 0 }
    }
    /// Puts a machine in an empty world and pulls its trigger.
    pub fn start(&mut self, machine: &Machine, limit: usize) -> Result<(), Stop> {
        self.place(machine.blocks.iter().map(|b| (b.0, b.1.code())), limit)?;
        self.plan = machine.start.iter().map(|t| (0, t)).chain(machine.later.iter().map(|(at, t)| (*at, t))).map(|(at, t)| (at, Act::Does(t.clone()))).collect();
        self.plan.sort_by_key(|one| one.0);
        self.plan.reverse();
        self.act()
    }
    /// Does all that is due now.
    fn act(&mut self) -> Result<(), Stop> {
        // SAFETY: `raw` is a live world, here and below.
        let raw = self.raw;
        while let Some((_, act)) = self.plan.pop_if(|one| one.0 <= self.now) {
            let mut more = None;
            done(match act {
                Act::Does(Trigger::Update([x, y, z])) => unsafe { js_update(raw, x, y, z) },
                Act::Does(Trigger::Fire([x, y, z])) => unsafe { js_fire(raw, x, y, z) },
                Act::Does(Trigger::Poke([x, y, z], b)) => unsafe { js_set(raw, x, y, z, b.map_or(0, Block::code)) },
                Act::Does(Trigger::Pulse(p @ [x, y, z])) => { more = Some((1, Act::Does(Trigger::Poke(p, None)))); unsafe { js_set(raw, x, y, z, Block::Redstone.code()) } }
                Act::Does(Trigger::Power(p @ [x, y, z], ticks)) => { more = (ticks > 0).then_some((ticks, Act::Unpower(p))); unsafe { js_power(raw, x, y, z, if ticks > 0 { 1 } else { 3 }) } }
                Act::Does(Trigger::Extend(p @ [x, y, z])) => { more = Some((1, Act::Check(p))); unsafe { js_extend(raw, x, y, z) } }
                Act::Unpower([x, y, z]) => unsafe { js_power(raw, x, y, z, 2) },
                Act::Check([x, y, z]) => unsafe { js_check(raw, x, y, z) },
            })?;
            if let Some((ticks, act)) = more {
                // After what else is due then.
                let (at, place) = (self.now + ticks, self.plan.partition_point(|one| one.0 > self.now + ticks));
                self.plan.insert(place, (at, act));
            }
        }
        Ok(())
    }
    /// Is something still to be done to it from outside?
    pub fn starting(&self) -> bool {
        !self.plan.is_empty()
    }
    pub fn place(&mut self, blocks: impl Iterator<Item = (Pos, u32)> + Clone, limit: usize) -> Result<(), Stop> {
        let mid = |a: usize| { let of = blocks.clone().map(|b| b.0[a]); (of.clone().min().unwrap_or(0) + of.max().unwrap_or(0)).div_euclid(2) };
        unsafe { js_reset(self.raw, mid(0), mid(1), mid(2), limit as i32) };
        (self.plan, self.now) = (vec![], 0);
        for ([x, y, z], code) in blocks { done(unsafe { js_put(self.raw, x, y, z, code) })?; }
        Ok(())
    }
    /// Somebody places a block between two ticks (None: breaks what is there).
    pub fn set(&mut self, [x, y, z]: Pos, block: Option<Block>) -> Result<(), Stop> {
        done(unsafe { js_set(self.raw, x, y, z, block.map_or(0, Block::code)) })
    }
    pub fn tick(&mut self) -> Result<(), Stop> {
        done(unsafe { js_tick(self.raw) })?;
        self.now += 1;
        self.act()
    }
    pub fn quiet(&self) -> bool {
        self.plan.is_empty() && unsafe { js_quiet(self.raw) != 0 }
    }
    fn fill(&mut self, get: unsafe extern "C" fn(*mut Raw, *mut i32, i32) -> i32, width: usize) -> &[i32] {
        loop {
            let n = unsafe { get(self.raw, self.buffer.as_mut_ptr(), (self.buffer.len() / width) as i32) };
            if n >= 0 { return &self.buffer[..n as usize * width]; }
            let more = 2 * self.buffer.len();
            self.buffer.resize(more, 0);
        }
    }
    pub fn cells(&mut self) -> Vec<Cell> {
        self.fill(js_cells, 6).chunks_exact(6).map(|c| Cell {
            at: [c[0], c[1], c[2]],
            block: Block::from_code(c[3] as u32),
            moving: (c[5] >= 0).then(|| Going { block: Block::from_code(c[4] as u32), progress: (c[5] & 15) as u8, direction: (c[5] >> 4 & 15) as u8, extending: c[5] >> 8 & 1 == 1, source: c[5] >> 9 & 1 == 1 }),
        }).collect()
    }
    /// Scheduled ticks in their order: where, and in how many ticks.
    pub fn ticks(&mut self) -> Vec<(Pos, i32)> {
        self.fill(js_ticks, 5).chunks_exact(5).map(|c| ([c[0], c[1], c[2]], c[4])).collect()
    }
    /// Block events that wait, in their order. A block that lands can leave some at the end of a tick.
    pub fn events(&mut self) -> Vec<Event> {
        self.fill(js_events, 6).chunks_exact(6).map(|c| Event { at: [c[0], c[1], c[2]], block: c[3] as u8, data: [c[4] as u8, c[5] as u8] }).collect()
    }
    /// Exact snapshot of live entities relative to `low` (for repeat detection).
    pub fn entities(&mut self, low: Pos) -> Vec<[i32; 18]> {
        loop {
            let n = unsafe { js_entities(self.raw, low[0], low[1], low[2], self.buffer.as_mut_ptr(), (self.buffer.len() / 18) as i32) };
            if n >= 0 {
                return self.buffer[..n as usize * 18].chunks_exact(18).map(|c| c.try_into().unwrap()).collect();
            }
            let more = 2 * self.buffer.len();
            self.buffer.resize(more, 0);
        }
    }
    /// The world that `cells` and `ticks` gave, between the same two ticks. Moving blocks tick in the order in which they come in `cells`.
    /// Events that waited have to be given back with `push_event`.
    pub fn restore(&mut self, cells: &[Cell], ticks: &[(Pos, i32)], limit: usize) -> Result<(), Stop> {
        let rest = cells.iter().filter(|c| c.moving.is_none()).map(|c| (c.at, c.block.code()));
        // The box goes to the middle of everything.
        let mid = |a: usize| { let of = cells.iter().map(|c| c.at[a]); (of.clone().min().unwrap_or(0) + of.max().unwrap_or(0)).div_euclid(2) };
        // SAFETY: `raw` is a live world, here and below.
        unsafe { js_reset(self.raw, mid(0), mid(1), mid(2), limit as i32) };
        (self.plan, self.now) = (vec![], 0);
        for ([x, y, z], code) in rest { done(unsafe { js_put(self.raw, x, y, z, code) })?; }
        for (c, g) in cells.iter().filter_map(|c| Some((c, c.moving?))) {
            let [x, y, z] = c.at;
            let how = i32::from(g.progress) | i32::from(g.direction) << 4 | i32::from(g.extending) << 8 | i32::from(g.source) << 9;
            done(unsafe { js_put_moving(self.raw, x, y, z, c.block.code(), g.block.code(), how) })?;
        }
        for &([x, y, z], delay) in ticks { done(unsafe { js_put_tick(self.raw, x, y, z, delay) })?; }
        Ok(())
    }
    pub fn push_event(&mut self, event: Event) -> Result<(), Stop> {
        let [x, y, z] = event.at;
        done(unsafe { js_put_event(self.raw, x, y, z, event.block.into(), event.data[0].into(), event.data[1].into()) })
    }
    /// One neighbour update for this block, between two ticks. A piston then queues what its power says.
    pub fn update(&mut self, [x, y, z]: Pos) -> Result<(), Stop> {
        done(unsafe { js_update(self.raw, x, y, z) })
    }
    /// What pistons moved in the last tick, in order. Also strokes that moved nothing.
    pub fn strokes(&mut self) -> Vec<Stroke> {
        let (list, mut out, mut i) = (self.fill(js_moves, 1), vec![], 0);
        while i < list.len() {
            let (m, k) = (&list[i..], list[i + 5] as usize);
            out.push(Stroke { piston: [m[0], m[1], m[2]], face: m[3] as u8, extends: m[4] != 0, blocks: m[6..6 + 3 * k].chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect() });
            i += 6 + 3 * k;
        }
        out
    }
}

/// What became of a machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// From tick `from` on the same every `period` ticks, that much further.
    Flies { period: i32, by: Pos, from: i32 },
    /// The same every so many ticks, at the same place.
    Loops { period: i32 },
    Stops { at: i32 },
    /// None of these for as long as it was watched.
    Unclear,
    Gone(Stop),
}

/// Runs a machine until it repeats itself. `twice`: it has to do so for that many more periods, as the place may matter.
pub fn fate(sim: &mut Sim, machine: &Machine, limit: usize, ticks: i32, more: i32) -> Fate {
    if let Err(stop) = sim.start(machine, limit) { return Fate::Gone(stop); }
    type Look = (Vec<(Pos, Block, Option<Going>)>, Vec<(Pos, i32)>, Vec<[i32; 18]>);
    let look = |sim: &mut Sim| -> (Pos, Look) {
        let (mut cells, ticks) = (sim.cells(), sim.ticks());
        let low = [0, 1, 2].map(|a| cells.iter().map(|c| c.at[a]).min().unwrap_or(0));
        let from = |p: Pos| [p[0] - low[0], p[1] - low[1], p[2] - low[2]];
        cells.sort_unstable();
        let ents = sim.entities(low);
        // The order in which moving blocks tick is not looked at: after some cycles more it would show.
        (low, (cells.iter().map(|c| (from(c.at), c.block, c.moving)).collect(), ticks.into_iter().map(|t| (from(t.0), t.1)).collect(), ents))
    };
    let mut seen: HashMap<Look, (i32, Pos)> = HashMap::new();
    for t in 1..=ticks {
        if let Err(stop) = sim.tick() { return Fate::Gone(stop); }
        if sim.quiet() { return Fate::Stops { at: t }; }
        // Events that a landing block left behind are part of the state too: it is not looked at then.
        if sim.starting() || !sim.events().is_empty() { continue; }
        let (at, now) = look(sim);
        if let Some(&(from, was)) = seen.get(&now) {
            let (period, by) = (t - from, [at[0] - was[0], at[1] - was[1], at[2] - was[2]]);
            for k in 1..=more {
                for _ in 0..period { if let Err(stop) = sim.tick() { return Fate::Gone(stop); } }
                let (there, then) = look(sim);
                if then != now || [0, 1, 2].iter().any(|&a| there[a] != at[a] + k * by[a]) { return Fate::Unclear; }
            }
            return if by == [0; 3] { Fate::Loops { period } } else { Fate::Flies { period, by, from } };
        }
        seen.insert(now, (t, at));
    }
    Fate::Unclear
}
