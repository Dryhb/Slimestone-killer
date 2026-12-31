#![allow(dead_code)]
pub use jsim::{self, Block, Event, Machine, Pos, Sim};
use std::collections::{HashMap, HashSet};

pub const ENGINES_DIR: &str = "/home/dryhb/Documents/MC/AI/Slimestone-killer/From_Pingu/Chains_work_code/chains_joined_restart/join/A/hook";
pub const CHAINS_DIR: &str = "/home/dryhb/Documents/MC/AI/Slimestone-killer/From_Pingu/chain_starting_engines/adapted_chains";

#[derive(Clone, Copy)]
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn n(&mut self, m: usize) -> usize {
        (self.next() >> 11) as usize % m
    }
}

pub fn add(a: Pos, b: Pos) -> Pos {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: Pos, b: Pos) -> Pos {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn is_glue(b: Block) -> bool {
    matches!(b, Block::Slime | Block::Honey)
}
pub fn made(mv: &[bool; 5], q: usize) -> i32 {
    (0..q).filter(|&i| mv[i]).count() as i32
}

pub fn block_name(b: Block) -> String {
    match b {
        Block::Honey => "honey_block".into(),
        Block::Slime => "slime_block".into(),
        Block::Redstone => "redstone_block".into(),
        Block::Terracotta(d) => format!(
            "cyan_glazed_terracotta facing={}",
            ["down", "up", "north", "south", "west", "east"][d as usize]
        ),
        Block::Piston { sticky, face, extended } => format!(
            "piston sticky={} facing={} extended={}",
            sticky as u8,
            ["down", "up", "north", "south", "west", "east"][face as usize],
            extended as u8
        ),
        Block::Glass => "glass".into(),
        _ => "glass".into(),
    }
}

pub fn parse_block(k: &str) -> Block {
    let k = k.replace('|', " ");
    if k.starts_with("slime") {
        Block::Slime
    } else if k.starts_with("honey") {
        Block::Honey
    } else if k.starts_with("redstone") {
        Block::Redstone
    } else if k.starts_with("cyan") {
        let face = ["down", "up", "north", "south", "west", "east"]
            .iter()
            .position(|f| k.contains(&format!("facing={f}")))
            .unwrap_or(2) as u8;
        Block::Terracotta(face)
    } else if k.starts_with("glass") {
        Block::Glass
    } else if k.starts_with("piston") {
        let sticky = k.contains("sticky=1");
        let face = ["down", "up", "north", "south", "west", "east"]
            .iter()
            .position(|f| k.contains(&format!("facing={f}")))
            .unwrap_or(2) as u8;
        Block::Piston { sticky, face, extended: false }
    } else {
        panic!("unknown block: {k}");
    }
}

pub fn piston_codes() -> [u8; 2] {
    static CODES: std::sync::OnceLock<[u8; 2]> = std::sync::OnceLock::new();
    *CODES.get_or_init(|| {
        [false, true].map(|sticky| {
            let mut s = Sim::new();
            s.start(
                &Machine {
                    blocks: vec![
                        ([0, 0, 0], Block::Piston { sticky, face: 5, extended: false }),
                        ([-1, 0, 0], Block::Redstone),
                    ],
                    ..Machine::default()
                },
                12,
            )
            .unwrap();
            s.update([0, 0, 0]).unwrap();
            s.events()[0].block
        })
    })
}

pub fn env_usize(name: &str, def: usize) -> usize {
    std::env::var(name).ok().and_then(|x| x.parse().ok()).unwrap_or(def)
}
pub fn env_i32(name: &str, def: i32) -> i32 {
    std::env::var(name).ok().and_then(|x| x.parse().ok()).unwrap_or(def)
}
pub fn env_str(name: &str, def: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| def.to_string())
}

#[derive(Clone, Debug)]
pub struct Eb {
    pub at: Pos,
    pub block: Block,
    pub mv: [bool; 5],
    pub tag: String,
    pub kick: usize,
}

