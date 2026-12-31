#[path = "../specs.rs"]
mod specs;

use jsim::*;
use specs::{Bk, ChainSpec, SPECS};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;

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
    match b { Bk::Slime => Bk::Honey, Bk::Honey => Bk::Slime, x => x }
}

fn parse_block(s: &str) -> Block {
    let s = s.replace('|', " ");
    let w: Vec<&str> = s.split_whitespace().collect();
    match w[0] {
        "slime_block" => Block::Slime,
        "honey_block" => Block::Honey,
        "redstone_block" => Block::Redstone,
        "glass" => Block::Glass,
        "cyan_glazed_terracotta" => Block::Terracotta(NORTH),
        "piston" => {
            let sticky = w.iter().any(|x| *x == "sticky=1");
            let f = w.iter().find_map(|x| x.strip_prefix("facing=")).unwrap_or("south");
            let d = match f { "down"=>0,"up"=>1,"north"=>2,"south"=>3,"west"=>4,"east"=>5,_=>3 };
            Block::Piston { sticky, face: d, extended: false }
        }
        o => panic!("unknown {o}"),
    }
}

fn load_eng_kicked(path: &str) -> (Vec<(Pos, Block)>, Vec<Pos>) {
    let txt = std::fs::read_to_string(path).unwrap();
    let mut blocks = Vec::new();
    let mut kicks = Vec::new();
    for line in txt.lines() {
        let line = line.trim();
        if line.is_empty() { continue; }
        let w: Vec<&str> = line.split_whitespace().collect();
        let p = [w[0].parse().unwrap(), w[1].parse().unwrap(), w[2].parse().unwrap()];
        blocks.push((p, parse_block(w[3])));
        let ko: i32 = w[6].parse().unwrap();
        if ko > 0 { kicks.push((ko, p)); }
    }
    kicks.sort_by_key(|x| x.0);
    (blocks, kicks.into_iter().map(|x| x.1).collect())
}

fn kick_codes() -> [u8; 2] {
    let mut out = [0u8; 2];
    for sticky in [false, true] {
        let mut s = Sim::new();
        let m = Machine { blocks: vec![([0,0,0], Block::Piston{sticky,face:EAST,extended:false}),([-1,0,0],Block::Redstone)], ..Machine::default() };
        s.start(&m, 12).unwrap();
        s.update([0,0,0]).unwrap();
        out[sticky as usize] = s.events()[0].block;
    }
    out
}

fn build_chain(spec: &ChainSpec, reps: usize, adds: &[AddItem]) -> (Vec<(Pos, Block)>, Vec<Pos>) {
    let mut occ: HashMap<Pos, Bk> = HashMap::new();
    for rep in 0..reps {
        let (dx, dy, dz) = (5 * rep as i32, 5 * spec.dy * rep as i32, -9 * rep as i32);
        let odd = rep % 2 == 1;
        for &(x, y, z, bk) in spec.tile { occ.insert([x+dx, y+dy, z+dz], if odd { flip_bk(bk) } else { bk }); }
    }
    for rep in 0..reps {
        let (dx, dy, dz) = (5 * rep as i32, 5 * spec.dy * rep as i32, -9 * rep as i32);
        let odd = rep % 2 == 1;
        for ph in 0..5 {
            let (is_s, ax, ay, az) = spec.anchors5[ph];
            let ls = if odd { !is_s } else { is_s };
            for &(rx, ry, rz, abk) in adds {
                let p = [ax+dx+rx, ay+dy+ry, az+dz+rz];
                occ.insert(p, if ls { abk } else { flip_bk(abk) });
            }
        }
    }
    let miny = occ.keys().map(|p| p[1]).min().unwrap_or(0);
    let minz = occ.keys().map(|p| p[2]).min().unwrap_or(0);
    let sy = if miny < 0 { -miny } else { 0 };
    let sz = if minz < 0 { -minz } else { 0 };
    let mut keys: Vec<Pos> = occ.keys().copied().collect();
    keys.sort_unstable();
    let blocks = keys.into_iter().map(|p| ([p[0], p[1]+sy, p[2]+sz], to_jsim(occ[&p]))).collect();
    let mut kicks = Vec::new();
    for &(kx, ky, kz) in spec.kicks {
        for rep in 0..reps {
            kicks.push([kx+5*rep as i32, ky+5*spec.dy*rep as i32+sy, kz-9*rep as i32+sz]);
        }
    }
    (blocks, kicks)
}

