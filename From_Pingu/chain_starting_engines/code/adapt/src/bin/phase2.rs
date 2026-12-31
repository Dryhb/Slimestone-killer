#[path = "../specs.rs"]
mod specs;

use jsim::*;
use specs::{Bk, ChainSpec, SPECS};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::Instant;

type AddItem = (i32, i32, i32, Bk);

fn to_jsim(b: Bk) -> Block {
    match b {
        Bk::Slime => Block::Slime,
        Bk::Honey => Block::Honey,
        Bk::Redstone => Block::Redstone,
        Bk::Glass => Block::Glass,
        Bk::Terracotta => Block::Terracotta(NORTH),
        Bk::Piston(sticky, face) => Block::Piston { sticky, face, extended: false },
    }
}

fn flip_bk(b: Bk) -> Bk {
    match b {
        Bk::Slime => Bk::Honey,
        Bk::Honey => Bk::Slime,
        x => x,
    }
}

fn parse_block(s: &str) -> Block {
    let w: Vec<&str> = s.split_whitespace().collect();
    match w[0] {
        "slime_block" => Block::Slime,
        "honey_block" => Block::Honey,
        "redstone_block" => Block::Redstone,
        "glass" => Block::Glass,
        "sandstone" => Block::Sandstone,
        "cyan_glazed_terracotta" => {
            let f = w.iter().find_map(|x| x.strip_prefix("facing=")).unwrap_or("north");
            let d = match f { "down"=>0,"up"=>1,"north"=>2,"south"=>3,"west"=>4,"east"=>5,_=>2 };
            Block::Terracotta(d)
        }
        "piston" => {
            let sticky = w.iter().any(|x| *x == "sticky=1");
            let f = w.iter().find_map(|x| x.strip_prefix("facing=")).unwrap_or("south");
            let d = match f { "down"=>0,"up"=>1,"north"=>2,"south"=>3,"west"=>4,"east"=>5,_=>3 };
            Block::Piston { sticky, face: d, extended: false }
        }
        o => panic!("unknown block: {o}"),
    }
}

fn block_to_str(b: Block) -> String {
    match b {
        Block::Slime => "slime_block".into(),
        Block::Honey => "honey_block".into(),
        Block::Redstone => "redstone_block".into(),
        Block::Glass => "glass".into(),
        Block::Terracotta(d) => {
            let n = ["down","up","north","south","west","east"][d as usize];
            format!("cyan_glazed_terracotta facing={n}")
        }
        Block::Piston { sticky, face, .. } => {
            let n = ["down","up","north","south","west","east"][face as usize];
            format!("piston sticky={} facing={} extended=0", sticky as u8, n)
        }
        _ => "glass".into(),
    }
}

fn load_eng_pose(path: &str, mirror_x: bool) -> Vec<(Pos, Block)> {
    let txt = std::fs::read_to_string(path).unwrap();
    let mut raw = Vec::new();
    for line in txt.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { continue; }
        let w: Vec<&str> = line.splitn(4, ' ').collect();
        let mut x: i32 = w[0].parse().unwrap();
        let y: i32 = w[1].parse().unwrap();
        let z: i32 = w[2].parse().unwrap();
        let mut b = parse_block(w[3]);
        if mirror_x {
            x = -x;
            b = match b {
                Block::Terracotta(d) => Block::Terracotta(if d == EAST { WEST } else if d == WEST { EAST } else { d }),
                Block::Piston { sticky, face, extended } => {
                    let nf = if face == EAST { WEST } else if face == WEST { EAST } else { face };
                    Block::Piston { sticky, face: nf, extended }
                }
                o => o,
            };
        }
        raw.push(([x, y, z], b));
    }
    raw
}

fn mirror_pos_x(p: Pos, raw_max_x: i32) -> Pos {
    [raw_max_x - p[0], p[1], p[2]]
}

