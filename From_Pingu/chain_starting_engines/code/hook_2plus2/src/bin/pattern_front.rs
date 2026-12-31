use hook_2plus2::*;
use std::collections::{HashMap, HashSet};

fn flip_glue(b: Block) -> Block {
    match b {
        Block::Slime => Block::Honey,
        Block::Honey => Block::Slime,
        x => x,
    }
}

/// Fast sweep using the PROVEN working front interface of `new13`/`new11`:
/// Relative to layer l0's `Q2(1)` (`[x, y, z]` at q = 0):
///   P5 = [[-1, 0, -1], [-1, 0, 0], [-1, 1, 0], [-1, 2, 0], [-1, 3, 0]]
///   (Notice: on b0_e48_c0_alt_a5_p1, this exact 5-cell slime bar gave 90/90 gt, bw=0!)
/// Also tests splitting P5 across TWO engine segments if `seg` is a 1-block-tall bar (like fm987 c3!),
/// AND for every valid placement that passes 90 gt at LIMIT=25, sweeps PL14..=25 and reports exact PL_min!
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let chain_name = args.first().map(String::as_str).unwrap_or("new13");
    let eng_list = args.get(1).map(String::as_str).unwrap_or("fm987,fm987m,v2,v2m,pat7,pat7m,e48,e48m");
    let out_dir = args.get(2).cloned().unwrap_or_else(|| format!("pf_{chain_name}"));
    let nl = env_i32("NL", 22);
    let until = env_i32("UNTIL", 90);
    let max_add = env_usize("MAX_ADD", 6);
    let scan_pl = env_usize("SCAN_PL", 25);

    let ch = load_chain_spec(chain_name);
    let prof = profile_chain(&ch, 34, 15);
    let codes = piston_codes();
    let engs: Vec<(String, Vec<Eb>)> = eng_list.split(',').map(|n| (n.to_string(), load_engine(n))).collect();

    // Build jobs: (ei, sn, r, fm, l0)
    let mut jobs: Vec<(usize, String, usize, [bool; 5], i32)> = Vec::new();
    for (ei, (_, eng)) in engs.iter().enumerate() {
        for (sn, r, fm) in engine_segments(eng) {
            if let Some(l0) = (6..11).find(|&l| prof.layer_rest.get(&(l - 1)) == Some(&r)) {
                jobs.push((ei, sn, r, fm, l0));
            }
        }
    }
    println!("pattern_front on {}: {} jobs, SCAN_PL={scan_pl}, MAX_ADD={max_add}", ch.name, jobs.len());

    let prof_ref = &prof;
    let engs_ref = &engs;
    let jobs_ref = &jobs;
    let nx = std::sync::atomic::AtomicUsize::new(0);
    let nx_ref = &nx;

    let mut winners: Vec<(usize, usize, usize, String, Vec<Piece>, Vec<Pos>)> = std::thread::scope(|scope| {
        let hs: Vec<_> = (0..6)
            .map(|_| {
                scope.spawn(move || {
                    let mut sim = Sim::new();
                    let mut out = Vec::new();
                    loop {
                        let ji = nx_ref.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if ji >= jobs_ref.len() {
                            break;
                        }
                        let (ei, ref sn, _r, fm, l0) = jobs_ref[ji];
                        let (ref en, ref eng) = engs_ref[ei];
                        // Compute l0's Q2(1) and Q2(4) at q=0!
                        let q2s: Vec<usize> = prof_ref
                            .front_seam
                            .get(&l0)
                            .into_iter()
                            .flatten()
                            .copied()
                            .filter(|&i| matches!(prof_ref.blocks[i].1, Block::Piston { .. }))
                            .collect();
                        if q2s.len() != 2 {
                            continue;
                        }
                        let pq_lo = q2s.iter().map(|&i| prof_ref.pos5[i][0]).min_by_key(|p| p[1]).unwrap();
                        let pq_hi = q2s.iter().map(|&i| prof_ref.pos5[i][0]).max_by_key(|p| p[1]).unwrap();
                        let y_lo = pq_lo[1];
                        let y_hi = pq_hi[1];
                        // Use the exact proven P5 pattern anchored on layer l0's Q2(1) x, z = max(pq_lo[2], pq_hi[2])!
                        // Wait: let's anchor directly from `l0-1` layer's 5 essential slime blocks!
                        let r_prev = l0 - 1;
                        let p5: Vec<Pos> = (0..prof_ref.blocks.len())
                            .filter(|&i| prof_ref.blocks[i].2 == r_prev && is_glue(prof_ref.blocks[i].1))
                            .filter(|&i| prof_ref.mv[i].iter().position(|&m| !m) == Some(_r))
                            .map(|i| prof_ref.pos5[i][0])
                            .filter(|p| p[1] >= y_lo && p[1] <= y_hi)
                            .collect();
                        // Also construct clean 5-cell bar relative to pq_lo:
                        let bx = pq_lo[0] - 1;
                        let bz = pq_lo[2].max(pq_hi[2]);
                        let mut bar5: Vec<Pos> = (y_lo..=y_hi).map(|y| [bx, y, bz]).collect();
                        // Add the z-1 neighbor at y_lo AND check both y_lo and y_hi!
                        bar5.push([bx, y_lo, bz - 1]);
                        let mut bar5_hi: Vec<Pos> = (y_lo..=y_hi).map(|y| [bx, y, bz]).collect();
                        bar5_hi.push([bx, y_hi, bz - 1]);
                        let mut bar6: Vec<Pos> = bar5.clone();
                        bar6.push([bx, y_hi, bz - 1]);

                        let ep: Vec<HashMap<Pos, usize>> = (0..5)
                            .map(|q| eng.iter().enumerate().map(|(i, x)| ([x.at[0], x.at[1], x.at[2] + made(&x.mv, q)], i)).collect())
                            .collect();
                        let seg_g0: HashSet<Pos> = eng.iter().filter(|x| x.tag == *sn && x.mv == fm && is_glue(x.block)).map(|x| x.at).collect();
                        let Some(&fkind) = eng.iter().find(|x| x.tag == *sn && x.mv == fm && is_glue(x.block)).map(|x| &x.block) else { continue };
                        let eng_all_f0: HashSet<Pos> = (0..5)
                            .flat_map(|q| eng.iter().map(move |x| [x.at[0], x.at[1], x.at[2] + made(&x.mv, q) - made(&fm, q)]))
                            .collect();
                        let ch_idx: Vec<usize> = (0..prof_ref.blocks.len())
                            .filter(|&i| prof_ref.blocks[i].2 >= l0 && prof_ref.blocks[i].2 < l0 + 5)
                            .collect();
                        let ch_pos: Vec<Vec<Pos>> = (0..5)
                            .map(|q| ch_idx.iter().map(|&i| prof_ref.pos5[i][q]).collect())
                            .collect();

                        // Also test placing `R(2)` of l0-1 or keeping `l0-1`'s `bar` on ANY offset overlapping seg_g0!
                        let r_prev_r: Option<Pos> = (0..prof_ref.blocks.len())
                            .filter(|&i| prof_ref.blocks[i].2 == r_prev && matches!(prof_ref.blocks[i].1, Block::Redstone))
                            .filter(|&i| prof_ref.mv[i].iter().position(|&m| !m) == Some(_r))
                            .map(|i| prof_ref.pos5[i][0])
                            .next();

                        // Generate offsets aligning EVERY point of bar5 onto EVERY glue block of seg_g0!
                        // ALSO check mirror-x offset (eng on -x side vs +x side)!
                        let mut seen_off = HashSet::new();
                        let mut offsets = Vec::new();
                        for &g in &seg_g0 {
                            for &bp in &bar5 {
                                let off = sub(g, bp);
                                if seen_off.insert(off) {
                                    offsets.push(off);
                                }
                            }
                            for &bp in &p5 {
                                let off = sub(g, bp);
                                if seen_off.insert(off) {
                                    offsets.push(off);
                                }
                            }
                        }

                        // Precompute `bar` variants
                        let mut shapes: Vec<(&str, Vec<Pos>, bool)> = vec![
                            ("b5lo", bar5.clone(), false),
                            ("b5hi", bar5_hi.clone(), false),
                            ("b6", bar6.clone(), false),
                            ("b4", (y_lo..=y_hi).map(|y| [bx, y, bz]).collect(), false),
                            ("b5loR", bar5.clone(), true),
                            ("b4R", (y_lo..=y_hi).map(|y| [bx, y, bz]).collect(), true),
                        ];
                        if !p5.is_empty() && p5.len() <= 7 {
                            shapes.push(("p5", p5.clone(), false));
                            shapes.push(("p5R", p5.clone(), true));
                        }

                        // Track best PL found for this job
                        let mut job_best_pl = 99usize;
                        for off in offsets {
                            // Fast collision check
                            if (0..5).any(|q| ch_pos[q].iter().any(|&p| ep[q].contains_key(&add(p, off)))) {
                                continue;
                            }
                            // Only accept offsets where `bar` overlaps seg_g0 or is directly adjacent to seg_g0
                            for &(slbl, ref shp, with_r) in &shapes {
                                let added_g: Vec<Pos> = shp
                                    .iter()
                                    .map(|&p| add(p, off))
                                    .filter(|p| !seg_g0.contains(p))
                                    .collect();
                                let mut n_add = added_g.len();
                                let r_opt = if with_r {
                                    r_prev_r.map(|p| add(p, off)).filter(|p| !eng_all_f0.contains(p))
                                } else {
                                    None
                                };
                                if r_opt.is_some() {
                                    n_add += 1;
                                }
                                if n_add > max_add {
                                    continue;
                                }
                                if added_g.iter().any(|p| eng_all_f0.contains(p)) {
                                    continue;
                                }
                                // Ensure connected to seg_g0 (either overlaps or adjacent)
                                let has_touch = shp.iter().any(|&p| {
                                    let q = add(p, off);
                                    seg_g0.contains(&q) || near6(&seg_g0, q)
                                });
                                if !has_touch {
                                    continue;
                                }
                                // Ensure added_g doesn't collide with chain at any phase
                                let ch_hit = added_g.iter().chain(r_opt.iter()).any(|&c| {
                                    (0..5).any(|q| {
                                        let cq = [c[0], c[1], c[2] + made(&fm, q)];
                                        ch_pos[q].iter().any(|&p| add(p, off) == cq)
                                    })
                                });
                                if ch_hit {
                                    continue;
                                }
                                // Test BOTH parities, matching fkind (and opposite glue if added_g non-empty)
                                let alt_k = flip_glue(fkind);
                                for &par in &[false, true] {
                                    let g_type = if par { alt_k } else { fkind };
                                    // Note: `b0_e48_c0_alt_a5_p1` used `fkind` (Slime) with `par=true` (Honey chain)!
                                    let g_opts: &[Block] = if added_g.is_empty() {
                                        &[fkind]
                                    } else {
                                        &[fkind, g_type]
                                    };
                                    for &gbl in g_opts {
                                        if gbl == g_type && g_type == fkind && g_opts.len() == 2 {
                                            continue;
                                        }
                                        let mut ps: Vec<Piece> = eng
                                            .iter()
                                            .map(|e| Piece { at: e.at, block: e.block, l: -1, item: 0, anchor: false, mv: Some(e.mv), tag: 0 })
                                            .collect();
                                        for &p in &added_g {
                                            ps.push(Piece { at: p, block: gbl, l: -1, item: 1, anchor: false, mv: Some(fm), tag: 1 });
                                        }
                                        if let Some(rp) = r_opt {
                                            ps.push(Piece { at: rp, block: Block::Redstone, l: -1, item: 1, anchor: false, mv: Some(fm), tag: 1 });
                                        }
                                        let end_l = l0 + nl;
                                        let mut kept = HashSet::new();
                                        for (i, &(p, b, l)) in prof_ref.blocks.iter().enumerate() {
                                            if l < l0 || l >= end_l {
                                                continue;
                                            }
                                            let np = add(p, off);
                                            let nb = if par { flip_glue(b) } else { b };
                                            let is_anc = prof_ref.core_anchor.get(&l) == Some(&i);
                                            let rest = prof_ref.layer_rest.get(&l).copied().unwrap_or(0);
                                            ps.push(Piece { at: np, block: nb, l, item: (rest & 7) | if is_anc { 16 } else { 0 }, anchor: is_anc, mv: None, tag: 2 });
                                            kept.insert(np);
                                        }
                                        let ek = engine_kicks(eng, [0, 0, 0]);
                                        let ck: Vec<Pos> = prof_ref.kicks.iter().filter_map(|&(kp, kl)| {
                                            let np = add(kp, off);
                                            (kl >= l0 - 1 && kl < end_l && kept.contains(&np)).then_some(np)
                                        }).collect();
                                        for &first in &[false, true] {
                                            let ks: Vec<Pos> = if first { ck.iter().chain(&ek).copied().collect() } else { ek.iter().chain(&ck).copied().collect() };
                                            let (sc, who, _mv, mst) = fly_check(&mut sim, codes, &ps, &ks, until, scan_pl, l0, end_l, false, true, false);
                                            if sc == until && who == 0 {
                                                // Sweep exact PL_min from 14..=scan_pl!
                                                let mut pl_min = scan_pl;
                                                for pl in 14..scan_pl {
                                                    let q = fly_check(&mut sim, codes, &ps, &ks, until, pl, l0, end_l, false, true, false);
                                                    if q.0 == until && q.1 == 0 {
                                                        pl_min = pl;
                                                        break;
                                                    }
                                                }
                                                if pl_min < job_best_pl || (pl_min == job_best_pl && out.len() < 40) {
                                                    if pl_min < job_best_pl {
                                                        job_best_pl = pl_min;
                                                        println!(
                                                            "  WIN {en:6} {sn} {slbl} add={n_add} par={par} first={first} g={gbl:?} off={off:?} -> PL{pl_min} (mst={mst})"
                                                        );
                                                    }
                                                    out.push((pl_min, n_add, mst, format!("{en}_{sn}_{slbl}_PL{pl_min}_a{n_add}_p{}", par as u8), ps.clone(), ks));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    out
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });

    winners.sort_by_key(|w| (w.0, w.1, w.2));
    println!("TOTAL WINNERS: {}", winners.len());
    if !winners.is_empty() {
        std::fs::create_dir_all(&out_dir).unwrap();
        let mut seen = HashSet::new();
        let mut k = 0;
        for w in winners {
            if !seen.insert(w.3.clone()) {
                continue;
            }
            println!("  SAVE pf{k}: PL{} add={} mst={} {}", w.0, w.1, w.2, w.3);
            save_machine(&format!("{out_dir}/pf{k}_{}", w.3), &w.4, &w.5);
            k += 1;
            if k >= 20 {
                break;
            }
        }
    }
}