pub fn load_engine(name: &str) -> Vec<Eb> {
    let path = format!("{ENGINES_DIR}/eng_{name}.txt");
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read {path}: {e}"))
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let w: Vec<&str> = l.split_whitespace().collect();
            let n = |i: usize| w[i].parse::<i32>().unwrap();
            let m: Vec<bool> = w[4].bytes().map(|b| b == b'1').collect();
            Eb {
                at: [n(0), n(1), n(2)],
                block: parse_block(w[3]),
                mv: [m[0], m[1], m[2], m[3], m[4]],
                tag: w[5].into(),
                kick: w[6].parse().unwrap(),
            }
        })
        .collect()
}

pub fn engine_segments(eng: &[Eb]) -> Vec<(String, usize, [bool; 5])> {
    let mut segs: Vec<(String, usize, [bool; 5])> = Vec::new();
    for e in eng {
        if e.tag.starts_with('c') && !segs.iter().any(|s| s.0 == e.tag) {
            let r = e.mv.iter().position(|&m| !m).unwrap();
            segs.push((e.tag.clone(), r, e.mv));
        }
    }
    segs.sort_by(|a, b| a.0.cmp(&b.0));
    segs
}

/// Rotate an engine's phase so a segment with rest `old_r` has rest `new_r`.
/// Actually we just shift the chain's starting layer!
/// Helper: kick list sorted by kick number.
pub fn engine_kicks(eng: &[Eb], off: Pos) -> Vec<Pos> {
    let mut v: Vec<(usize, Pos)> = eng
        .iter()
        .filter(|e| e.kick > 0)
        .map(|e| (e.kick, add(e.at, off)))
        .collect();
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|x| x.1).collect()
}

/// Chain loaded directly from an adapted_chains/*.txt + .kicks file, extended to arbitrary layers!
#[derive(Clone)]
pub struct ChainData {
    pub name: String,
    pub blocks: Vec<(Pos, Block, i32)>, // (pos, block, layer x)
    pub kicks: Vec<(Pos, i32)>,         // (pos, layer x)
    pub dy_per5: i32,
    pub dz_per5: i32,
    pub tile5: Vec<(Pos, Block, i32)>,  // layers 0..5 normalized to start at x=0
    pub kicks5: Vec<(Pos, i32)>,        // kick order for layers 0..5
}

fn flip_glue(b: Block) -> Block {
    match b {
        Block::Slime => Block::Honey,
        Block::Honey => Block::Slime,
        other => other,
    }
}