/// Tests engine + 1 added Q2 (sticky north) piston + chain (front of 20L chain).
/// Success = engine stays 4-in-15 (all blocks) AND chain front layer (min_x) stays 4-in-15 for 60 gt (0 bw)!
fn eval_hook(
    sim: &mut Sim,
    codes: [u8; 2],
    eng_b: &[(Pos, Block)],
    eng_k: &[Pos],
    ch_b: &[(Pos, Block)],
    ch_k: &[Pos],
    hook_b: &[(Pos, Block)],
    limit: usize,
    until: i32,
) -> (usize, usize, usize, usize) {
    let ne = eng_b.len();
    let nc = ch_b.len();
    let mut blocks = Vec::with_capacity(ne + nc + hook_b.len());
    blocks.extend_from_slice(eng_b);
    blocks.extend_from_slice(ch_b);
    blocks.extend_from_slice(hook_b);
    let m = Machine { blocks: blocks.clone(), ..Machine::default() };
    if sim.start(&m, limit).is_err() { return (0, 0, 999, 0); }
    let mut at: HashMap<Pos, usize> = blocks.iter().enumerate().map(|(i, &(p, _))| (p, i)).collect();
    let mut zpos: Vec<i32> = blocks.iter().map(|&(p, _)| p[2]).collect();
    let z0 = zpos.clone();
    for &kp in eng_k.iter().chain(ch_k.iter()) {
        if let Some(&i) = at.get(&kp) {
            if let Block::Piston { sticky, face, .. } = blocks[i].1 {
                let _ = sim.push_event(Event { at: kp, block: codes[sticky as usize], data: [0, face] });
            }
        }
    }
    let mut bw = 0usize;
    let mut ms = 0usize;
    for _ in 0..until {
        if sim.tick().is_err() { return (0, 0, 999, ms); }
        for s in sim.strokes() {
            if s.blocks.is_empty() { continue; }
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let mv: Vec<(Pos, usize)> = s.blocks.iter().filter_map(|p| at.remove(p).map(|i| (step(*p, way), i))).collect();
            ms = ms.max(mv.len());
            for (np, i) in mv {
                at.insert(np, i);
                if way != SOUTH { bw += 1; } else { zpos[i] = np[2]; }
            }
        }
    }
    let want = 4 * (until / 15);
    let e_ok = (0..ne).filter(|&i| zpos[i] - z0[i] >= want - 1 && zpos[i] - z0[i] <= want + 1).count();
    let min_cx = ch_b.iter().map(|&(p, _)| p[0]).min().unwrap();
    let f_ids: Vec<usize> = (0..nc).filter(|&i| ch_b[i].0[0] == min_cx).collect();
    let f_ok = f_ids.iter().filter(|&&i| zpos[ne + i] - z0[ne + i] >= want - 1).count();
    (e_ok, f_ok, bw, ms)
}

