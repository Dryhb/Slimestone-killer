use hook_2plus2::*;
use std::collections::HashSet;

/// Combine a saved front hook (`engine + chain`) and a saved rear hook (`chain + rear engine`)
/// by matching the repeating chain layer geometry (shift by `k * (5, dy_per5, dz_per5)`!).
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 3 {
        eprintln!("Usage: close CHAIN FRONT_PREFIX REAR_PREFIX [OUT_DIR]");
        return;
    }
    let ch = load_chain_spec(&args[0]);
    let (fps, fks) = load_machine(&args[1]);
    let (rps, rks) = load_machine(&args[2]);
    let out_dir = args.get(3).cloned().unwrap_or_else(|| "out_closed".into());
    std::fs::create_dir_all(&out_dir).unwrap();

    // Find chain blocks in front hook and rear hook
    let f_chain: Vec<&Piece> = fps.iter().filter(|p| p.tag == 2).collect();
    let r_chain: Vec<&Piece> = rps.iter().filter(|p| p.tag == 2).collect();
    let f_eng: Vec<&Piece> = fps.iter().filter(|p| p.tag <= 1).collect();
    let r_eng: Vec<&Piece> = rps.iter().filter(|p| p.tag >= 3).collect();

    let f_l0 = f_chain.iter().map(|p| p.l).min().unwrap();
    let r_m = r_chain.iter().map(|p| p.l).max().unwrap();

    // Verify layer parity offset between f and r using a glue block in layer f_l0+2 vs matching mod-5 layer in r
    let mut hits = 0;
    for l_mid in (f_l0 + 2)..(f_l0 + 7) {
        let f_layer: Vec<&Piece> = f_chain.iter().copied().filter(|p| p.l == l_mid).collect();
        if f_layer.len() < 10 {
            continue;
        }
        // Find matching layer in r_chain (same mod 5!)
        for r_l in (0..=r_m - 2).filter(|&rl| rl.rem_euclid(5) == l_mid.rem_euclid(5)) {
            let r_layer: Vec<&Piece> = r_chain.iter().copied().filter(|p| p.l == r_l).collect();
            if r_layer.len() != f_layer.len() {
                continue;
            }
            // Compute shift = f_min - r_min
            let fmin = [0, 1, 2].map(|a| f_layer.iter().map(|p| p.at[a]).min().unwrap());
            let rmin = [0, 1, 2].map(|a| r_layer.iter().map(|p| p.at[a]).min().unwrap());
            let shift = sub(fmin, rmin);
            // Check exact match (either direct or slime<->honey flipped!)
            let fset: HashSet<(Pos, Block)> = f_layer.iter().map(|p| (p.at, p.block)).collect();
            let direct = r_layer.iter().all(|p| fset.contains(&(add(p.at, shift), p.block)));
            let flip_b = |b: Block| match b {
                Block::Slime => Block::Honey,
                Block::Honey => Block::Slime,
                x => x,
            };
            let flipped = r_layer.iter().all(|p| fset.contains(&(add(p.at, shift), flip_b(p.block))));
            if !direct && !flipped {
                continue;
            }
            let n_layers = r_m - r_l + (l_mid - f_l0) + 1;
            if n_layers < 3 || n_layers > 20 {
                continue;
            }
            // Assemble: front engine + front chain (<= l_mid) + rear chain (> r_l, shifted) + rear engine (shifted)
            let mut ps: Vec<Piece> = Vec::new();
            for p in &f_eng {
                ps.push((*p).clone());
            }
            for p in &f_chain {
                if p.l <= l_mid {
                    ps.push((*p).clone());
                }
            }
            for p in &r_chain {
                if p.l > r_l {
                    let mut q = (*p).clone();
                    q.at = add(q.at, shift);
                    q.l = l_mid + (p.l - r_l);
                    if flipped {
                        q.block = flip_b(q.block);
                    }
                    ps.push(q);
                }
            }
            for p in &r_eng {
                let mut q = (*p).clone();
                q.at = add(q.at, shift);
                ps.push(q);
            }
            let pos_set: HashSet<Pos> = ps.iter().map(|p| p.at).collect();
            if pos_set.len() != ps.len() {
                continue;
            }
            // Combine kicks: try several orders (front+rear, rear+front, chain+eng, interleaved)
            let f_kept: HashSet<Pos> = f_eng.iter().chain(f_chain.iter().filter(|p| p.l <= l_mid)).map(|p| p.at).collect();
            let r_kept: HashSet<Pos> = r_eng.iter().chain(r_chain.iter().filter(|p| p.l > r_l)).map(|p| add(p.at, shift)).collect();
            let fk: Vec<Pos> = fks.iter().copied().filter(|k| f_kept.contains(k)).collect();
            let rk: Vec<Pos> = rks.iter().map(|k| add(*k, shift)).filter(|k| r_kept.contains(k)).collect();

            // Check also whether f_chain / r_chain seam kick was in the other set
            let mut orders: Vec<(&str, Vec<Pos>)> = Vec::new();
            orders.push(("fr", fk.iter().chain(&rk).copied().collect()));
            orders.push(("rf", rk.iter().chain(&fk).copied().collect()));
            // Sorted by x ascending
            let mut k_asc: Vec<Pos> = fk.iter().chain(&rk).copied().collect();
            let mut seen_k = HashSet::new();
            k_asc.retain(|p| seen_k.insert(*p));
            // Also try deduplicated fr and rf + 6 random mixes
            let mut fr_d = Vec::new();
            let mut sk = HashSet::new();
            for p in fk.iter().chain(&rk) {
                if sk.insert(*p) {
                    fr_d.push(*p);
                }
            }
            let mut rf_d = Vec::new();
            let mut sk = HashSet::new();
            for p in rk.iter().chain(&fk) {
                if sk.insert(*p) {
                    rf_d.push(*p);
                }
            }
            orders.clear();
            orders.push(("fr", fr_d.clone()));
            orders.push(("rf", rf_d));
            let mut rng = Rng(12345 + n_layers as u64);
            let mut mix_bufs: Vec<Vec<Pos>> = Vec::new();
            for _ in 0..8 {
                let mut v = fr_d.clone();
                for i in (1..v.len()).rev() {
                    v.swap(i, rng.n(i + 1));
                }
                mix_bufs.push(v);
            }
            let mix_names = ["m0", "m1", "m2", "m3", "m4", "m5", "m6", "m7"];
            for (mn, mv) in mix_names.iter().zip(mix_bufs) {
                orders.push((mn, mv));
            }
            // Test PL15..PL20!
            let _ = &ch;
            let mut best_pl = 99usize;
            let mut pass_list = Vec::new();
            let mut best_order = String::new();
            let mut best_kicks = Vec::new();
            let mut best_max_st = 0usize;
            for &(oname, ref ks) in &orders {
                let mut this_ok = Vec::new();
                let mut this_min = 99usize;
                for pl in 14..=25 {
                    let (ok, _ft, _bad, mst, _bt) = verify_full(&ps, ks, pl, 150);
                    if ok {
                        this_ok.push(pl);
                        if pl < this_min {
                            this_min = pl;
                            best_max_st = mst;
                        }
                    }
                }
                if !this_ok.is_empty() && (this_min < best_pl || (this_min == best_pl && this_ok.len() > pass_list.len())) {
                    best_pl = this_min;
                    pass_list = this_ok;
                    best_order = oname.to_string();
                    best_kicks = ks.clone();
                }
                if best_pl <= 16 {
                    break;
                }
            }
            if !pass_list.is_empty() {
                hits += 1;
                // Re-verify winner for 900 gt across PL14..PL25!
                let mut ok900 = Vec::new();
                let mut bad_info = Vec::new();
                for pl in 14..=25 {
                    let (ok, ft, bad, mst, _) = verify_full(&ps, &best_kicks, pl, 900);
                    if ok {
                        ok900.push((pl, mst));
                    } else {
                        bad_info.push((pl, ft, bad));
                    }
                }
                println!(
                    "CLOSED N={n_layers:2} blk={} flip={} order={} ok150={:?} ok900={:?} breaks={:?} (mst={})",
                    ps.len(), flipped, best_order, pass_list, ok900, bad_info, best_max_st
                );
                if !ok900.is_empty() {
                    let min900 = ok900[0].0;
                    save_machine(&format!("{out_dir}/closed_N{n_layers:02}_PL{min900}_{best_order}"), &ps, &best_kicks);
                }
            }
        }
    }
    println!("Done. Total closed hits: {hits}");
}