pub fn load_chain_spec(short: &str) -> ChainData {
    let file = match short {
        "new13" | "new_13_straight_w1" => "new_13_straight_w1_PL14-40_b13",
        "new13_w2" => "new_13_straight_w2_PL15-43_b14",
        "new11" | "new_11_diagonal_down_w1" => "new_11_diagonal_down_w1_PL14-38_b13",
        "new11_w2" => "new_11_diagonal_down_w2_PL15-41_b14",
        "chain2" | "chain_2_w1" => "chain_2_w1_PL14-27_b13",
        "chain1" | "chain_1_w1" => "chain_1_w1_PL14-23_b13",
        "new3" | "new_3_diagonal_down_w1" => "new_3_diagonal_down_w1_PL13-26_b13",
        "chain4" | "chain_4_w1" => "chain_4_w1_PL14-18_b13",
        other => other,
    };
    let txt = std::fs::read_to_string(format!("{CHAINS_DIR}/{file}.txt"))
        .unwrap_or_else(|e| panic!("chain txt {file}: {e}"));
    let ktxt = std::fs::read_to_string(format!("{CHAINS_DIR}/{file}.kicks"))
        .unwrap_or_else(|e| panic!("chain kicks {file}: {e}"));
    let mut blocks = Vec::new();
    for line in txt.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = l.splitn(4, ' ').collect();
        let x: i32 = parts[0].parse().unwrap();
        let y: i32 = parts[1].parse().unwrap();
        let z: i32 = parts[2].parse().unwrap();
        blocks.push(([x, y, z], parse_block(parts[3]), x));
    }
    let mut kicks = Vec::new();
    for line in ktxt.lines() {
        let l = line.trim();
        if l.is_empty() {
            continue;
        }
        let v: Vec<i32> = l.split(',').map(|s| s.parse().unwrap()).collect();
        kicks.push(([v[0], v[1], v[2]], v[0]));
    }
    // Deduce dy_per5, dz_per5 from layer 10 vs layer 5 (both are full interior layers!)
    let l5: Vec<_> = blocks.iter().filter(|b| b.2 == 5).map(|b| (b.0, b.1)).collect();
    let l10: Vec<_> = blocks.iter().filter(|b| b.2 == 10).map(|b| (b.0, b.1)).collect();
    let min5 = [0, 1, 2].map(|a| l5.iter().map(|b| b.0[a]).min().unwrap());
    let min10 = [0, 1, 2].map(|a| l10.iter().map(|b| b.0[a]).min().unwrap());
    let dy_per5 = min10[1] - min5[1];
    let dz_per5 = min10[2] - min5[2];
    // Extract repeating 5-layer tile from FULL interior layers 5..10, shifted back to 0..5 with glue flipped
    let tile5: Vec<_> = blocks
        .iter()
        .filter(|b| b.2 >= 5 && b.2 < 10)
        .map(|&(p, b, bl)| ([p[0] - 5, p[1] - dy_per5, p[2] - dz_per5], flip_glue(b), bl - 5))
        .collect();
    // Preserve orbit order from kicks using interior layers 5..10
    let mut kicks5 = Vec::new();
    for &(kp, kx) in &kicks {
        if kx >= 5 && kx < 10 {
            kicks5.push(([kp[0] - 5, kp[1] - dy_per5, kp[2] - dz_per5], kx - 5));
        }
    }
    ChainData {
        name: file.to_string(),
        blocks,
        kicks,
        dy_per5,
        dz_per5,
        tile5,
        kicks5,
    }
}

/// Build layers [start_l .. start_l + count) of the chain (with slime<->honey flip every 5 layers).
/// Keeps layer indices `l` directly matching the repeating tile (so `l = 0,1,2,3,4` has original phase).
pub fn build_chain_layers(
    ch: &ChainData,
    start_l: i32,
    count: i32,
    swap_glue: bool,
) -> (Vec<(Pos, Block, i32)>, Vec<(Pos, i32)>) {
    let mut out = Vec::new();
    let end_l = start_l + count;
    for l in start_l..end_l {
        let rep = l.div_euclid(5);
        let ph = l.rem_euclid(5);
        let flip = (rep.rem_euclid(2) == 1) ^ swap_glue;
        let dx = 5 * rep;
        let dy = ch.dy_per5 * rep;
        let dz = ch.dz_per5 * rep;
        for &(p, b, bl) in &ch.tile5 {
            if bl == ph {
                let nb = if flip { flip_glue(b) } else { b };
                out.push(([p[0] + dx, p[1] + dy, p[2] + dz], nb, l));
            }
        }
    }
    // Kick order: by orbit (same order as kicks5), ascending rep within each orbit
    let mut ks = Vec::new();
    for &(kp, ph) in &ch.kicks5 {
        for l in start_l..end_l {
            if l.rem_euclid(5) == ph {
                let rep = l.div_euclid(5);
                ks.push(([kp[0] + 5 * rep, kp[1] + ch.dy_per5 * rep, kp[2] + ch.dz_per5 * rep], l));
            }
        }
    }
    (out, ks)
}

#[derive(Clone, Debug)]
pub struct Piece {
    pub at: Pos,
    pub block: Block,
    pub l: i32,         // -1 = front engine, -2 = rear engine, >= 0 = chain layer
    pub item: usize,    // 0 = core, 1 = added on engine, 250 = added on chain layer, 300+ = seam item
    pub anchor: bool,
    pub mv: Option<[bool; 5]>,
    pub tag: u8,        // 0 = front engine, 1 = front added, 2 = chain, 3 = rear engine, 4 = rear added
}