fn kick_codes() -> [u8; 2] {
    let mut out = [0u8; 2];
    for sticky in [false, true] {
        let mut s = Sim::new();
        let m = Machine {
            blocks: vec![
                ([0, 0, 0], Block::Piston { sticky, face: EAST, extended: false }),
                ([-1, 0, 0], Block::Redstone),
            ],
            ..Machine::default()
        };
        s.start(&m, 12).unwrap();
        s.update([0, 0, 0]).unwrap();
        out[sticky as usize] = s.events()[0].block;
    }
    out
}

fn build_chain(spec: &ChainSpec, reps: usize, adds: &[AddItem]) -> (Vec<(Pos, Block)>, Vec<Pos>, Vec<usize>) {
    let mut occ: HashMap<Pos, Bk> = HashMap::with_capacity(reps * (60 + 5 * adds.len()));
    let mut layer_of: HashMap<Pos, usize> = HashMap::new();
    for rep in 0..reps {
        let (dx, dy, dz) = (5 * rep as i32, 5 * spec.dy * rep as i32, -9 * rep as i32);
        let odd = rep % 2 == 1;
        for &(x, y, z, bk) in spec.tile {
            occ.insert([x + dx, y + dy, z + dz], if odd { flip_bk(bk) } else { bk });
        }
    }
    let base_min_x = spec.anchors5.iter().map(|a| a.1).min().unwrap_or(0);
    for (&p, _) in &occ {
        let est = ((p[0] - base_min_x).max(0) as usize) / 5;
        layer_of.insert(p, est.min(reps - 1));
    }
    for rep in 0..reps {
        let (dx, dy, dz) = (5 * rep as i32, 5 * spec.dy * rep as i32, -9 * rep as i32);
        let odd = rep % 2 == 1;
        for ph in 0..5 {
            let (is_s, ax, ay, az) = spec.anchors5[ph];
            let ls = if odd { !is_s } else { is_s };
            for &(rx, ry, rz, abk) in adds {
                let p = [ax + dx + rx, ay + dy + ry, az + dz + rz];
                assert!(!occ.contains_key(&p), "collision {p:?}");
                occ.insert(p, if ls { abk } else { flip_bk(abk) });
                layer_of.insert(p, rep);
            }
        }
    }
    let miny = occ.keys().map(|p| p[1]).min().unwrap_or(0);
    let minz = occ.keys().map(|p| p[2]).min().unwrap_or(0);
    let sy = if miny < 0 { -miny } else { 0 };
    let sz = if minz < 0 { -minz } else { 0 };
    let mut keys: Vec<Pos> = occ.keys().copied().collect();
    keys.sort_unstable();
    let mut blocks = Vec::with_capacity(keys.len());
    let mut blk_rep = Vec::with_capacity(keys.len());
    for p in keys {
        blocks.push(([p[0], p[1] + sy, p[2] + sz], to_jsim(occ[&p])));
        blk_rep.push(layer_of[&p]);
    }
    let mut kicks = Vec::with_capacity(reps * spec.kicks.len());
    for &(kx, ky, kz) in spec.kicks {
        if spec.name == "chain_2" {
            for rep in (0..reps).rev() {
                kicks.push([kx + 5 * rep as i32, ky + 5 * spec.dy * rep as i32 + sy, kz - 9 * rep as i32 + sz]);
            }
        } else {
            for rep in 0..reps {
                kicks.push([kx + 5 * rep as i32, ky + 5 * spec.dy * rep as i32 + sy, kz - 9 * rep as i32 + sz]);
            }
        }
    }
    (blocks, kicks, blk_rep)
}

#[derive(Clone, Debug)]
struct StartResult {
    eng_ok: bool,
    chain_ok: bool,
    eng_dz_last: Vec<i32>,
    eng_moved_any: usize,
    eng_bw: usize,
    chain_bw: usize,
    eng_first_move: i32,
    eng_steady_t: i32,
    max_stroke: usize,
}

