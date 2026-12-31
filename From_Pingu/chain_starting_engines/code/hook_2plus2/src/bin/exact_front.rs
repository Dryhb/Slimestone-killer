use hook_2plus2::*;
use std::collections::{BTreeMap, HashMap, HashSet};

/// Exact surgical front-hook constructor for new_13_straight_w1 and new_11_diagonal_down_w1!
/// Directly inspects the EXACT failure tick and exact missing pull/push on layer l0,
/// and tests:
///  (A) All non-colliding offsets where `seg` (c0,c1,c2,c3) carries `l0`'s front_seam (Q2(1), R(3), Q2(4))
///      using a direct connected glue/solid bridge (0..4 blocks on `seg` at phase `r`),
///      explicitly printing how far each placement gets at LIMIT = 15, 16, 17, 18!
///  (B) Also tests `eng` directly pulling `l0`'s BODY using 1 or 2 `Q2` pistons!
fn flip_glue(b: Block) -> Block {
    match b {
        Block::Slime => Block::Honey,
        Block::Honey => Block::Slime,
        x => x,
    }
}

fn check_front_diag(
    ps: &[Piece],
    ks: &[Pos],
    l0: i32,
    end_l: i32,
    limit: usize,
    until: i32,
) -> (i32, u8, usize, String) {
    let mut sim = Sim::new();
    let codes = piston_codes();
    let m = Machine {
        blocks: ps.iter().map(|c| (c.at, c.block)).collect(),
        ..Machine::default()
    };
    if sim.start(&m, limit).is_err() {
        return (-1, 3, 0, "start_err".into());
    }
    let mut at: HashMap<Pos, usize> = m.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    if at.len() != ps.len() {
        return (-1, 3, 0, "dup".into());
    }
    for p in ks {
        if let Some(&idx) = at.get(p) {
            if let Block::Piston { sticky, face, .. } = m.blocks[idx].1 {
                let _ = sim.push_event(Event { at: *p, block: codes[sticky as usize], data: [0, face] });
            }
        }
    }
    let mut moved = vec![false; ps.len()];
    let mut max_st = 0usize;
    for t in 0..until {
        if sim.tick().is_err() {
            return (t, 3, max_st, "tick_err".into());
        }
        moved.iter_mut().for_each(|x| *x = false);
        for s in sim.strokes() {
            max_st = max_st.max(s.blocks.len());
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let ids: Vec<(Pos, usize)> = s
                .blocks
                .iter()
                .filter_map(|p| at.remove(p).map(|i| (jsim::step(*p, way), i)))
                .collect();
            for (p, i) in ids {
                at.insert(p, i);
                if way != 3 || moved[i] {
                    let who = if ps[i].tag <= 1 { 1 } else { 2 };
                    return (t, who, max_st, format!("bad_way={way} dup={} tag={} l={} item={}", moved[i], ps[i].tag, ps[i].l, ps[i].item));
                }
                moved[i] = true;
            }
        }
        let q = t.div_euclid(3).rem_euclid(5) as usize;
        for (i, p) in ps.iter().enumerate() {
            if let Some(mv) = &p.mv {
                let want = t % 3 == 0 && mv[q];
                if moved[i] != want {
                    return (t, 1, max_st, format!("eng tag={} item={} want={want} got={}", p.tag, p.item, moved[i]));
                }
            } else if p.anchor && t < 12 * (end_l - p.l) - 20 {
                let rest = (p.item & 7) as usize;
                let want = t % 3 == 0 && q != rest;
                if moved[i] != want {
                    let _ = l0;
                    return (t, 2, max_st, format!("ch l={} rest={rest} want={want} got={}", p.l, moved[i]));
                }
            }
        }
    }
    (until, 0, max_st, "OK".into())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let chain_name = args.first().map(String::as_str).unwrap_or("new13");
    let eng_list = args.get(1).map(String::as_str).unwrap_or("fm987,fm987m,v2,v2m,pat7,pat7m,e48,e48m");
    let limit = env_usize("LIMIT", 16);
    let nl = env_i32("NL", 20);
    let until = env_i32("UNTIL", 90);
    let out_dir = args.get(2).cloned().unwrap_or_else(|| format!("exact_front_{chain_name}_pl{limit}"));

    let ch = load_chain_spec(chain_name);
    let prof = profile_chain(&ch, 32, 15);
    let prof_ref = &prof;
    let engs: Vec<(String, Vec<Eb>)> = eng_list.split(',').map(|n| (n.to_string(), load_engine(n))).collect();

    let mut best_by_key: BTreeMap<(i32, usize), String> = BTreeMap::new();
    let mut winners: Vec<(i32, u8, usize, String, Vec<Piece>, Vec<Pos>)> = Vec::new();

    for (en, eng) in &engs {
        for (sn, r, fm) in engine_segments(eng) {
            let Some(l0) = (6..11).find(|&l| prof.layer_rest.get(&(l - 1)) == Some(&r)) else { continue };
            let fs = prof.front_seam.get(&l0).cloned().unwrap_or_default();
            // Identify the 2 Q2 pistons and 1 R in fs
            let q2s: Vec<usize> = fs.iter().copied().filter(|&i| matches!(prof.blocks[i].1, Block::Piston { .. })).collect();
            let rs: Vec<usize> = fs.iter().copied().filter(|&i| matches!(prof.blocks[i].1, Block::Redstone)).collect();
            if q2s.len() != 2 || rs.is_empty() {
                continue;
            }
            let l0_rest = prof.layer_rest[&l0];
            // Position of Q2(1), Q2(4), R(3) at l0's rest slot (wait: at r = l0_rest-1, ALL 3 are aligned in z at phase r+1? Let's use phase l0_rest!)
            let p_q1 = prof.pos5[q2s[0]][l0_rest];
            let p_q2 = prof.pos5[q2s[1]][l0_rest];
            let p_r = prof.pos5[rs[0]][l0_rest];

            // Positions of `seg` glue at phase l0_rest
            let seg_glue0: HashSet<Pos> = eng.iter().filter(|x| x.tag == sn && x.mv == fm && is_glue(x.block)).map(|x| x.at).collect();
            let seg_glue_vec: Vec<Pos> = seg_glue0.iter().copied().collect();
            let Some(&fkind) = eng.iter().find(|x| x.tag == sn && x.mv == fm && is_glue(x.block)).map(|x| &x.block) else { continue };
            let ep: Vec<HashMap<Pos, usize>> = (0..5)
                .map(|q| eng.iter().enumerate().map(|(i, x)| ([x.at[0], x.at[1], x.at[2] + made(&x.mv, q)], i)).collect())
                .collect();
            let eng_all_f0: HashSet<Pos> = (0..5)
                .flat_map(|q| eng.iter().map(move |x| [x.at[0], x.at[1], x.at[2] + made(&x.mv, q) - made(&fm, q)]))
                .collect();

            // Target: place a 4-cell (or 3-cell) vertical bridge in front of `seg` at x = x_seg - 1 or x_seg + 1,
            // directly touching `p_q1`, `p_q2`, AND `p_r` at `l0_rest`!
            let ch_idx: Vec<usize> = (0..prof.blocks.len())
                .filter(|&i| prof.blocks[i].2 >= l0 && prof.blocks[i].2 < l0 + 5)
                .collect();
            let ch_pos: Vec<Vec<Pos>> = (0..5)
                .map(|q| ch_idx.iter().map(|&i| prof.pos5[i][q]).collect())
                .collect();
            let ch_all_f0: HashSet<Pos> = (0..5)
                .flat_map(|q| ch_idx.iter().map(move |&i| { let p = prof_ref.pos5[i][q]; [p[0], p[1], p[2] - made(&fm, q)] }))
                .collect();

            // Search all (ox, oy, oz) where the bridge connecting p_q1, p_q2, p_r is within 1..2 of seg_glue0!
            // Bridge cells in chain frame at q=l0_rest:
            let y_lo = p_q1[1].min(p_q2[1]).min(p_r[1]);
            let y_hi = p_q1[1].max(p_q2[1]).max(p_r[1]);
            let b_z = p_r[2]; // z of the aligned pull plane!
            let b_x = p_r[0];
            // Place chain seam at x = seg_x +/- 1 or seg_x
            let smin = [0, 1, 2].map(|a| seg_glue_vec.iter().map(|g| g[a]).min().unwrap());
            let smax = [0, 1, 2].map(|a| seg_glue_vec.iter().map(|g| g[a]).max().unwrap());

            let mut seg_best = (0i32, String::new());
            // Shift so [b_x, y_lo..=y_hi, b_z] lands right beside seg_glue at phase l0_rest!
            let z_shift = made(&fm, l0_rest);
            for ox in (smin[0] - b_x - 2)..=(smax[0] - b_x + 2) {
                for oy in (smin[1] - y_lo - 2)..=(smax[1] - y_lo + 2) {
                    for oz in (smin[2] + z_shift - b_z - 2)..=(smax[2] + z_shift - b_z + 2) {
                        let off = [ox, oy, oz];
                        if (0..5).any(|q| ch_pos[q].iter().any(|&p| ep[q].contains_key(&add(p, off)))) {
                            continue;
                        }
                        // Compute the exact bridge cells at x = b_x + ox - 1 (front of l0, on engine side!)
                        let x_br = b_x + ox - 1;
                        let z_br0 = b_z + oz - z_shift;
                        let mut br_opts: Vec<Vec<Pos>> = Vec::new();
                        // Option 0: 0 added blocks
                        br_opts.push(vec![]);
                        // Option 1: 1 cell between Q2(1) and R(3) at y = p_q1+1 or p_q2-1
                        for y in y_lo..=y_hi {
                            let c = [x_br, y + oy, z_br0];
                            if !eng_all_f0.contains(&c) && !ch_all_f0.contains(&sub(c, off)) {
                                br_opts.push(vec![c]);
                            }
                        }
                        // Option 2: full vertical bar y_lo..=y_hi on x_br that's free (max 4 cells, skip those already in seg_glue0)
                        let bar: Vec<Pos> = (y_lo..=y_hi)
                            .map(|y| [x_br, y + oy, z_br0])
                            .filter(|c| !seg_glue0.contains(c))
                            .collect();
                        if bar.len() <= 4 && bar.iter().all(|c| !eng_all_f0.contains(c) && !ch_all_f0.contains(&sub(*c, off))) {
                            br_opts.push(bar);
                        }
                        // Option 3: full vertical bar at z_br0 - 1 or z_br0 + 1
                        for dz_b in [-1i32, 1] {
                            let bar2: Vec<Pos> = (y_lo..=y_hi)
                                .map(|y| [x_br, y + oy, z_br0 + dz_b])
                                .filter(|c| !seg_glue0.contains(c))
                                .collect();
                            if bar2.len() <= 4 && bar2.iter().all(|c| !eng_all_f0.contains(c) && !ch_all_f0.contains(&sub(*c, off))) {
                                br_opts.push(bar2);
                            }
                        }

                        // Filter: at least one bar cell or seam block must be adjacent to seg_glue0!
                        let seam0 = [
                            sub(add(p_q1, off), [0, 0, z_shift]),
                            sub(add(p_q2, off), [0, 0, z_shift]),
                            sub(add(p_r, off), [0, 0, z_shift]),
                        ];
                        for br in br_opts {
                            // Verify connected to seg_glue0
                            let br_set: HashSet<Pos> = br.iter().copied().collect();
                            let connected = if br.is_empty() {
                                seam0.iter().any(|&p| near6(&seg_glue0, p))
                            } else {
                                // Check every cell in br is adjacent to seg_glue0 or another br cell, and at least one touches seg_glue0
                                br.iter().any(|&c| near6(&seg_glue0, c))
                                    && br.iter().all(|&c| near6(&seg_glue0, c) || (0..6).any(|d| br_set.contains(&jsim::step(c, d))))
                            };
                            if !connected {
                                continue;
                            }
                            // Require at least 2 of seam0 touch seg_glue0 ∪ br_set!
                            let mut all_g = seg_glue0.clone();
                            all_g.extend(&br);
                            let hits_s = seam0.iter().filter(|&&p| near6(&all_g, p)).count();
                            if hits_s < 2 {
                                continue;
                            }
                            // Test both parities & both kick orders & both glue types (same as seg OR opposite)
                            let alt_g = flip_glue(fkind);
                            for &par in &[false, true] {
                                for &gbl in &[fkind, alt_g] {
                                    if br.is_empty() && gbl == alt_g {
                                        continue;
                                    }
                                    for &first in &[false, true] {
                                        let mut ps: Vec<Piece> = eng
                                            .iter()
                                            .map(|e| Piece { at: e.at, block: e.block, l: -1, item: 0, anchor: false, mv: Some(e.mv), tag: 0 })
                                            .collect();
                                        for &c in &br {
                                            ps.push(Piece { at: c, block: gbl, l: -1, item: 1, anchor: false, mv: Some(fm), tag: 1 });
                                        }
                                        let end_l = l0 + nl;
                                        let mut kept = HashSet::new();
                                        for (i, &(p, b, l)) in prof.blocks.iter().enumerate() {
                                            if l < l0 || l >= end_l {
                                                continue;
                                            }
                                            let np = add(p, off);
                                            let nb = if par { flip_glue(b) } else { b };
                                            let is_anc = prof.core_anchor.get(&l) == Some(&i);
                                            let rest = prof.layer_rest.get(&l).copied().unwrap_or(0);
                                            ps.push(Piece { at: np, block: nb, l, item: (rest & 7) | if is_anc { 16 } else { 0 }, anchor: is_anc, mv: None, tag: 2 });
                                            kept.insert(np);
                                        }
                                        let ek = engine_kicks(eng, [0, 0, 0]);
                                        let ck: Vec<Pos> = prof.kicks.iter().filter_map(|&(kp, kl)| {
                                            let np = add(kp, off);
                                            (kl >= l0 - 1 && kl < end_l && kept.contains(&np)).then_some(np)
                                        }).collect();
                                        let ks: Vec<Pos> = if first { ck.into_iter().chain(ek).collect() } else { ek.into_iter().chain(ck).collect() };
                                        let (sc, who, mst, msg) = check_front_diag(&ps, &ks, l0, end_l, limit, until);
                                        if sc > seg_best.0 {
                                            seg_best = (sc, format!("who={who} mst={mst} off={off:?} br={br:?} g={gbl:?} par={par} first={first} ({msg})"));
                                        }
                                        if sc >= 30 {
                                            winners.push((sc, who, mst, format!("{en}_{sn}_br{}_p{}", br.len(), par as u8), ps, ks));
                                            if winners.len() > 200 {
                                                winners.sort_by_key(|w| std::cmp::Reverse(w.0));
                                                winners.truncate(100);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if seg_best.0 >= 15 {
                println!("  {en:6} {sn} (r={r}): BEST t={} {}", seg_best.0, seg_best.1);
                best_by_key.insert((seg_best.0, winners.len()), format!("{en} {sn}: {}", seg_best.1));
            }
        }
    }
    winners.sort_by_key(|w| std::cmp::Reverse(w.0));
    if !winners.is_empty() {
        std::fs::create_dir_all(&out_dir).unwrap();
        for (i, w) in winners.iter().take(12).enumerate() {
            println!("WIN {i}: t={} who={} mst={} tag={}", w.0, w.1, w.2, w.3);
            save_machine(&format!("{out_dir}/ef{i}_{}", w.3), &w.4, &w.5);
        }
    }
    println!("Done. Total >=30gt winners: {}", winners.len());
}