/// Inspect a running chain in jsim for 30 gt to learn per-block move mask (at q=0..4 in t=15..30),
/// rest slot of each layer body, which blocks of layer L ride on L-1 (`front_seam`), and which ride on L+1 (`rear_seam`).
pub struct ChainProfile {
    pub ch: ChainData,
    pub blocks: Vec<(Pos, Block, i32)>,
    pub kicks: Vec<(Pos, i32)>,
    pub pos5: Vec<[Pos; 5]>,         // position of each block at t=15,18,21,24,27
    pub mv: Vec<[bool; 5]>,          // move mask at q=0..4 (t=15..29)
    pub layer_rest: HashMap<i32, usize>, // body rest slot q in 0..5 for each layer l
    pub front_seam: HashMap<i32, Vec<usize>>, // indices of blocks in layer l that ride on l-1
    pub rear_seam: HashMap<i32, Vec<usize>>,  // indices of blocks in layer l that touch/ride on l+1
    pub core_anchor: HashMap<i32, usize>,     // a glue block index moving with layer l's body
    pub layer_offset: i32,                    // phase offset: at t=15..30, q = ((t/3) % 5) matches `mv[q]`
}

pub fn profile_chain(ch: &ChainData, nl: i32, limit: usize) -> ChainProfile {
    let (blocks, kicks) = build_chain_layers(ch, 0, nl, false);
    let mut sim = Sim::new();
    let codes = piston_codes();
    let m = Machine {
        blocks: blocks.iter().map(|b| (b.0, b.1)).collect(),
        ..Machine::default()
    };
    sim.start(&m, limit).expect("profile chain start");
    let mut at: HashMap<Pos, usize> = m.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    for &(kp, _) in &kicks {
        if let Block::Piston { sticky, face, .. } = m.blocks[at[&kp]].1 {
            let _ = sim.push_event(Event { at: kp, block: codes[sticky as usize], data: [0, face] });
        }
    }
    let mut now: Vec<Pos> = blocks.iter().map(|b| b.0).collect();
    let mut pos5 = vec![[[0; 3]; 5]; blocks.len()];
    let mut mv = vec![[false; 5]; blocks.len()];
    let mut mover_layers: Vec<[Option<i32>; 5]> = vec![[None; 5]; blocks.len()];
    let mut mv_at0 = vec![[false; 5]; blocks.len()];
    for t in 0..30 {
        if t >= 15 && t % 3 == 0 {
            let q = ((t - 15) / 3) as usize;
            for i in 0..blocks.len() {
                pos5[i][q] = now[i];
            }
        }
        let _ = sim.tick();
        for s in sim.strokes() {
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let p_layer = at.get(&s.piston).map(|&idx| blocks[idx].2);
            let ids: Vec<(Pos, usize)> = s
                .blocks
                .iter()
                .filter_map(|p| at.remove(p).map(|i| (jsim::step(*p, way), i)))
                .collect();
            for (p, i) in ids {
                at.insert(p, i);
                now[i] = p;
                if t >= 15 {
                    let q = ((t - 15) / 3) as usize;
                    mv[i][q] = true;
                    mover_layers[i][q] = p_layer;
                } else {
                    let q = (t / 3) as usize;
                    mv_at0[i][q] = true;
                }
            }
        }
    }
    // Note: t=0..14 already runs at steady state modulo the initial transient!
    // Check pos5 shifted back by 4 in z to match t=0!
    // Actually `pos5` is at t=15..29 (where q=0 is t=15, which is 0 mod 5!).
    // So subtracting 4 from z aligns it directly to t=0!
    for i in 0..blocks.len() {
        for q in 0..5 {
            pos5[i][q][2] -= 4;
        }
    }

    let mut layer_rest = HashMap::new();
    let mut core_anchor = HashMap::new();
    let mut front_seam: HashMap<i32, Vec<usize>> = HashMap::new();
    let mut rear_seam: HashMap<i32, Vec<usize>> = HashMap::new();

    for l in 0..nl {
        let glue_idxs: Vec<usize> = (0..blocks.len())
            .filter(|&i| blocks[i].2 == l && is_glue(blocks[i].1))
            .collect();
        // Majority move mask among glue blocks of layer l
        let mut counts: HashMap<[bool; 5], usize> = HashMap::new();
        for &i in &glue_idxs {
            *counts.entry(mv[i]).or_insert(0) += 1;
        }
        if let Some((&body_mv, _)) = counts.iter().max_by_key(|x| x.1) {
            if let Some(r) = body_mv.iter().position(|&m| !m) {
                layer_rest.insert(l, r);
            }
            if let Some(&anc) = glue_idxs.iter().find(|&&i| mv[i] == body_mv) {
                core_anchor.insert(l, anc);
            }
        }
    }

    for l in 1..nl - 1 {
        let Some(&lr) = layer_rest.get(&l) else { continue };
        let body_mv: [bool; 5] = [0, 1, 2, 3, 4].map(|q| q != lr);
        let mut fs = Vec::new();
        let mut rs = Vec::new();
        for i in 0..blocks.len() {
            if blocks[i].2 != l {
                continue;
            }
            // Any block of layer l moved by l-1 (or resting with l-1)
            let by_prev = mover_layers[i].iter().any(|&o| o == Some(l - 1));
            let by_next = mover_layers[i].iter().any(|&o| o == Some(l + 1));
            if by_prev && mv[i] != body_mv {
                fs.push(i);
            } else if by_prev && !is_glue(blocks[i].1) && matches!(blocks[i].1, Block::Piston { .. }) {
                fs.push(i);
            }
            if by_next && mv[i] != body_mv {
                rs.push(i);
            }
        }
        front_seam.insert(l, fs);
        rear_seam.insert(l, rs);
    }

    ChainProfile {
        ch: ch.clone(),
        blocks,
        kicks,
        pos5,
        mv,
        layer_rest,
        front_seam,
        rear_seam,
        core_anchor,
        layer_offset: 0,
    }
}