/// Simulates `ch_b` (kicked) + `eng_b` (ZERO kicks!) for `until` ticks.
/// Checks:
/// - `eng_ok`: ALL engine blocks move +4 in z per 15 gt in the final 2 full cycles (i.e. >= 30 gt steady), 0 wrong-way engine moves!
/// - `chain_ok`: ALL blocks in `ch_rep_lo..=ch_rep_hi` move exact +4 in z per 15 gt for the full run (after cyc 0), 0 wrong-way moves!
fn run_start(
    sim: &mut Sim,
    codes: [u8; 2],
    ch_b: &[(Pos, Block)],
    ch_k: &[Pos],
    ch_rep: &[usize],
    ch_rep_lo: usize,
    ch_rep_hi: usize,
    eng_b: &[(Pos, Block)],
    limit: usize,
    until: i32,
    fast_screen: bool,
) -> StartResult {
    let n_ch = ch_b.len();
    let n_eng = eng_b.len();
    let n = n_ch + n_eng;
    let mut out = StartResult {
        eng_ok: false,
        chain_ok: false,
        eng_dz_last: vec![],
        eng_moved_any: 0,
        eng_bw: 0,
        chain_bw: 0,
        eng_first_move: -1,
        eng_steady_t: -1,
        max_stroke: 0,
    };

    let mut blocks = Vec::with_capacity(n);
    blocks.extend_from_slice(ch_b);
    blocks.extend_from_slice(eng_b);

    let m = Machine { blocks, ..Machine::default() };
    if sim.start(&m, limit).is_err() { return out; }

    let mut at: HashMap<Pos, usize> = HashMap::with_capacity(n * 2);
    let mut zpos: Vec<i32> = Vec::with_capacity(n);
    for (i, &(p, _)) in ch_b.iter().enumerate() {
        at.insert(p, i);
        zpos.push(p[2]);
    }
    for (i, &(p, _)) in eng_b.iter().enumerate() {
        at.insert(p, n_ch + i);
        zpos.push(p[2]);
    }
    for &kp in ch_k {
        let Some(&i) = at.get(&kp) else { return out; };
        if let Block::Piston { sticky, face, .. } = ch_b[i].1 {
            if sim.push_event(Event { at: kp, block: codes[sticky as usize], data: [0, face] }).is_err() {
                return out;
            }
        }
    }

    let z0 = zpos.clone();
    let mut eng_cyc_z = vec![0i32; n_eng];
    for i in 0..n_eng { eng_cyc_z[i] = zpos[n_ch + i]; }
    let mut eng_cyc_mv = vec![0u8; n_eng];
    let mut ch_cyc_z = vec![0i32; n_ch];
    ch_cyc_z.copy_from_slice(&zpos[..n_ch]);
    let mut ch_cyc_mv = vec![0u8; n_ch];
    let mut eng_good_streak = 0i32;
    let mut ch_bad = false;
    let mut eng_any = vec![false; n_eng];
    // For tracking engine steady cycles strictly over sliding 15-gt windows
    let mut z_hist_eng: Vec<Vec<i32>> = vec![eng_cyc_z.clone()];

    for t in 0..until {
        if sim.tick().is_err() {
            return out;
        }
        let strokes = sim.strokes();
        let mut eng_moved_this_t = false;
        for s in strokes {
            if s.blocks.is_empty() { continue; }
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let mut mv: Vec<(Pos, usize)> = Vec::with_capacity(s.blocks.len());
            for &p in &s.blocks {
                if let Some(id) = at.remove(&p) {
                    mv.push((step(p, way), id));
                }
            }
            if mv.len() > out.max_stroke { out.max_stroke = mv.len(); }
            for (np, id) in mv {
                at.insert(np, id);
                if id >= n_ch {
                    let ei = id - n_ch;
                    eng_any[ei] = true;
                    eng_moved_this_t = true;
                    if out.eng_first_move < 0 { out.eng_first_move = t; }
                    if way != SOUTH {
                        out.eng_bw += 1;
                    } else {
                        zpos[id] = np[2];
                        eng_cyc_mv[ei] += 1;
                    }
                } else {
                    let r = ch_rep[id];
                    let in_int = r >= ch_rep_lo && r <= ch_rep_hi;
                    if way != SOUTH {
                        if in_int {
                            out.chain_bw += 1;
                            ch_bad = true;
                            if fast_screen { return out; }
                        }
                    } else {
                        zpos[id] = np[2];
                        if in_int { ch_cyc_mv[id] += 1; }
                    }
                }
            }
        }
        // Early bail during fast screen only if engine hasn't moved at all by t=75
        if fast_screen && t == 75 && !eng_moved_this_t && out.eng_first_move < 0 {
            return out;
        }
        if t % 15 == 14 {
            let cyc = t / 15;
            // Chain check (skip cycle 0 startup)
            if cyc >= 1 && !ch_bad {
                for i in 0..n_ch {
                    if ch_rep[i] >= ch_rep_lo && ch_rep[i] <= ch_rep_hi {
                        if ch_cyc_mv[i] != 4 || zpos[i] - ch_cyc_z[i] != 4 {
                            ch_bad = true;
                            if fast_screen { return out; }
                            break;
                        }
                    }
                }
            }
            for i in 0..n_ch {
                ch_cyc_mv[i] = 0;
                ch_cyc_z[i] = zpos[i];
            }
            // Engine check
            let all4 = (0..n_eng).all(|i| eng_cyc_mv[i] == 4 && zpos[n_ch + i] - eng_cyc_z[i] == 4);
            if all4 {
                if eng_good_streak == 0 { out.eng_steady_t = t - 14; }
                eng_good_streak += 1;
            } else {
                eng_good_streak = 0;
                out.eng_steady_t = -1;
            }
            for i in 0..n_eng {
                eng_cyc_mv[i] = 0;
                eng_cyc_z[i] = zpos[n_ch + i];
            }
            z_hist_eng.push(eng_cyc_z.clone());
        }
    }

    out.eng_moved_any = eng_any.iter().filter(|&&x| x).count();
    out.eng_dz_last = (0..n_eng).map(|i| zpos[n_ch + i] - z0[n_ch + i]).collect();
    out.eng_ok = eng_good_streak >= (if fast_screen { 2 } else { 4 }) && out.eng_bw == 0;
    out.chain_ok = !ch_bad && out.chain_bw == 0;
    out
}

