use hook_2plus2::*;
use std::collections::{HashMap, HashSet};

fn flip_glue(b: Block) -> Block {
    match b {
        Block::Slime => Block::Honey,
        Block::Honey => Block::Slime,
        x => x,
    }
}

/// Exact surgical front-hook test:
/// Place `new13` / `new11` right beside an engine segment `seg` (`r`) using the EXACT
/// minimal layer-11 interface block pattern from the real chain:
///   relative to layer `l0`'s front_seam `R(3)` at `l0_rest - 2` (or exact `z` plane of `l0`'s `R(3)`!):
///   In `new13` (`L=12`, rest `q=3`), `11` rests at `q=2`, and at `q=0` (`t=15`):
///     12:Q2(1) at (12, 1, 29)  |  11:S at (11, 1, 29)
///     12:R(3)  at (12, 3, 29)  |  11:S at (11, 3, 29)
///     12:Q2(4) at (12, 4, 28)  |  11:S at (11, 4, 28), (11, 4, 29)
///   Here we compute those exact relative offsets dynamically from `prof`!
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let chain_name = args.first().map(String::as_str).unwrap_or("new13");
    let eng_list = args.get(1).map(String::as_str).unwrap_or("fm987,fm987m,v2,v2m,pat7,pat7m,e48,e48m");
    let limit = env_usize("LIMIT", 18);
    let nl = env_i32("NL", 22);
    let until = env_i32("UNTIL", 120);
    let out_dir = args.get(2).cloned().unwrap_or_else(|| format!("bridge_{chain_name}_pl{limit}"));
    let ch = load_chain_spec(chain_name);
    let prof = profile_chain(&ch, 34, 15);
    let codes = piston_codes();
    let engs: Vec<(String, Vec<Eb>)> = eng_list.split(',').map(|n| (n.to_string(), load_engine(n))).collect();

    // Verify exact layer 11 -> 12 glue cells in prof at each l0 in 6..11
    let mut hits: Vec<(i32, u8, usize, usize, String, Vec<Piece>, Vec<Pos>)> = Vec::new();
    let mut best_overall = (0i32, String::new());

    // Build exact candidate bridges from actual layer (l0-1) blocks that touch layer l0's front_seam!
    for (en, eng) in &engs {
        for (sn, r, fm) in engine_segments(eng) {
            let Some(l0) = (6..11).find(|&l| prof.layer_rest.get(&(l - 1)) == Some(&r)) else { continue };
            let r_prev = l0 - 1;
            let l0_rest = prof.layer_rest[&l0];
            // Find ALL blocks of r_prev (l0-1) that are glue or R moving with fm (`r`)
            let prev_body: Vec<Pos> = (0..prof.blocks.len())
                .filter(|&i| prof.blocks[i].2 == r_prev && (is_glue(prof.blocks[i].1) || matches!(prof.blocks[i].1, Block::Redstone)))
                .filter(|&i| prof.mv[i].iter().position(|&m| !m) == Some(r))
                .map(|i| prof.pos5[i][0]) // position at q=0!
                .collect();
            // Specifically the glue/R blocks of r_prev at x == r_prev that touch front_seam(l0) across ANY phase
            let fs = prof.front_seam.get(&l0).cloned().unwrap_or_default();
            let q_check = l0_rest;
            let fs_pts: Vec<Pos> = fs.iter().map(|&i| prof.pos5[i][q_check]).collect();
            let mut essential: Vec<Pos> = Vec::new();
            for &i in &(0..prof.blocks.len()).filter(|&i| prof.blocks[i].2 == r_prev && is_glue(prof.blocks[i].1)).collect::<Vec<_>>() {
                let p_q = prof.pos5[i][q_check];
                if fs_pts.iter().any(|&fp| (fp[0]-p_q[0]).abs()+(fp[1]-p_q[1]).abs()+(fp[2]-p_q[2]).abs() <= 1) {
                    essential.push(prof.pos5[i][0]);
                }
            }
            // Add the y-bridge cell between the two Q2s if missing
            let ys: Vec<i32> = essential.iter().map(|p| p[1]).collect();
            if ys.is_empty() { continue; }
            let y_lo = *ys.iter().min().unwrap();
            let y_hi = *ys.iter().max().unwrap();
            let z_ref = essential[0][2];
            let x_ref = essential[0][0];
            // Target minimal template in chain frame at q=0:
            // All cells of prev_body with y in y_lo..=y_hi and z in z_ref-1..=z_ref+1
            let mut tmpl: Vec<Pos> = Vec::new();
            for &p in &prev_body {
                if p[1] >= y_lo && p[1] <= y_hi && (p[2] - z_ref).abs() <= 1 {
                    tmpl.push(p);
                }
            }
            // Also include vertical bridge at (x_ref, y_lo..=y_hi, z_ref)
            for y in y_lo..=y_hi {
                let c = [x_ref, y, z_ref];
                if !tmpl.contains(&c) { tmpl.push(c); }
            }
            // Also include (x_ref, y_hi, z_ref - 1) and (x_ref, y_lo, z_ref - 1)
            for &p in &[ [x_ref, y_hi, z_ref-1], [x_ref, y_lo, z_ref-1], [x_ref, y_hi, z_ref+1] ] {
                if !tmpl.contains(&p) { tmpl.push(p); }
            }
            // Filter tmpl to at most 8 cells
            tmpl.sort(); tmpl.dedup();

            // Engine info in frame of `seg` at phase 0
            let ep: Vec<HashMap<Pos, usize>> = (0..5)
                .map(|q| eng.iter().enumerate().map(|(i, x)| ([x.at[0], x.at[1], x.at[2] + made(&x.mv, q)], i)).collect())
                .collect();
            let seg_g0: HashSet<Pos> = eng.iter().filter(|x| x.tag == sn && x.mv == fm && is_glue(x.block)).map(|x| x.at).collect();
            let Some(&fkind) = eng.iter().find(|x| x.tag == sn && x.mv == fm && is_glue(x.block)).map(|x| &x.block) else { continue };
            let eng_all_f0: HashSet<Pos> = (0..5)
                .flat_map(|q| eng.iter().map(move |x| [x.at[0], x.at[1], x.at[2] + made(&x.mv, q) - made(&fm, q)]))
                .collect();
            let ch_idx: Vec<usize> = (0..prof.blocks.len())
                .filter(|&i| prof.blocks[i].2 >= l0 && prof.blocks[i].2 < l0 + 5)
                .collect();
            let ch_pos: Vec<Vec<Pos>> = (0..5)
                .map(|q| ch_idx.iter().map(|&i| prof.pos5[i][q]).collect())
                .collect();

            // Now slide the chain so `tmpl` sits right ON TOP OF `seg_g0` (overlapping `seg_g0` as much as possible!)
            let mut seg_best = (0i32, String::new());
            let mut tested = 0usize;
            for &g in &seg_g0 {
                for &tp in &essential {
                    let off = sub(g, tp); // aligns tp (in chain frame q=0) directly onto g (in engine frame q=0)!
                    if (0..5).any(|q| ch_pos[q].iter().any(|&p| ep[q].contains_key(&add(p, off)))) {
                        continue;
                    }
                    // Compute needed added cells from `tmpl` (skipping those already in seg_g0)
                    let add_cells: Vec<Pos> = tmpl
                        .iter()
                        .map(|&p| add(p, off))
                        .filter(|p| !seg_g0.contains(p) && !eng_all_f0.contains(p))
                        .collect();
                    // Try subset: full `essential` only, and `essential + y-bridge`
                    let mut ess_cells: Vec<Pos> = essential
                        .iter()
                        .map(|&p| add(p, off))
                        .filter(|p| !seg_g0.contains(p) && !eng_all_f0.contains(p))
                        .collect();
                    // Add the vertical bridge cell(s) between y_lo and y_hi on g's x,z
                    let mut bridge_cells = ess_cells.clone();
                    for y in (y_lo + off[1])..=(y_hi + off[1]) {
                        let c = [x_ref + off[0], y, z_ref + off[2]];
                        if !seg_g0.contains(&c) && !eng_all_f0.contains(&c) && !bridge_cells.contains(&c) {
                            bridge_cells.push(c);
                        }
                    }
                    // Also try just `ess_cells` + (x, y_hi, z-1)
                    let mut alt_cells = bridge_cells.clone();
                    for &dc in &[[x_ref+off[0], y_hi+off[1], z_ref+off[2]-1], [x_ref+off[0], y_lo+off[1], z_ref+off[2]-1]] {
                        if !seg_g0.contains(&dc) && !eng_all_f0.contains(&dc) && !alt_cells.contains(&dc) {
                            alt_cells.push(dc);
                        }
                    }
                    ess_cells.sort(); ess_cells.dedup();
                    bridge_cells.sort(); bridge_cells.dedup();
                    alt_cells.sort(); alt_cells.dedup();

                    // Also try with the EXACT r_prev redstone block `R(2)`!
                    let r_prev_r: Vec<Pos> = (0..prof.blocks.len())
                        .filter(|&i| prof.blocks[i].2 == r_prev && matches!(prof.blocks[i].1, Block::Redstone))
                        .filter(|&i| prof.mv[i].iter().position(|&m| !m) == Some(r))
                        .map(|i| add(prof.pos5[i][0], off))
                        .filter(|p| !eng_all_f0.contains(p))
                        .collect();

                    let configs: Vec<(Vec<(Pos, Block)>, &str)> = vec![
                        (ess_cells.iter().map(|&p| (p, fkind)).collect(), "ess"),
                        (bridge_cells.iter().map(|&p| (p, fkind)).collect(), "br"),
                        (alt_cells.iter().map(|&p| (p, fkind)).collect(), "alt"),
                        (bridge_cells.iter().map(|&p| (p, fkind)).chain(r_prev_r.iter().map(|&p| (p, Block::Redstone))).collect(), "brR"),
                        (add_cells.iter().map(|&p| (p, fkind)).chain(r_prev_r.iter().map(|&p| (p, Block::Redstone))).collect(), "allR"),
                    ];
                    let alt_k = flip_glue(fkind);
                    for (ac, lbl) in configs {
                        if ac.len() > 7 { continue; }
                        // Deduplicate positions
                        let mut uniq = HashSet::new();
                        if !ac.iter().all(|a| uniq.insert(a.0)) { continue; }
                        // Ensure chain doesn't overlap ac
                        let ch_f0_hit = ac.iter().any(|&(c, _)| {
                            (0..5).any(|q| {
                                let cq = [c[0], c[1], c[2] + made(&fm, q)];
                                ch_pos[q].iter().any(|&p| add(p, off) == cq)
                            })
                        });
                        if ch_f0_hit { continue; }
                        for &par in &[false, true] {
                            let par_k = if par { alt_k } else { fkind };
                            let ac2: Vec<(Pos, Block)> = ac.iter().map(|&(p, b)| (p, if is_glue(b) { par_k } else { b })).collect();
                            for &use_own_g in &[false, true] {
                                let ac3 = if use_own_g { ac.clone() } else { ac2.clone() };
                                if use_own_g && !par { continue; }
                                tested += 1;
                                let mut ps: Vec<Piece> = eng
                                    .iter()
                                    .map(|e| Piece { at: e.at, block: e.block, l: -1, item: 0, anchor: false, mv: Some(e.mv), tag: 0 })
                                    .collect();
                                for &(c, b) in &ac3 {
                                    ps.push(Piece { at: c, block: b, l: -1, item: 1, anchor: false, mv: Some(fm), tag: 1 });
                                }
                                let end_l = l0 + nl;
                                let mut kept = HashSet::new();
                                for (i, &(p, b, l)) in prof.blocks.iter().enumerate() {
                                    if l < l0 || l >= end_l { continue; }
                                    let np = add(p, off);
                                    let nb = if par { flip_glue(b) } else { b };
                                    let is_anc = prof.core_anchor.get(&l) == Some(&i);
                                    let rest = prof.layer_rest.get(&l).copied().unwrap_or(0);
                                    ps.push(Piece { at: np, block: nb, l, item: (rest & 7) | if is_anc { 16 } else { 0 }, anchor: is_anc, mv: None, tag: 2 });
                                    kept.insert(np);
                                }
                                let mut sim = Sim::new();
                                let ek = engine_kicks(eng, [0, 0, 0]);
                                let ck: Vec<Pos> = prof.kicks.iter().filter_map(|&(kp, kl)| {
                                    let np = add(kp, off);
                                    (kl >= l0 - 1 && kl < end_l && kept.contains(&np)).then_some(np)
                                }).collect();
                                for &first in &[false, true] {
                                    let ks: Vec<Pos> = if first { ck.iter().chain(&ek).copied().collect() } else { ek.iter().chain(&ck).copied().collect() };
                                    let (sc, who, mv_n, mst) = fly_check(&mut sim, codes, &ps, &ks, until, limit, l0, end_l, false, true, false);
                                    if sc > seg_best.0 {
                                        seg_best = (sc, format!("who={who} mv={mv_n} mst={mst} lbl={lbl} add={} par={par} first={first} off={off:?}", ac3.len()));
                                    }
                                    if sc > best_overall.0 {
                                        best_overall = (sc, format!("{en} {sn} {}", seg_best.1));
                                    }
                                    if sc >= 30 {
                                        hits.push((sc, who, mst, ac3.len(), format!("{en}_{sn}_{lbl}_a{}_p{}", ac3.len(), par as u8), ps.clone(), ks));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if tested > 0 && seg_best.0 >= 15 {
                println!("  {en:6} {sn} (r={r}, l0={l0}, tested={tested}): BEST t={} {}", seg_best.0, seg_best.1);
            }
        }
    }

    hits.sort_by_key(|h| (std::cmp::Reverse(h.0), h.3, h.2));
    println!("OVERALL BEST: t={} {}", best_overall.0, best_overall.1);
    if !hits.is_empty() {
        std::fs::create_dir_all(&out_dir).unwrap();
        let mut seen = HashSet::new();
        let mut kept = 0;
        for h in hits {
            if !seen.insert(h.4.clone()) { continue; }
            println!("HIT {kept}: t={} who={} mst={} add={} tag={}", h.0, h.1, h.2, h.3, h.4);
            save_machine(&format!("{out_dir}/b{kept}_{}", h.4), &h.5, &h.6);
            kept += 1;
            if kept >= 12 { break; }
        }
    }
}
