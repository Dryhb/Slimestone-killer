use jsim::*;
use std::collections::{HashMap, HashSet};

fn parse_block(s: &str) -> Block {
    let s = s.replace('|', " ");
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

fn load_eng(path: &str) -> (Vec<(Pos, Block)>, Vec<Pos>) {
    let txt = std::fs::read_to_string(path).unwrap();
    let mut blocks = Vec::new();
    let mut kicks: Vec<(i32, Pos)> = Vec::new();
    for line in txt.lines() {
        let line = line.trim();
        if line.is_empty() { continue; }
        let w: Vec<&str> = line.split_whitespace().collect();
        let p = [w[0].parse().unwrap(), w[1].parse().unwrap(), w[2].parse().unwrap()];
        let b = parse_block(w[3]);
        blocks.push((p, b));
        let ko: i32 = w[6].parse().unwrap();
        if ko > 0 { kicks.push((ko, p)); }
    }
    kicks.sort_by_key(|x| x.0);
    (blocks, kicks.into_iter().map(|x| x.1).collect())
}

fn load_chain(base: &str) -> (Vec<(Pos, Block)>, Vec<Pos>) {
    let m = Machine::load(&format!("{base}.txt")).unwrap();
    let ks: Vec<Pos> = std::fs::read_to_string(format!("{base}.kicks"))
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let v: Vec<i32> = l.split(',').map(|x| x.trim().parse().unwrap()).collect();
            [v[0], v[1], v[2]]
        })
        .collect();
    (m.blocks, ks)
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

fn shift_blocks(bs: &[(Pos, Block)], dx: i32, dy: i32, dz: i32) -> Vec<(Pos, Block)> {
    bs.iter().map(|&(p, b)| ([p[0]+dx, p[1]+dy, p[2]+dz], b)).collect()
}

fn shift_kicks(ks: &[Pos], dx: i32, dy: i32, dz: i32) -> Vec<Pos> {
    ks.iter().map(|&p| [p[0]+dx, p[1]+dy, p[2]+dz]).collect()
}

fn run_pilot(
    sim: &mut Sim,
    codes: [u8; 2],
    eng_b: &[(Pos, Block)],
    eng_k: &[Pos],
    ch_b: &[(Pos, Block)],
    ch_k: &[Pos],
    limit: usize,
    until: i32,
) -> (usize, usize, usize, i32) {
    // returns (eng_ok_cycles_blocks, ch_front_moved, bad_way, first_bad_t)
    let n_eng = eng_b.len();
    let mut blocks = Vec::with_capacity(n_eng + ch_b.len());
    blocks.extend_from_slice(eng_b);
    blocks.extend_from_slice(ch_b);
    let m = Machine { blocks: blocks.clone(), ..Machine::default() };
    if sim.start(&m, limit).is_err() { return (0, 0, 999, 0); }
    let mut at: HashMap<Pos, usize> = blocks.iter().enumerate().map(|(i, &(p, _))| (p, i)).collect();
    let mut zpos: Vec<i32> = blocks.iter().map(|&(p, _)| p[2]).collect();
    let z0 = zpos.clone();
    for &kp in eng_k.iter().chain(ch_k.iter()) {
        let Some(&i) = at.get(&kp) else { return (0, 0, 999, 0); };
        if let Block::Piston { sticky, face, .. } = blocks[i].1 {
            let _ = sim.push_event(Event { at: kp, block: codes[sticky as usize], data: [0, face] });
        }
    }
    let mut eng_mv = vec![0i32; n_eng];
    let mut ch_front_mv = vec![0i32; blocks.len() - n_eng];
    let mut bad_way = 0usize;
    let mut first_bad = -1i32;
    // Identify front layer of chain (min x of ch_b)
    let min_cx = ch_b.iter().map(|&(p, _)| p[0]).min().unwrap_or(0);
    for t in 0..until {
        if sim.tick().is_err() { return (0, 0, 999, t); }
        for s in sim.strokes() {
            if s.blocks.is_empty() { continue; }
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let moved: Vec<(Pos, usize)> = s.blocks.iter().filter_map(|p| at.remove(p).map(|i| (step(*p, way), i))).collect();
            for (np, i) in moved {
                at.insert(np, i);
                if way != SOUTH {
                    bad_way += 1;
                    if first_bad < 0 { first_bad = t; }
                } else {
                    zpos[i] = np[2];
                    if i < n_eng { eng_mv[i] += 1; } else { ch_front_mv[i - n_eng] += 1; }
                }
            }
        }
    }
    let want_dz = 4 * (until / 15);
    let eng_good = (0..n_eng).filter(|&i| zpos[i] - z0[i] >= want_dz - 1 && zpos[i] - z0[i] <= want_dz + 1).count();
    let ch_f_ids: Vec<usize> = (0..ch_b.len()).filter(|&i| ch_b[i].0[0] == min_cx).collect();
    let ch_f_good = ch_f_ids.iter().filter(|&&i| zpos[n_eng + i] - z0[n_eng + i] >= want_dz - 1).count();
    (eng_good, ch_f_good, bad_way, first_bad)
}