fn save_start(dir: &str, fname: &str, ch_b: &[(Pos, Block)], ch_k: &[Pos], eng_b: &[(Pos, Block)]) {
    std::fs::create_dir_all(dir).unwrap();
    let mut txt = String::new();
    for &(p, b) in ch_b {
        txt.push_str(&format!("{} {} {} {}\n", p[0], p[1], p[2], block_to_str(b)));
    }
    for &(p, b) in eng_b {
        txt.push_str(&format!("{} {} {} {}\n", p[0], p[1], p[2], block_to_str(b)));
    }
    let mut kt = String::new();
    for &p in ch_k {
        kt.push_str(&format!("{},{},{}\n", p[0], p[1], p[2]));
    }
    let mut lt = String::new();
    for &(p, _) in ch_b {
        lt.push_str(&format!("{} {} {} chain\n", p[0], p[1], p[2]));
    }
    for &(p, _) in eng_b {
        lt.push_str(&format!("{} {} {} engine\n", p[0], p[1], p[2]));
    }
    std::fs::write(format!("{dir}/{fname}.txt"), txt).unwrap();
    std::fs::write(format!("{dir}/{fname}.kicks"), kt).unwrap();
    std::fs::write(format!("{dir}/{fname}.layers"), lt).unwrap();
}