/// Fast simulation checker for front hook, rear hook, or closed loop!
/// Returns (first_wrong_tick_or_until, who, good_moves, max_stroke_len).
/// who: 0 = ok, 1 = front engine, 2 = chain, 3 = error/collision, 4 = rear engine.
pub fn fly_check(
    sim: &mut Sim,
    codes: [u8; 2],
    ps: &[Piece],
    kicks: &[Pos],
    until: i32,
    limit: usize,
    chain_lo: i32,
    chain_hi: i32,
    check_front_stall: bool,
    check_rear_stall: bool,
    strict_open_pistons: bool,
) -> (i32, u8, i32, usize) {
    let m = Machine {
        blocks: ps.iter().map(|c| (c.at, c.block)).collect(),
        ..Machine::default()
    };
    if sim.start(&m, limit).is_err() {
        return (-1, 3, 0, 0);
    }
    let mut at: HashMap<Pos, usize> = m.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    if at.len() != ps.len() {
        return (-1, 3, 0, 0);
    }
    for p in kicks {
        if let Some(&idx) = at.get(p) {
            if let Block::Piston { sticky, face, .. } = m.blocks[idx].1 {
                let _ = sim.push_event(Event { at: *p, block: codes[sticky as usize], data: [0, face] });
            }
        }
    }
    let mut moved = vec![false; ps.len()];
    let mut good_moves = 0i32;
    let mut max_st = 0usize;
    let mut open: Vec<usize> = Vec::new();
    for t in 0..until {
        if sim.tick().is_err() {
            return (t, 3, good_moves, max_st);
        }
        moved.iter_mut().for_each(|x| *x = false);
        open.clear();
        for s in sim.strokes() {
            if s.blocks.len() > max_st {
                max_st = s.blocks.len();
            }
            if strict_open_pistons && s.extends {
                if let Some(&pi) = at.get(&s.piston) {
                    open.push(pi);
                }
            }
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let ids: Vec<(Pos, usize)> = s
                .blocks
                .iter()
                .filter_map(|p| at.remove(p).map(|i| (jsim::step(*p, way), i)))
                .collect();
            for (p, i) in ids {
                at.insert(p, i);
                if way != 3 || moved[i] {
                    let who = match ps[i].tag {
                        0 | 1 => 1,
                        3 | 4 => 4,
                        _ => 2,
                    };
                    return (t, who, good_moves, max_st);
                }
                moved[i] = true;
            }
        }
        let q = t.div_euclid(3).rem_euclid(5) as usize;
        for (i, p) in ps.iter().enumerate() {
            if let Some(mv) = &p.mv {
                let want = t % 3 == 0 && mv[q];
                if moved[i] != want {
                    let who = if p.tag <= 1 { 1 } else if p.tag >= 3 { 4 } else { 2 };
                    return (t, who, good_moves, max_st);
                }
            } else if p.anchor {
                let front_ok = !check_front_stall || t < 3 * (p.l - chain_lo) - 12;
                let rear_ok = !check_rear_stall || t < 12 * (chain_hi - p.l) - 20;
                if front_ok && rear_ok {
                    // Compare against expected move mask stored in item_mv?
                    // Simpler: we infer layer rest from `p.item` (low 3 bits = rest slot 0..4!)
                    let rest = (p.item & 7) as usize;
                    let want = t % 3 == 0 && q != rest;
                    if moved[i] != want {
                        return (t, 2, good_moves, max_st);
                    }
                    good_moves += want as i32;
                }
            }
        }
        let _ = &open;
    }
    (until, 0, good_moves, max_st)
}