fn main() {
    let codes = kick_codes();
    let hook_dir = "/home/dryhb/Documents/MC/AI/Slimestone-killer/From_Pingu/Chains_work_code/chains_joined_restart/join/A/hook";
    let ch_dir = "/home/dryhb/Documents/MC/AI/Slimestone-killer/From_Pingu/chain_starting_engines/adapted_chains";

    let engines = [
        ("e48", format!("{hook_dir}/eng_e48.txt"), 15usize),
        ("e48m", format!("{hook_dir}/eng_e48m.txt"), 15usize),
        ("fm987", format!("{hook_dir}/eng_fm987.txt"), 16usize),
        ("fm987m", format!("{hook_dir}/eng_fm987m.txt"), 16usize),
    ];
    let chains = [
        ("new_13_straight_w1_PL14-40_b13", 15usize),
        ("new_11_diagonal_down_w1_PL14-38_b13", 15usize),
        ("chain_4_w1_PL14-18_b13", 15usize),
    ];

    // 1. Verify standalone engines!
    let mut sim = Sim::new();
    for (en, ep, pl) in &engines {
        let (eb, ek) = load_eng(ep);
        let (eg, _, bw, _) = run_pilot(&mut sim, codes, &eb, &ek, &[], &[], *pl, 60);
        println!("STANDALONE ENGINE {en:6} PL{pl}: {eg}/{} blocks OK, bad_way={bw}", eb.len());
    }

    // 2. Pilot A (Engine pulls chain, ZERO extra blocks, 60 gt, ALL 5 engine phases!) & Pilot B (Chain starts resting engine, ZERO engine kicks!)
    let phases = [0i32, 3, 6, 9, 12];
    for (cn, _) in &chains {
        let (cb, ck) = load_chain(&format!("{ch_dir}/{cn}"));
        let min_cx = cb.iter().map(|&(p, _)| p[0]).min().unwrap();
        let f_cnt = cb.iter().filter(|&&(p, _)| p[0] == min_cx).count();
        let f_mid_y = cb.iter().filter(|&&(p, _)| p[0] == min_cx).map(|&(p, _)| p[1]).sum::<i32>() / f_cnt as i32;
        let f_max_z = cb.iter().filter(|&&(p, _)| p[0] == min_cx).map(|&(p, _)| p[2]).max().unwrap();
        let ch_set: HashSet<Pos> = cb.iter().map(|&(p, _)| p).collect();

        println!("\n=== PILOT (5-phase, 0-add): {cn} (front x={min_cx} y~{f_mid_y} max_z={f_max_z}, front_blocks={f_cnt}) ===");
        for (en, ep, pl) in &engines {
            let (eb0, ek0) = load_eng(ep);
            let e_n = eb0.len();
            let mut best_hook = (0usize, 0usize, (0,0,0), 0i32, 999usize);
            let mut best_start = (0usize, (0,0,0), 0i32);

            for &ph in &phases {
                // Advance standalone engine by `ph` ticks!
                let (eb, ek) = if ph == 0 {
                    (eb0.clone(), ek0.clone())
                } else {
                    // Record state after ph ticks (only use if no moving blocks — wait, pistons are idle at t%3==0? check!)
                    let mut s = Sim::new();
                    let m = Machine { blocks: eb0.clone(), ..Machine::default() };
                    s.start(&m, *pl).unwrap();
                    let at0: HashMap<Pos, Block> = eb0.iter().copied().collect();
                    for &kp in &ek0 {
                        if let Block::Piston { sticky, face, .. } = at0[&kp] {
                            let _ = s.push_event(Event { at: kp, block: codes[sticky as usize], data: [0, face] });
                        }
                    }
                    for _ in 0..ph { s.tick().unwrap(); }
                    let mut bvec = Vec::new();
                    for c in s.cells() {
                        if c.moving.is_none() { bvec.push((c.at, c.block)); }
                    }
                    // skip if any moving blocks; engines at t%3==0 are still resting between moves!
                    if bvec.len() != e_n { continue; }
                    // collect pending events as kicks? Use ek via update? Simply test start with cells+ticks+events!
                    (bvec, vec![])
                };
                if ph > 0 { continue; } // keep exact phase 0 kicks; instead shift chain phase via `ph`!
                let e_min_z = eb.iter().map(|&(p, _)| p[2]).min().unwrap();
                let e_mid_x = eb.iter().map(|&(p, _)| p[0]).sum::<i32>() / e_n as i32;
                let e_mid_y = eb.iter().map(|&(p, _)| p[1]).sum::<i32>() / e_n as i32;

                let mut offsets = Vec::new();
                for ox in -6..=6 {
                    for oy in -6..=6 {
                        for oz in -6..=4 {
                            let dx = (min_cx - e_mid_x) + ox;
                            let dy = (f_mid_y - e_mid_y) + oy;
                            let dz = (f_max_z - e_min_z) + oz;
                            let mut overlap = false;
                            let mut touch = false;
                            for &(p, _) in &eb {
                                let q = [p[0]+dx, p[1]+dy, p[2]+dz];
                                if ch_set.contains(&q) { overlap = true; break; }
                                for d in STEP {
                                    if ch_set.contains(&[q[0]+d[0], q[1]+d[1], q[2]+d[2]]) { touch = true; }
                                }
                            }
                            if !overlap && touch {
                                offsets.push((dx, dy, dz));
                            }
                        }
                    }
                }
                let eb_r = &eb;
                let ek_r = &ek;
                let cb_r = &cb;
                let ck_r = &ck;
                let off_r = &offsets;
                let pl_v = *pl;
                let n_th = 6;
                let results: Vec<_> = std::thread::scope(|s| {
                    (0..n_th).map(|th| {
                        s.spawn(move || {
                            let mut sim = Sim::new();
                            let mut bh = (0usize, 0usize, (0,0,0), 999usize);
                            let mut bs = (0usize, (0,0,0));
                            for (idx, &(dx, dy, dz)) in off_r.iter().enumerate() {
                                if idx % n_th != th { continue; }
                                let seb = shift_blocks(eb_r, dx, dy, dz);
                                let sek = shift_kicks(ek_r, dx, dy, dz);
                                let (eg, fg, bw, _) = run_pilot(&mut sim, codes, &seb, &sek, cb_r, ck_r, pl_v, 60);
                                if (eg == e_n && fg > bh.1) || (eg == e_n && fg == bh.1 && bw < bh.3) || (bh.0 < e_n && eg + fg > bh.0 + bh.1) {
                                    bh = (eg, fg, (dx, dy, dz), bw);
                                }
                                let (eg2, _, _, _) = run_pilot(&mut sim, codes, &seb, &[], cb_r, ck_r, pl_v, 60);
                                if eg2 > bs.0 {
                                    bs = (eg2, (dx, dy, dz));
                                }
                            }
                            (bh, bs)
                        })
                    }).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect()
                });
                for (bh, bs) in results {
                    if (bh.0 == e_n && bh.1 > best_hook.1) || (bh.0 == e_n && bh.1 == best_hook.1 && bh.3 < best_hook.4) || (best_hook.0 < e_n && bh.0 + bh.1 > best_hook.0 + best_hook.1) {
                        best_hook = (bh.0, bh.1, bh.2, ph, bh.3);
                    }
                    if bs.0 > best_start.0 {
                        best_start = (bs.0, bs.1, ph);
                    }
                }
            }
            println!(
                "  {en:6} PL{pl} | HOOK(0-add): eng={:2}/{e_n} front={:2}/{f_cnt} bw={:2} off={:?} | START(resting eng): eng={:2}/{e_n} off={:?}",
                best_hook.0, best_hook.1, best_hook.4, best_hook.2, best_start.0, best_start.1
            );
        }
    }
}