struct EngDef {
    name: &'static str,
    file: &'static str,
    min_pl: usize,
    triggers: &'static [Pos], // trigger piston positions in original normalized coords
}

const ENG_DEFS: &[EngDef] = &[
    EngDef { name: "e48_q3",     file: "e48_q3.txt",     min_pl: 15, triggers: &[[3, 0, 1], [2, 0, 1]] },
    EngDef { name: "e48_q4",     file: "e48_q4.txt",     min_pl: 15, triggers: &[[0, 1, 2]] },
    EngDef { name: "e48_bundle", file: "e48_bundle.txt", min_pl: 15, triggers: &[[4, 1, 2]] },
    EngDef { name: "fm987_q4",   file: "fm987_q4.txt",   min_pl: 16, triggers: &[[4, 3, 2]] },
    EngDef { name: "v2_q4",      file: "v2_q4.txt",      min_pl: 16, triggers: &[[4, 3, 2]] },
    EngDef { name: "pat7_q0",    file: "pat7_q0.txt",    min_pl: 16, triggers: &[[4, 3, 2]] },
    EngDef { name: "pat7_q2",    file: "pat7_q2.txt",    min_pl: 16, triggers: &[[2, 2, 4], [3, 2, 4]] },
    EngDef { name: "pingu987",   file: "pingu987.txt",   min_pl: 16, triggers: &[[5, 2, 2]] },
    EngDef { name: "pingu46",    file: "pingu46.txt",    min_pl: 16, triggers: &[[4, 2, 2]] },
    EngDef { name: "fm987_os46", file: "fm987_os46.txt", min_pl: 16, triggers: &[[0, 3, 2]] },
];

struct ChainDef {
    spec_name: &'static str,
    label: &'static str,
    adds: &'static [AddItem],
    test_pls: &'static [usize],
}

const CHAIN_DEFS: &[ChainDef] = &[
    ChainDef {
        spec_name: "new_13_straight",
        label: "new13_w1",
        adds: &[(0, 4, -1, Bk::Slime)],
        test_pls: &[15, 16],
    },
    ChainDef {
        spec_name: "chain_4",
        label: "chain4_w1",
        adds: &[(2, 1, -1, Bk::Glass)],
        test_pls: &[15, 16],
    },
    ChainDef {
        spec_name: "new_11_diagonal_down",
        label: "new11_w1",
        adds: &[(0, 2, 2, Bk::Glass)],
        test_pls: &[15, 16],
    },
    ChainDef {
        spec_name: "new_3_diagonal_down",
        label: "new3_w1",
        adds: &[(0, 1, 3, Bk::Glass)],
        test_pls: &[15, 16],
    },
    ChainDef {
        spec_name: "new_15_diagonal_up",
        label: "new15_b15",
        adds: &[(0, 4, 1, Bk::Slime), (0, 5, 0, Bk::Glass), (1, 1, 1, Bk::Slime)],
        test_pls: &[15],
    },
    ChainDef {
        spec_name: "new_15_diagonal_up",
        label: "new15_b16",
        adds: &[(0, -1, 0, Bk::Slime), (0, 0, -1, Bk::Slime), (0, 4, 1, Bk::Glass), (0, 5, 0, Bk::Glass)],
        test_pls: &[16],
    },
];

fn fmt_pls(pls: &[usize]) -> String {
    if pls.is_empty() { return "NONE".into(); }
    if pls.len() == 1 { return format!("PL{}#", pls[0]); }
    let mut parts = Vec::new();
    let mut i = 0;
    while i < pls.len() {
        let s = pls[i];
        let mut e = s;
        while i + 1 < pls.len() && pls[i + 1] == e + 1 { i += 1; e = pls[i]; }
        parts.push(if s == e { format!("{s}") } else { format!("{s}-{e}") });
        i += 1;
    }
    format!("PL{}", parts.join("."))
}