/// Write a machine to .txt, .layers, and .kicks files.
pub fn save_machine(prefix: &str, ps: &[Piece], kicks: &[Pos]) {
    if let Some(parent) = std::path::Path::new(prefix).parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    let mut txt = String::new();
    let mut lay = String::new();
    for p in ps {
        txt += &format!("{} {} {} {}\n", p.at[0], p.at[1], p.at[2], block_name(p.block));
        let tag_s = match p.tag {
            0 => "engine",
            1 => "added",
            2 => "chain",
            3 => "rear",
            4 => "rear_added",
            _ => "other",
        };
        lay += &format!("{} {} {} {} {} {}\n", p.at[0], p.at[1], p.at[2], tag_s, p.l, p.item);
    }
    let ktxt: String = kicks.iter().map(|p| format!("{},{},{}\n", p[0], p[1], p[2])).collect();
    std::fs::write(format!("{prefix}.txt"), txt).unwrap();
    std::fs::write(format!("{prefix}.layers"), lay).unwrap();
    std::fs::write(format!("{prefix}.kicks"), ktxt).unwrap();
}

/// Load a saved machine (.txt, .layers, .kicks) into Vec<Piece> + Vec<Pos>.
pub fn load_machine(prefix: &str) -> (Vec<Piece>, Vec<Pos>) {
    let txt = std::fs::read_to_string(format!("{prefix}.txt")).unwrap();
    let lay = std::fs::read_to_string(format!("{prefix}.layers")).unwrap();
    let ktxt = std::fs::read_to_string(format!("{prefix}.kicks")).unwrap();
    let mut ps = Vec::new();
    for (a, b) in txt.lines().zip(lay.lines()) {
        if a.trim().is_empty() {
            continue;
        }
        let k = a.splitn(4, ' ').nth(3).unwrap();
        let w: Vec<&str> = b.split_whitespace().collect();
        let n = |i: usize| w[i].parse::<i32>().unwrap();
        let tag = match w[3] {
            "engine" => 0,
            "added" => 1,
            "chain" => 2,
            "rear" => 3,
            "rear_added" => 4,
            _ => 2,
        };
        let item = w[5].parse::<usize>().unwrap();
        ps.push(Piece {
            at: [n(0), n(1), n(2)],
            block: parse_block(k),
            l: n(4),
            item,
            anchor: tag == 2 && (item & 16 != 0),
            mv: None,
            tag,
        });
    }
    let kicks: Vec<Pos> = ktxt
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let v: Vec<i32> = l.split(',').map(|x| x.parse().unwrap()).collect();
            [v[0], v[1], v[2]]
        })
        .collect();
    (ps, kicks)
}

