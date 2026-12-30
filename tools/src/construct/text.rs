//! A layout as text, with its timing: what a machine of blocks at rest does not say. A line of words for each segment, block, piston and each of its roles.
use super::bits::Bits;
use super::layout::{Cell, Kind, Layout, Updater};
use super::physics::{Joint, Piston, Role, Shot, Track, World};
use std::fmt::Write;

fn list(bits: &Bits) -> String {
    let all: Vec<String> = bits.iter().map(|t| t.to_string()).collect();
    if all.is_empty() { "-".into() } else { all.join(",") }
}

impl Layout {
    pub fn write(&self) -> String {
        let mut out = String::new();
        let world = &self.world;
        for (segment, slime) in world.segments.iter().zip(&world.slime) {
            let moves: String = (0..world.c).map(|t| if segment.back.has(t as usize) { '-' } else if segment.goes(t) { '1' } else { '0' }).collect();
            writeln!(out, "word {moves} {}", if *slime { "slime" } else { "honey" }).unwrap();
        }
        for j in &world.together {
            writeln!(out, "joint {} {} {} {}", j.of, j.with, j.tick, j.blocks.map_or("-".into(), |n| n.to_string())).unwrap();
        }
        for c in &self.cells {
            let kind = match c.kind { Kind::Observer(d) => format!("Observer:{d}"), Kind::Idle(d, sticky) => format!("Idle:{}", d + if sticky { 6 } else { 0 }), kind => format!("{kind:?}") };
            writeln!(out, "cell {} {kind} {} {} {}", c.segment, c.lane.0, c.lane.1, c.x).unwrap();
        }
        for (q, &((y, z), x)) in world.pistons.iter().zip(&self.pistons) {
            writeln!(out, "piston {} {} {} {} {y} {z} {x}", q.victim, if q.leaves { 2 } else { u8::from(q.sticky) }, q.face, q.column).unwrap();
            for r in &q.roles {
                let shots: Vec<String> = r.shots.iter().map(|s| format!("{}:{}", s.fire, s.hold)).collect();
                writeln!(out, "role {} {} {} {} {}", shots.join(","), r.x, list(&r.track.moves), list(&r.wait), list(&r.shoves)).unwrap();
            }
        }
        for u in &self.updaters {
            writeln!(out, "updater {} {} {} {} {} {}", u.of, u.face, u8::from(u.sticky), u.lane.0, u.lane.1, u.x).unwrap();
            if let Some(r) = &u.role {
                let shots: Vec<String> = r.shots.iter().map(|s| format!("{}:{}", s.fire, s.hold)).collect();
                writeln!(out, "urole {} {} {} {} {}", shots.join(","), r.x, list(&r.track.moves), list(&r.wait), list(&r.shoves)).unwrap();
            }
        }
        out
    }

