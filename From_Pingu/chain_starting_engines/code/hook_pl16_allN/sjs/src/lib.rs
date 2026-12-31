pub mod csp;
pub mod edit;
pub mod hyb;
pub mod join;
pub mod norm;
pub use jsim::{Block, Event, Machine, Pos, Sim};
use std::collections::HashMap;
/// One class: the same block of every layer.
#[derive(Clone, Copy, Debug)]
pub struct Class { pub kind: [u8; 2], pub at: Pos, pub short: i32, pub honey: bool }
#[derive(Clone, Debug)]
pub struct Chain { pub side: i32, pub classes: Vec<Class>, pub kicks: Vec<(usize, i32)> }
pub const DIR: &str = "/home/dryhb/Documents/MC/AI/Slimestone-killer/From_Pingu/chain_starting_engines/code/hook_pl17/";
impl Class {
    pub fn z(&self, j: i32) -> i32 { // steps before j: 2 each, 1 after index = short (mod 5)
        let shorts = |j: i32| (j - self.short + 4).div_euclid(5) - (4 - self.short).div_euclid(5);
        self.at[2] - 2 * j + shorts(j)
    }
    pub fn pos(&self, side: i32, j: i32) -> Pos { [self.at[0] + j, self.at[1] + side * j, self.z(j)] }
    pub fn block(&self, j: i32, swap: bool) -> Block {
        match &self.kind { b"Gg" => if (j.rem_euclid(2) == 0) == (self.honey != swap) { Block::Honey } else { Block::Slime }, b"Rr" => Block::Redstone, b"Tt" => Block::Terracotta(2),
            [k, d] => Block::Piston { sticky: *k == b'S', face: if *d == b'b' { 2 } else { 3 }, extended: false } }
    }
    pub fn name(&self) -> String { String::from_utf8(self.kind.to_vec()).unwrap() }
}
impl Chain {
    pub fn load(n: &str) -> Chain {
        let t = std::fs::read_to_string(format!("{DIR}join/A/m{n}.txt")).unwrap(); let mut l = t.lines();
        let side = l.next().unwrap()[5..].trim().parse().unwrap();
        let classes: Vec<Class> = l.map(|l| { let w: Vec<&str> = l.split(' ').collect(); let k = match w[0] { "G" => *b"Gg", "R" => *b"Rr", "T" => *b"Tt", k => k.as_bytes().try_into().unwrap() };
            let n = |i: usize| w[i].parse::<i32>().unwrap(); Class { kind: k, at: [n(1), n(2), n(3)], short: n(4), honey: w[5] == "h" } }).collect();
        let mut c = Chain { side, classes, kicks: vec![] };
        // The kick files are 2 up and 2 along.
        for p in std::fs::read_to_string(format!("{DIR}chains/chain_{n}.kicks")).unwrap().split_whitespace() {
            let v: Vec<i32> = p.split(',').map(|x| x.parse().unwrap()).collect(); let p = [v[0], v[1] - 2, v[2] - 2];
            let (k, j) = (0..c.classes.len()).filter(|&k| !matches!(&c.classes[k].kind, b"Gg" | b"Rr")).find_map(|k| { let j = p[0] - c.classes[k].at[0]; (c.classes[k].pos(side, j) == p).then_some((k, j)) }).expect("kick");
            let e = (k, j.rem_euclid(5)); if !c.kicks.contains(&e) { c.kicks.push(e); }
        }
        c
    }
    pub fn glue_short(&self) -> i32 { self.classes.iter().find(|c| c.kind == *b"Gg").unwrap().short }
}
/// A block with where it comes from.
#[derive(Clone, Copy, Debug)]
pub struct Part { pub at: Pos, pub block: Block, pub class: usize, pub j: i32 }
pub fn codes() -> [u8; 2] { [false, true].map(|sticky| { let mut s = Sim::new(); s.start(&Machine { blocks: vec![([0, 0, 0], Block::Piston { sticky, face: 5, extended: false }), ([-1, 0, 0], Block::Redstone)], ..Machine::default() }, 12).unwrap(); s.update([0, 0, 0]).unwrap(); s.events()[0].block }) }
pub struct Hit { pub t: i32, pub piston: usize, pub out: bool, pub ids: Vec<usize> }
/// Runs parts with these kicks; every stroke with block numbers.
pub fn run(sim: &mut Sim, codes: [u8; 2], blocks: &[(Pos, Block)], kicks: &[Pos], limit: usize, ticks: i32) -> (Vec<Hit>, Option<i32>) {
    let m = Machine { blocks: blocks.to_vec(), ..Machine::default() };
    if sim.start(&m, limit).is_err() { return (vec![], Some(-1)); }
    let mut at: HashMap<Pos, usize> = blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    for p in kicks { if let Some(&i) = at.get(p) { if let Block::Piston { sticky, face, .. } = blocks[i].1 { let _ = sim.push_event(Event { at: *p, block: codes[sticky as usize], data: [0, face] }); } } }
    let (mut hits, mut last) = (vec![], 0);
    for t in 0..ticks {
        if t > last + 18 { return (hits, None); }
        if sim.tick().is_err() { return (hits, Some(t)); }
        for s in sim.strokes() {
            if s.blocks.is_empty() { continue; } last = t;
            let way = if s.extends { s.face } else { s.face ^ 1 }; let f = at.get(&s.piston).copied().unwrap_or(usize::MAX);
            let ids: Vec<(Pos, usize)> = s.blocks.iter().filter_map(|p| at.remove(p).map(|i| (jsim::step(*p, way), i))).collect();
            for &(p, i) in &ids { at.insert(p, i); }
            hits.push(Hit { t, piston: f, out: s.extends, ids: ids.into_iter().map(|x| x.1).collect() });
        }
    }
    (hits, None)
}
