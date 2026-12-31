use hook_2plus2::*;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// Deep evolutionary repair of a saved front hook (or rear hook / closed loop).
/// Key upgrades over front.rs:
/// 1. Can add/remove/change blocks on ANY engine segment (inheriting that segment's `mv`!),
///    not just the single seam segment.
/// 2. Can add/remove/change blocks on chain layers l0 AND l0+1.
/// 3. Can toggle/drop ANY subset of l0's blocks (mask up to 8 seam/edge blocks) AND keep l0-1 blocks.
/// 4. Does NOT penalize block count when score < until (pure neutral drift + SA to cross 2-block bridges!).
/// 5. Mutates offset (x,y,z) and phase/glue parity and kick order freely.
#[derive(Clone)]
struct State {
    score: i32,
    who: u8,
    moves: i32,
    max_st: usize,
    // engine added blocks: (world_pos_relative_to_eng, block, seg_mv_index)
    add_e: Vec<(Pos, Block, usize)>,
    // chain added blocks: (world_pos_relative_to_chain, block, layer)
    add_c: Vec<(Pos, Block, i32)>,
    // indices into orig_front_seam_chain to DROP
    drop_mask: u16,
    off: Pos,
    par: bool,
    first: bool,
    mix: u64,
}

fn flip_glue(b: Block) -> Block {
    match b {
        Block::Slime => Block::Honey,
        Block::Honey => Block::Slime,
        x => x,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("Usage: polish INPUT_PREFIX OUT_PREFIX [SECS] [THREADS]");
        return;
    }
    let in_prefix = &args[0];
    let out_prefix = &args[1];
    let secs: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(90);
    let threads: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(6).min(6);
    let limit = env_usize("LIMIT", 16);
    let until = env_i32("UNTIL", 150);
    let max_add_e = env_usize("MAX_E", 7);
    let max_add_c = env_usize("MAX_C", 7);
    let max_l = env_i32("MAX_L", 22);
    let mode_rear = env_usize("REAR", 0) != 0;

    let (base_ps, base_ks) = load_machine(in_prefix);
    let codes = piston_codes();

    // Separate engine vs chain
    let eng_tag_lo = if mode_rear { 3 } else { 0 };
    let eng_tag_hi = if mode_rear { 4 } else { 1 };
    let eng_core: Vec<Piece> = base_ps
        .iter()
        .filter(|p| p.tag == eng_tag_lo)
        .cloned()
        .collect();
    let eng_add_orig: Vec<Piece> = base_ps
        .iter()
        .filter(|p| p.tag == eng_tag_hi)
        .cloned()
        .collect();
    let mut chain_orig: Vec<Piece> = base_ps
        .iter()
        .filter(|p| p.tag == 2)
        .cloned()
        .collect();
    let l_lo = chain_orig.iter().map(|p| p.l).min().unwrap();
    let l_hi = chain_orig.iter().map(|p| p.l).max().unwrap();
    if !mode_rear {
        chain_orig.retain(|p| p.l < l_lo + max_l);
    } else {
        chain_orig.retain(|p| p.l > l_hi - max_l);
    }
    let ch_lo = chain_orig.iter().map(|p| p.l).min().unwrap();
    let ch_hi = chain_orig.iter().map(|p| p.l).max().unwrap();
    let seam_l = if mode_rear { ch_hi } else { ch_lo };

    // Run engine alone for 15 gt to learn exact mv[0..5] of every engine core block!
    let mut eng_mvs: Vec<[bool; 5]> = vec![[false; 5]; eng_core.len()];
    {
        let mut sim = Sim::new();
        let m = Machine {
            blocks: eng_core.iter().map(|p| (p.at, p.block)).collect(),
            ..Machine::default()
        };
        sim.start(&m, limit.max(20)).expect("engine standalone");
        let mut at: HashMap<Pos, usize> = m.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
        for kp in &base_ks {
            if let Some(&idx) = at.get(kp) {
                if let Block::Piston { sticky, face, .. } = m.blocks[idx].1 {
                    let _ = sim.push_event(Event { at: *kp, block: codes[sticky as usize], data: [0, face] });
                }
            }
        }
        for t in 0..15 {
            let _ = sim.tick();
            for s in sim.strokes() {
                let way = if s.extends { s.face } else { s.face ^ 1 };
                let ids: Vec<(Pos, usize)> = s.blocks.iter().filter_map(|p| at.remove(p).map(|i| (jsim::step(*p, way), i))).collect();
                for (p, i) in ids {
                    at.insert(p, i);
                    eng_mvs[i][(t / 3) as usize] = true;
                }
            }
        }
    }
    // Unique move masks on engine
    let mut mvs_uniq: Vec<[bool; 5]> = Vec::new();
    let mut eng_glue_by_mv: Vec<Vec<(Pos, Block)>> = Vec::new();
    for (i, p) in eng_core.iter().enumerate() {
        let mv = eng_mvs[i];
        let mi = if let Some(pos) = mvs_uniq.iter().position(|x| *x == mv) {
            pos
        } else {
            mvs_uniq.push(mv);
            eng_glue_by_mv.push(Vec::new());
            mvs_uniq.len() - 1
        };
        if is_glue(p.block) {
            eng_glue_by_mv[mi].push((p.at, p.block));
        }
    }
    // Only keep mv indices that have glue blocks
    let valid_mvs: Vec<usize> = (0..mvs_uniq.len()).filter(|&i| !eng_glue_by_mv[i].is_empty()).collect();
    // Initial add_e from eng_add_orig
    let mut init_add_e: Vec<(Pos, Block, usize)> = Vec::new();
    for p in &eng_add_orig {
        // Attach to nearest valid mv glue
        let best_mi = valid_mvs
            .iter()
            .copied()
            .min_by_key(|&mi| {
                eng_glue_by_mv[mi]
                    .iter()
                    .map(|&(g, _)| (g[0] - p.at[0]).abs() + (g[1] - p.at[1]).abs() + (g[2] - p.at[2]).abs())
                    .min()
                    .unwrap_or(99)
            })
            .unwrap_or(0);
        init_add_e.push((p.at, p.block, best_mi));
    }

    // Separate seam layer droppable candidates (pistons + redstone on seam_l)
    let drop_cands: Vec<usize> = (0..chain_orig.len())
        .filter(|&i| chain_orig[i].l == seam_l && (chain_orig[i].item & 32 != 0 || matches!(chain_orig[i].block, Block::Redstone | Block::Piston { .. })))
        .collect();
    let ch_glue_seam: Vec<(Pos, Block, i32)> = chain_orig
        .iter()
        .filter(|p| (p.l == seam_l || p.l == seam_l + if mode_rear { -1 } else { 1 }) && is_glue(p.block))
        .map(|p| (p.at, p.block, p.l))
        .collect();

    // Kicks separated into engine vs chain
    let eng_pos_set: HashSet<Pos> = eng_core.iter().chain(&eng_add_orig).map(|p| p.at).collect();
    let ch_pos_set: HashSet<Pos> = chain_orig.iter().map(|p| p.at).collect();
    let ek_base: Vec<Pos> = base_ks.iter().copied().filter(|k| eng_pos_set.contains(k)).collect();
    let ck_base: Vec<Pos> = base_ks.iter().copied().filter(|k| ch_pos_set.contains(k)).collect();

    // Build helper
    let build = |st: &State| -> Option<(Vec<Piece>, Vec<Pos>)> {
        let mut ps: Vec<Piece> = Vec::with_capacity(eng_core.len() + st.add_e.len() + chain_orig.len() + st.add_c.len());
        for (i, p) in eng_core.iter().enumerate() {
            let mut q = p.clone();
            q.mv = Some(eng_mvs[i]);
            ps.push(q);
        }
        for &(pos, bl, mi) in &st.add_e {
            ps.push(Piece {
                at: pos,
                block: bl,
                l: if mode_rear { -2 } else { -1 },
                item: 1,
                anchor: false,
                mv: Some(mvs_uniq[mi]),
                tag: eng_tag_hi,
            });
        }
        let mut dropped: HashSet<usize> = HashSet::new();
        for (k, &idx) in drop_cands.iter().enumerate() {
            if k < 16 && (st.drop_mask >> k) & 1 == 1 {
                dropped.insert(idx);
            }
        }
        let mut kept_ch: HashSet<Pos> = HashSet::new();
        for (i, p) in chain_orig.iter().enumerate() {
            if dropped.contains(&i) {
                continue;
            }
            let mut q = p.clone();
            q.at = add(q.at, st.off);
            if st.par {
                q.block = flip_glue(q.block);
            }
            kept_ch.insert(q.at);
            ps.push(q);
        }
        for &(pos, bl, lay) in &st.add_c {
            let np = add(pos, st.off);
            ps.push(Piece {
                at: np,
                block: bl,
                l: lay,
                item: 256,
                anchor: false,
                mv: None,
                tag: 2,
            });
            kept_ch.insert(np);
        }
        let mut seen = HashSet::with_capacity(ps.len());
        if !ps.iter().all(|p| seen.insert(p.at)) {
            return None;
        }
        let ck: Vec<Pos> = ck_base.iter().map(|k| add(*k, st.off)).filter(|k| kept_ch.contains(k)).collect();
        let kicks = if st.mix > 0 {
            let mut rng = Rng(st.mix.wrapping_mul(0x9E3779B97F4A7C15) | 1);
            let (mut i, mut j) = (0, 0);
            let mut o = Vec::with_capacity(ek_base.len() + ck.len());
            while i < ek_base.len() || j < ck.len() {
                if j == ck.len() || (i < ek_base.len() && rng.n(ek_base.len() + ck.len() - i - j) < ek_base.len() - i) {
                    o.push(ek_base[i]);
                    i += 1;
                } else {
                    o.push(ck[j]);
                    j += 1;
                }
            }
            o
        } else if st.first {
            ck.into_iter().chain(ek_base.iter().copied()).collect()
        } else {
            ek_base.iter().copied().chain(ck).collect()
        };
        Some((ps, kicks))
    };

    let init = State {
        score: 0,
        who: 0,
        moves: 0,
        max_st: 0,
        add_e: init_add_e,
        add_c: vec![],
        drop_mask: 0,
        off: [0, 0, 0],
        par: false,
        first: false,
        mix: 0,
    };
    let mut sim0 = Sim::new();
    let (ps0, ks0) = build(&init).expect("init build");
    let q0 = fly_check(&mut sim0, codes, &ps0, &ks0, until, limit, ch_lo, ch_hi, mode_rear, !mode_rear, false);
    println!(
        "POLISH {in_prefix} (eng={}, ch={} [{ch_lo}..={ch_hi}], valid_mvs={}, drop_cands={}) INIT: t={} who={} mv={} mst={} LIMIT={limit} until={until}",
        eng_core.len(), chain_orig.len(), valid_mvs.len(), drop_cands.len(), q0.0, q0.1, q0.2, q0.3
    );

    let t0 = std::time::Instant::now();
    let best_t = AtomicUsize::new(q0.0.max(0) as usize);
    let best_t_ref = &best_t;
    let init_ref = &init;

    let results: Vec<State> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|th| {
                let mut cur = init.clone();
                cur.score = q0.0;
                cur.who = q0.1;
                cur.moves = q0.2;
                cur.max_st = q0.3;
                let build_ref = &build;
                let valid_mvs_ref = &valid_mvs;
                let eng_glue_ref = &eng_glue_by_mv;
                let ch_glue_ref = &ch_glue_seam;
                let drop_len = drop_cands.len().min(16);
                let mut rng = Rng(31337 * (th as u64 + 1) + 99991);
                scope.spawn(move || {
                    let mut sim = Sim::new();
                    let mut top = cur.clone();
                    let mut restarts = 0usize;
                    let mut since_imp = 0usize;
                    while t0.elapsed().as_secs() < secs {
                        let mut h = cur.clone();
                        let nmut = if rng.n(4) == 0 { 2 + rng.n(3) } else { 1 + rng.n(2) };
                        for _ in 0..nmut {
                            match rng.n(14) {
                                0..=4 => {
                                    // Add block on engine (ANY valid mv segment!)
                                    if h.add_e.len() >= max_add_e {
                                        continue;
                                    }
                                    let mi = valid_mvs_ref[rng.n(valid_mvs_ref.len())];
                                    // Choose parent glue from core OR existing add_e in same mi
                                    let mut glues: Vec<(Pos, Block)> = eng_glue_ref[mi].clone();
                                    for &(p, b, emi) in &h.add_e {
                                        if emi == mi && is_glue(b) {
                                            glues.push((p, b));
                                        }
                                    }
                                    if glues.is_empty() {
                                        continue;
                                    }
                                    let g = glues[rng.n(glues.len())];
                                    let np = jsim::step(g.0, rng.n(6) as u8);
                                    let bl = match rng.n(16) {
                                        0..=4 => g.1,
                                        5..=7 => Block::Glass,
                                        8..=10 => Block::Redstone,
                                        11..=12 => Block::Terracotta(2),
                                        _ => Block::Piston {
                                            sticky: rng.n(3) != 0,
                                            face: if rng.n(2) == 0 { 2 } else { 3 },
                                            extended: false,
                                        },
                                    };
                                    if !h.add_e.iter().any(|x| x.0 == np) {
                                        h.add_e.push((np, bl, mi));
                                    }
                                }
                                5..=7 => {
                                    // Add block on chain seam layers
                                    if h.add_c.len() >= max_add_c {
                                        continue;
                                    }
                                    let mut glues: Vec<(Pos, Block, i32)> = ch_glue_ref
                                        .iter()
                                        .map(|&(p, b, l)| (p, if h.par { flip_glue(b) } else { b }, l))
                                        .collect();
                                    for &(p, b, l) in &h.add_c {
                                        if is_glue(b) {
                                            glues.push((p, b, l));
                                        }
                                    }
                                    if glues.is_empty() {
                                        continue;
                                    }
                                    let g = glues[rng.n(glues.len())];
                                    let np = jsim::step(g.0, rng.n(6) as u8);
                                    let bl = match rng.n(16) {
                                        0..=4 => g.1,
                                        5..=7 => Block::Glass,
                                        8..=10 => Block::Redstone,
                                        11..=12 => Block::Terracotta(2),
                                        _ => Block::Piston {
                                            sticky: rng.n(3) != 0,
                                            face: if rng.n(2) == 0 { 2 } else { 3 },
                                            extended: false,
                                        },
                                    };
                                    if !h.add_c.iter().any(|x| x.0 == np) {
                                        h.add_c.push((np, bl, g.2));
                                    }
                                }
                                8 => {
                                    if !h.add_e.is_empty() {
                                        let i = rng.n(h.add_e.len());
                                        h.add_e.swap_remove(i);
                                    }
                                }
                                9 => {
                                    if !h.add_c.is_empty() {
                                        let i = rng.n(h.add_c.len());
                                        h.add_c.swap_remove(i);
                                    }
                                }
                                10 => {
                                    if rng.n(2) == 0 && !h.add_e.is_empty() {
                                        let i = rng.n(h.add_e.len());
                                        h.add_e[i].1 = match rng.n(6) {
                                            0 => Block::Slime,
                                            1 => Block::Honey,
                                            2 => Block::Glass,
                                            3 => Block::Redstone,
                                            4 => Block::Terracotta(2),
                                            _ => Block::Piston { sticky: rng.n(2) == 0, face: if rng.n(2) == 0 { 2 } else { 3 }, extended: false },
                                        };
                                    } else if !h.add_c.is_empty() {
                                        let i = rng.n(h.add_c.len());
                                        h.add_c[i].1 = match rng.n(6) {
                                            0 => Block::Slime,
                                            1 => Block::Honey,
                                            2 => Block::Glass,
                                            3 => Block::Redstone,
                                            4 => Block::Terracotta(2),
                                            _ => Block::Piston { sticky: rng.n(2) == 0, face: if rng.n(2) == 0 { 2 } else { 3 }, extended: false },
                                        };
                                    }
                                }
                                11 => {
                                    match rng.n(4) {
                                        0 => h.par = !h.par,
                                        1 => { h.first = !h.first; h.mix = 0; }
                                        2 => if drop_len > 0 { h.drop_mask ^= 1 << rng.n(drop_len); },
                                        _ => h.mix = 1 + rng.n(50000) as u64,
                                    }
                                }
                                12 => {
                                    if rng.n(3) == 0 {
                                        let ax = rng.n(3);
                                        let d = if rng.n(2) == 0 { 1 } else { -1 };
                                        let nval = h.off[ax] + d;
                                        if nval.abs() <= 2 {
                                            h.off[ax] = nval;
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                        let Some((ps, ks)) = build_ref(&h) else { continue };
                        let (sc, who, mv_n, mst) = fly_check(
                            &mut sim, codes, &ps, &ks, until, limit, ch_lo, ch_hi, mode_rear, !mode_rear, false,
                        );
                        h.score = sc;
                        h.who = who;
                        h.moves = mv_n;
                        h.max_st = mst;
                        since_imp += 1;

                        let better = (h.score, h.moves) > (cur.score, cur.moves);
                        let eq_ok = h.score == cur.score && rng.n(4) == 0;
                        let sa_ok = h.score + 6 >= cur.score && rng.n(40) == 0;
                        let win_slim = h.score == until && cur.score == until
                            && h.add_e.len() + h.add_c.len() <= cur.add_e.len() + cur.add_c.len();
                        if better || eq_ok || sa_ok || win_slim {
                            cur = h.clone();
                        }
                        let is_top = (h.score, h.moves) > (top.score, top.moves)
                            || (h.score == top.score && h.score == until && h.add_e.len() + h.add_c.len() < top.add_e.len() + top.add_c.len());
                        if is_top {
                            let prev = best_t_ref.fetch_max(h.score.max(0) as usize, Relaxed);
                            if (h.score.max(0) as usize) > prev {
                                println!(
                                    "  [th{th} {}s] NEW BEST t={} who={} mv={} mst={} add_e={} add_c={} off={:?} dm={} par={} mix={}",
                                    t0.elapsed().as_secs(), h.score, h.who, h.moves, h.max_st, h.add_e.len(), h.add_c.len(), h.off, h.drop_mask, h.par, h.mix
                                );
                            }
                            top = h;
                            since_imp = 0;
                        }
                        if since_imp > 3500 && top.score < until {
                            restarts += 1;
                            since_imp = 0;
                            if restarts % 3 == 0 {
                                cur = top.clone();
                            } else {
                                cur = init_ref.clone();
                                cur.score = q0.0;
                                cur.moves = q0.2;
                                // randomize offset slightly
                                cur.off = [(rng.n(3) as i32) - 1, (rng.n(3) as i32) - 1, (rng.n(3) as i32) - 1];
                            }
                        }
                    }
                    top
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });

    let mut res = results;
    res.sort_by_key(|h| (std::cmp::Reverse((h.score, h.moves)), h.add_e.len() + h.add_c.len()));
    let mut hist: BTreeMap<(i32, u8), usize> = BTreeMap::new();
    for h in &res {
        *hist.entry((h.score, h.who)).or_insert(0) += 1;
    }
    println!("POLISH DONE ({:?}): {:?}", t0.elapsed(), hist);
    for (i, h) in res.iter().take(3).enumerate() {
        println!(
            "  TOP {i}: t={} who={} mv={} mst={} off={:?} add_e={:?} add_c={:?} dm={} par={} first={} mix={}",
            h.score, h.who, h.moves, h.max_st, h.off, h.add_e, h.add_c, h.drop_mask, h.par, h.first, h.mix
        );
        if let Some((ps, ks)) = build(h) {
            save_machine(&format!("{out_prefix}_{i}"), &ps, &ks);
        }
    }
}