pub fn round6(g: &[Pos]) -> Vec<Pos> {
    let mut r: Vec<Pos> = g
        .iter()
        .flat_map(|&p| (0..6).map(move |d| jsim::step(p, d)))
        .filter(|p| !g.contains(p))
        .collect();
    r.sort();
    r.dedup();
    r
}

pub fn near6(g: &HashSet<Pos>, p: Pos) -> bool {
    (0..6).any(|d| g.contains(&jsim::step(p, d)))
}

pub fn qc_powers(r: Pos, p: Pos, face: u8) -> bool {
    let up = jsim::step(p, 1);
    (0..6).any(|d| d != face && jsim::step(p, d) == r)
        || (r != p && (0..6).any(|d| {
            let n = jsim::step(up, d);
            n == r && n != p
        }))
}

/// Exact verification helper: runs machine for `ticks` at `limit`, verifies EVERY block moves 4 in 15
/// with zero wrong-way moves and zero double moves. Returns (ok, fail_tick, bad_blocks, max_st, max_by_tag).
pub fn verify_full(
    ps: &[Piece],
    kicks: &[Pos],
    limit: usize,
    ticks: i32,
) -> (bool, i32, usize, usize, [usize; 5]) {
    let mut sim = Sim::new();
    let codes = piston_codes();
    let m = Machine {
        blocks: ps.iter().map(|c| (c.at, c.block)).collect(),
        ..Machine::default()
    };
    if sim.start(&m, limit).is_err() {
        return (false, -1, ps.len(), 0, [0; 5]);
    }
    let mut at: HashMap<Pos, usize> = m.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    for p in kicks {
        if let Some(&idx) = at.get(p) {
            if let Block::Piston { sticky, face, .. } = m.blocks[idx].1 {
                let _ = sim.push_event(Event { at: *p, block: codes[sticky as usize], data: [0, face] });
            }
        }
    }
    let mut z0: Vec<i32> = ps.iter().map(|p| p.at[2]).collect();
    let mut z_cur: Vec<i32> = z0.clone();
    let mut max_st = 0usize;
    let mut max_by_tag = [0usize; 5];
    let mut bad = 0usize;
    let mut fail_t = ticks;
    for t in 0..ticks {
        if sim.tick().is_err() {
            return (false, t, ps.len(), max_st, max_by_tag);
        }
        for s in sim.strokes() {
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let n = s.blocks.len();
            if n > max_st {
                max_st = n;
            }
            let ids: Vec<(Pos, usize)> = s
                .blocks
                .iter()
                .filter_map(|p| at.remove(p).map(|i| (jsim::step(*p, way), i)))
                .collect();
            for (p, i) in ids {
                at.insert(p, i);
                if way != 3 {
                    return (false, t, 1, max_st, max_by_tag);
                }
                z_cur[i] = p[2];
                let tg = (ps[i].tag as usize).min(4);
                if n > max_by_tag[tg] {
                    max_by_tag[tg] = n;
                }
            }
        }
        if (t + 1) % 15 == 0 {
            let b = (0..ps.len()).filter(|&i| z_cur[i] - z0[i] != 4).count();
            if b > 0 && fail_t == ticks {
                fail_t = t;
                bad = b;
                return (false, fail_t, bad, max_st, max_by_tag);
            }
            z0.copy_from_slice(&z_cur);
        }
    }
    (true, ticks, 0, max_st, max_by_tag)
}