fn main() {
    let codes = kick_codes();
    let hdir = "/home/dryhb/Documents/MC/AI/Slimestone-killer/From_Pingu/Chains_work_code/chains_joined_restart/join/A/hook";
    let engines = [
        ("e48", format!("{hdir}/eng_e48.txt"), 15usize),
        ("fm987", format!("{hdir}/eng_fm987.txt"), 16usize),
    ];
    let chains = [
        ("new13_w1", "new_13_straight", vec![(0,4,-1,Bk::Slime)]),
        ("chain4_w1", "chain_4", vec![(2,1,-1,Bk::Glass)]),
    ];
    let mut sim = Sim::new();
    for (cl, sn, adds) in &chains {
        let sp = SPECS.iter().find(|s| s.name == *sn).unwrap();
        let (cb, ck) = build_chain(sp, 5, adds); // 25L
        let min_cx = cb.iter().map(|&(p, _)| p[0]).min().unwrap();
        let f_blocks: Vec<Pos> = cb.iter().filter(|&&(p, _)| p[0] == min_cx).map(|&(p, _)| p).collect();
        let f_cnt = f_blocks.len();
        let ch_set: HashSet<Pos> = cb.iter().map(|&(p, _)| p).collect();
        let f_mid_y = f_blocks.iter().map(|p| p[1]).sum::<i32>() / f_cnt as i32;
        let f_max_z = f_blocks.iter().map(|p| p[2]).max().unwrap();

        // Candidate positions for 1 added Q2 (sticky north) piston touching layer-0 body/front!
        let mut q2_cands: HashSet<Pos> = HashSet::new();
        for &fp in &f_blocks {
            for d in STEP {
                let p = [fp[0]+d[0], fp[1]+d[1], fp[2]+d[2]];
                if !ch_set.contains(&p) { q2_cands.insert(p); }
            }
        }
        let q2_list: Vec<Pos> = q2_cands.into_iter().collect();

        for (en, ep, pl) in &engines {
            let (eb0, ek0) = load_eng_kicked(ep);
            let e_n = eb0.len();
            let e_min_z = eb0.iter().map(|&(p, _)| p[2]).min().unwrap();
            let e_mid_x = eb0.iter().map(|&(p, _)| p[0]).sum::<i32>() / e_n as i32;
            let e_mid_y = eb0.iter().map(|&(p, _)| p[1]).sum::<i32>() / e_n as i32;

            // Collect tight non-overlapping engine placements around chain front (ox in -4..=3, oy in -3..=3, oz in -1..=2)
            let mut offs = Vec::new();
            for ox in -4..=3 {
                for oy in -3..=3 {
                    for oz in -1..=2 {
                        let off = [min_cx - e_mid_x + ox, f_mid_y - e_mid_y + oy, f_max_z - e_min_z + oz];
                        if eb0.iter().all(|&(p, _)| !ch_set.contains(&[p[0]+off[0], p[1]+off[1], p[2]+off[2]])) {
                            offs.push(off);
                        }
                    }
                }
            }

            let best = Mutex::new((0usize, 0usize, 999usize, [0;3], [0;3])); // (e_ok, f_ok, bw, off, q2)
            let evals = AtomicUsize::new(0);
            let (eb_r, ek_r, cb_r, ck_r, off_r, q2_r, best_r, ev_r) = (&eb0, &ek0, &cb, &ck, &offs, &q2_list, &best, &evals);
            let pl_v = *pl;
            std::thread::scope(|s| {
                for th in 0..6 {
                    s.spawn(move || {
                        let mut sim = Sim::new();
                        for (idx, &off) in off_r.iter().enumerate() {
                            if idx % 6 != th { continue; }
                            let seb: Vec<(Pos, Block)> = eb_r.iter().map(|&(p, b)| ([p[0]+off[0], p[1]+off[1], p[2]+off[2]], b)).collect();
                            let sek: Vec<Pos> = ek_r.iter().map(|&p| [p[0]+off[0], p[1]+off[1], p[2]+off[2]]).collect();
                            let eset: HashSet<Pos> = seb.iter().map(|&(p, _)| p).collect();
                            for &qp in q2_r {
                                if eset.contains(&qp) { continue; }
                                // Must also touch engine (so the engine carries it!)
                                if !STEP.iter().any(|d| eset.contains(&[qp[0]+d[0], qp[1]+d[1], qp[2]+d[2]])) { continue; }
                                ev_r.fetch_add(1, Relaxed);
                                let hb = [(qp, Block::Piston { sticky: true, face: NORTH, extended: false })];
                                let (eo, fo, bw, _) = eval_hook(&mut sim, codes, &seb, &sek, cb_r, ck_r, &hb, pl_v, 60);
                                let mut b = best_r.lock().unwrap();
                                if (eo == e_n && fo > b.1) || (eo == e_n && fo == b.1 && bw < b.2) || (b.0 < e_n && eo + fo > b.0 + b.1) {
                                    *b = (eo, fo, bw, off, qp);
                                }
                            }
                        }
                    });
                }
            });
            let (eo, fo, bw, off, qp) = best.into_inner().unwrap();
            println!("PHASE 2B {cl:9} + {en:5} PL{pl_v}: eval={:5} | BEST eng={eo:2}/{e_n} front={fo:2}/{f_cnt} bw={bw:2} off={off:?} q2={qp:?}", evals.load(Relaxed));
        }
    }
    let _ = &mut sim;
}