    pub fn read(text: &str) -> Result<Self, String> {
        let mut layout = Layout { world: World::new(0, vec![]), cells: vec![], pistons: vec![], updaters: vec![], counted: None };
        for line in text.lines().filter(|line| !line.trim().is_empty()) {
            let bad = || format!("what is this: {line}");
            let number = |word: &str| word.parse::<i32>().map_err(|_| bad());
            let count = |word: &str| word.parse::<usize>().map_err(|_| bad());
            let list = |word: &str| word.split(',').filter(|w| *w != "-").map(count).collect::<Result<Bits, _>>();
            let (c, count_of) = (layout.world.c, layout.world.segments.len());
            let segment = |word: &str| count(word).and_then(|s| if s < count_of { Ok(s) } else { Err(bad()) });
            match line.split_whitespace().collect::<Vec<_>>()[..] {
                ["word", moves, material] if c == 0 || moves.len() == c as usize => {
                    layout.world.c = moves.len() as i32;
                    let back: Bits = moves.bytes().enumerate().filter(|b| b.1 == b'-').map(|b| b.0).collect();
                    let all: Bits = moves.bytes().enumerate().filter(|b| b.1 == b'1' || b.1 == b'-').map(|b| b.0).collect();
                    layout.world.segments.push(Track::with_back(moves.len() as i32, all, back));
                    layout.world.slime.push(material == "slime");
                }
                ["joint", of, with, tick, blocks] => {
                    let blocks = if blocks == "-" { None } else { Some(count(blocks)?) };
                    layout.world.together.push(Joint { of: segment(of)?, with: segment(with)?, tick: count(tick)?, blocks });
                }
                ["cell", of, kind, y, z, x] => {
                    let kind = match kind {
                        "Glue" => Kind::Glue,
                        "Redstone" => Kind::Redstone,
                        "Stone" => Kind::Stone,
                        "Lamp" => Kind::Lamp,
                        "NoteBlock" => Kind::NoteBlock,
                        "Trapdoor" => Kind::Trapdoor,
                        "Glass" => Kind::Glass,
                        "Terracotta" => Kind::Terracotta,
                        _ if kind.starts_with("Idle:") => {
                            let n: u8 = kind[5..].parse().ok().filter(|n| *n < 12).ok_or_else(bad)?;
                            Kind::Idle(n % 6, n > 5)
                        }
                        _ => Kind::Observer(kind.strip_prefix("Observer:").and_then(|d| d.parse().ok()).filter(|d| *d < 6).ok_or_else(bad)?),
                    };
                    layout.cells.push(Cell { segment: segment(of)?, kind, lane: (number(y)?, number(z)?), x: number(x)? });
                }
                ["piston", victim, sticky, face, column, y, z, x] => {
                    layout.pistons.push(((number(y)?, number(z)?), number(x)?));
                    layout.world.pistons.push(Piston { sticky: sticky == "1", leaves: sticky == "2", face: number(face)?, victim: segment(victim)?, column: count(column)?, roles: vec![] });
                }
                ["role", shots, x, moves, wait, shoves] => {
                    let shot = |text: &str| {
                        let (fire, hold) = text.split_once(':').ok_or_else(bad)?;
                        Ok::<_, String>(Shot { fire: number(fire)?, hold: number(hold)? })
                    };
                    let role = Role { track: Track::new(c, list(moves)?), shots: shots.split(',').map(shot).collect::<Result<_, _>>()?, x: number(x)?, carry: vec![], wait: list(wait)?, shoves: list(shoves)? };
                    layout.world.pistons.last_mut().ok_or_else(bad)?.roles.push(role);
                }
                ["updater", of, face, sticky, y, z, x] => {
                    let face = face.parse().ok().filter(|d| *d < 6).ok_or_else(bad)?;
                    layout.updaters.push(Updater { of: count(of)?, face, sticky: sticky == "1", lane: (number(y)?, number(z)?), x: number(x)?, role: None });
                }
                ["urole", shots, x, moves, wait, shoves] => {
                    let shot = |text: &str| {
                        let (fire, hold) = text.split_once(':').ok_or_else(bad)?;
                        Ok::<_, String>(Shot { fire: number(fire)?, hold: number(hold)? })
                    };
                    let shots = if shots == "-" { vec![] } else { shots.split(',').map(shot).collect::<Result<_, _>>()? };
                    let role = Role { track: Track::new(c, list(moves)?), shots, x: number(x)?, carry: vec![], wait: list(wait)?, shoves: list(shoves)? };
                    layout.updaters.last_mut().ok_or_else(bad)?.role = Some(role);
                }
                _ => return Err(bad()),
            }
        }
        if layout.world.segments.is_empty() || layout.world.pistons.iter().any(|q| q.roles.is_empty()) || layout.updaters.iter().any(|u| u.of >= layout.pistons.len()) {
            return Err("this layout is not whole".into());
        }
        layout.relays();
        layout.carriers();
        Ok(layout)
    }
}