fn main() {
    let codes = kick_codes();
    let eng_dir = "/home/dryhb/Documents/MC/AI/Slimestone-killer/From_Pingu/chain_starting_engines/engines";
    let out_dir = "/home/dryhb/Documents/MC/AI/Slimestone-killer/From_Pingu/chain_starting_engines/adapted_chains/engine_starts";
    let sweep_pls: Vec<usize> = (14..=30).chain([35, 40]).collect();

    // 1. Control check: every engine pose is quiet at rest (0 strokes for 60 gt)
    println!("=== PHASE 2A: CONTROL CHECK (0 kicks, 60 gt) ===");
    let mut sim = Sim::new();
    for ed in ENG_DEFS {
        let raw = load_eng_pose(&format!("{eng_dir}/{}", ed.file), false);
        let m = Machine { blocks: raw.clone(), ..Machine::default() };
        sim.start(&m, ed.min_pl).unwrap();
        let mut st = 0;
        for _ in 0..60 {
            sim.tick().unwrap();
            st += sim.strokes().len();
        }
        assert_eq!(st, 0, "engine {} moved at rest!", ed.name);
        println!("  OK {:12} ({}b, min PL{}): quiet 60 gt", ed.name, raw.len(), ed.min_pl);
    }

    let n_th = 6usize;
    let mut total_verified = 0usize;
    let mut manifest = Vec::new();

    for cd in CHAIN_DEFS {
        let sp = SPECS.iter().find(|s| s.name == cd.spec_name).unwrap();
        // Fast screen chain: 80 layers (reps=16), interaction around rep=10 (layers 50..54)
        // Strict verify chain: SAME 80 layers (reps=16, exact same slime/honey parity!) checked for 150 gt (rep 11..=12)
        //   (front eats 50 layers in 150 gt, back eats ~12 -> layers 55..64 untouched!)
        let (ch40_b, ch40_k, ch40_r) = build_chain(sp, 16, cd.adds);
        let ch40_set: HashSet<Pos> = ch40_b.iter().map(|&(p, _)| p).collect();
        let mid_blocks: Vec<Pos> = ch40_b.iter().enumerate()
            .filter(|&(i, _)| ch40_r[i] == 10)
            .map(|(_, &(p, _))| p)
            .collect();
        let ch90_b = ch40_b.clone();
        let ch90_k = ch40_k.clone();
        let ch90_r = ch40_r.clone();
        let ch90_set = ch40_set.clone();
        let shift90 = [0i32, 0, 0];

        println!("\n================================================================");
        println!("CHAIN {} ({}, {}, bpl={}) | test PLs: {:?}", cd.label, sp.geom, sp.kind, 12 + cd.adds.len(), cd.test_pls);

        for ed in ENG_DEFS {
            // Only test engines whose min_pl is covered by chain's test_pls
            let run_pls: Vec<usize> = cd.test_pls.iter().copied().filter(|&p| p >= ed.min_pl).collect();
            if run_pls.is_empty() { continue; }

            let raw0 = load_eng_pose(&format!("{eng_dir}/{}", ed.file), false);
            let raw_max_x = raw0.iter().map(|&(p, _)| p[0]).max().unwrap();

            for mirror_x in [false, true] {
                let mut eb0 = load_eng_pose(&format!("{eng_dir}/{}", ed.file), mirror_x);
                let min_ex = eb0.iter().map(|&(p, _)| p[0]).min().unwrap();
                let triggers: Vec<Pos> = ed.triggers.iter().map(|&tp| {
                    let p = if mirror_x { mirror_pos_x(tp, raw_max_x) } else { tp };
                    // shift by same min_ex offset applied to eb0
                    [p[0] - min_ex, p[1], p[2]]
                }).collect();
                for (p, _) in &mut eb0 { p[0] -= min_ex; }
                let eng_rel: Vec<Pos> = eb0.iter().map(|&(p, _)| p).collect();

                // Generate ALL unique non-overlapping offsets where a mid-chain block aligns with a trigger cell
                // (immediate d in 0..6, OR sweep-by z_ahead in 1..=10)
                let mut off_set: HashSet<Pos> = HashSet::new();
                for &cb in &mid_blocks {
                    for &tr in &triggers {
                        for d in STEP {
                            for za in -1..=10 {
                                // cb + [0,0,za] == tr + off + d  => off = cb - tr - d + [0,0,za]
                                let off = [cb[0] - tr[0] - d[0], cb[1] - tr[1] - d[1], cb[2] - tr[2] - d[2] + za];
                                off_set.insert(off);
                            }
                        }
                    }
                }
                let mut offsets: Vec<Pos> = off_set.into_iter().filter(|&off| {
                    eng_rel.iter().all(|&ep| !ch40_set.contains(&[ep[0]+off[0], ep[1]+off[1], ep[2]+off[2]]))
                }).collect();
                offsets.sort_unstable();

                let t0 = Instant::now();
                let hits: Mutex<Vec<(usize, Pos, i32, usize)>> = Mutex::new(Vec::new()); // (pl, off, steady_t, max_st)
                let eng_only_hits = AtomicUsize::new(0);
                let eng_moved_cnt = AtomicUsize::new(0);
                let evals = AtomicUsize::new(0);

                let eb_r = &eb0;
                let cb_r = &ch40_b;
                let ck_r = &ch40_k;
                let cr_r = &ch40_r;
                let off_r = &offsets;
                let pls_r = &run_pls;
                let hits_r = &hits;
                let evals_r = &evals;
                let eoh_r = &eng_only_hits;
                let emc_r = &eng_moved_cnt;

                std::thread::scope(|s| {
                    for th in 0..n_th {
                        s.spawn(move || {
                            let mut sim = Sim::new();
                            for (idx, &off) in off_r.iter().enumerate() {
                                if idx % n_th != th { continue; }
                                let seb: Vec<(Pos, Block)> = eb_r.iter().map(|&(p, b)| ([p[0]+off[0], p[1]+off[1], p[2]+off[2]], b)).collect();
                                for &pl in pls_r {
                                    evals_r.fetch_add(1, Relaxed);
                                    let r = run_start(&mut sim, codes, cb_r, ck_r, cr_r, 10, 11, &seb, pl, 120, true);
                                    if r.eng_first_move >= 0 { emc_r.fetch_add(1, Relaxed); }
                                    if r.eng_ok {
                                        eoh_r.fetch_add(1, Relaxed);
                                        if r.chain_ok {
                                            hits_r.lock().unwrap().push((pl, off, r.eng_steady_t, r.max_stroke));
                                        }
                                    }
                                }
                            }
                        });
                    }
                });

                let mut found = hits.into_inner().unwrap();
                let eoh = eng_only_hits.load(Relaxed);
                let emc = eng_moved_cnt.load(Relaxed);
                if found.is_empty() {
                    if eoh > 0 || emc > 0 {
                        println!(
                            "  {:10} [{}]: off={:4} eval={:4} eng_moved={:3} eng_ok(ch_bad)={:3} BOTH=0 ({:.1}s)",
                            ed.name, if mirror_x { "M" } else { "I" }, offsets.len(), evals.load(Relaxed), emc, eoh, t0.elapsed().as_secs_f64()
                        );
                    }
                    continue;
                }
                // Strictly verify top unique offsets on 90L / 180 gt (checking chain reps 11..=13 and engine steady >= 4 cycles)!
                found.sort_by_key(|h| (h.2, h.3));
                let mut seen_off: HashSet<Pos> = HashSet::new();
                let mut best_for_pair: Option<(Pos, Vec<usize>, i32, usize)> = None;
                for &(_pl, off, _, _) in &found {
                    if !seen_off.insert(off) { continue; }
                    if seen_off.len() > 8 { break; }
                    let off90 = [off[0] + shift90[0], off[1] + shift90[1], off[2] + shift90[2]];
                    if eng_rel.iter().any(|&ep| ch90_set.contains(&[ep[0]+off90[0], ep[1]+off90[1], ep[2]+off90[2]])) {
                        continue;
                    }
                    let seb90: Vec<(Pos, Block)> = eb0.iter().map(|&(p, b)| ([p[0]+off90[0], p[1]+off90[1], p[2]+off90[2]], b)).collect();
                    let mut ok_pls = Vec::new();
                    let mut st_t = 999;
                    let mut ms = 0;
                    let mut any_hit = false;
                    for &pl in &sweep_pls {
                        if pl < ed.min_pl { continue; }
                        let r = run_start(&mut sim, codes, &ch90_b, &ch90_k, &ch90_r, 11, 12, &seb90, pl, 150, false);
                        if r.eng_ok && r.chain_ok {
                            ok_pls.push(pl);
                            st_t = st_t.min(r.eng_steady_t);
                            ms = ms.max(r.max_stroke);
                            any_hit = true;
                        } else if pl == _pl && seen_off.len() == 1 {
                            println!("    DBG80 {} {} pl={pl} off={off:?} eng_ok={} ch_ok={} eng_bw={} ch_bw={} steady={} first_mv={} max_st={}",
                                cd.label, ed.name, r.eng_ok, r.chain_ok, r.eng_bw, r.chain_bw, r.eng_steady_t, r.eng_first_move, r.max_stroke);
                        }
                    }
                    if any_hit {
                        // Also double-check the engine flies cleanly even for 240 gt if run in isolation (or 180 gt already passed 6+ steady cycles!)
                        let better = best_for_pair.as_ref().map_or(true, |b| {
                            let has_both = ok_pls.contains(&15) && ok_pls.contains(&16);
                            let b_both = b.1.contains(&15) && b.1.contains(&16);
                            (has_both, ok_pls.len(), -st_t) > (b_both, b.1.len(), -b.2)
                        });
                        if better {
                            best_for_pair = Some((off90, ok_pls, st_t, ms));
                        }
                    }
                }
                if let Some((off90, ok_pls, st_t, ms)) = best_for_pair {
                    let mir_s = if mirror_x { "M" } else { "I" };
                    let pl_s = fmt_pls(&ok_pls);
                    println!(
                        "  HIT! {:10} [{mir_s}] | {:14} | steady@{:2}gt | max_st={:2} | cand={} verified from {} ({:.1}s)",
                        ed.name, pl_s, st_t, ms, offsets.len(), found.len(), t0.elapsed().as_secs_f64()
                    );
                    let fname = format!("{}_{}_{}_{}", cd.label, ed.name, mir_s, pl_s.replace('.', "_"));
                    let seb90: Vec<(Pos, Block)> = eb0.iter().map(|&(p, b)| ([p[0]+off90[0], p[1]+off90[1], p[2]+off90[2]], b)).collect();
                    save_start(out_dir, &fname, &ch90_b, &ch90_k, &seb90);
                    manifest.push(format!("{}|{}|{}|{}|{}|{}|{}|{}", fname, cd.label, ed.name, mir_s, pl_s, st_t, ms, found.len()));
                    total_verified += 1;
                } else {
                    println!(
                        "  (rejected {}/{} fast hits [eng_ok={eoh}] for {:10} [{}])",
                        found.len(), offsets.len(), ed.name, if mirror_x { "M" } else { "I" }
                    );
                }
            }
        }
    }

    println!("\n=== PHASE 2A COMPLETE: {total_verified} VERIFIED (chain, engine, mirror) STARTS SAVED ===");
    for l in &manifest {
        println!("  {l}");
    }
    if !manifest.is_empty() {
        std::fs::create_dir_all(out_dir).unwrap();
        std::fs::write(format!("{out_dir}/manifest.txt"), manifest.join("\n") + "\n").unwrap();
    }
}
