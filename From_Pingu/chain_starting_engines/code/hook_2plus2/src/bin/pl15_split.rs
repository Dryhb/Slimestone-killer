use hook_2plus2::*;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// Dedicated PL15 split-segment (c1+c2, plus all segs) rear & front hook searcher for e48 / e48m on 2+2 chains.
/// Unlike rear.rs/front.rs, this ALLOWS multi-segment contact (no touch_bad ban!) so the 2 seam pistons
/// can split across e48's two 14-block segments (c1: [10,11,13,14] and c2: [13,11,9,14], 14+1=15 each!).
/// Also supports stripping the +1-block widener on the boundary chain layer m (13 -> 12 b/l headroom!).

#[derive(Clone)]
struct Cand {
    t: i32,
    bad: usize,
    mv: i32,
    mst: usize,
    ei: usize,
    m: i32,
    off: Pos,
    add_e: Vec<(Pos, Block, [bool; 5])>, // engine-frame pos, block, moving mask (usually c1 or c2)
    add_m: Vec<(Pos, Block)>,            // world pos on boundary layer m
    keep_seam: u8,                       // rear: bits of front_seam(m+1) to keep; front: bits of rear_seam(m-1) to keep
    drop_m: u8,                          // bits of boundary seam of m to drop
    strip_m: bool,                       // strip +1 widener on boundary layer m
    par: bool,
    first: bool,
    mix: u64,
}

fn flip_glue(b: Block) -> Block {
    match b { Block::Slime => Block::Honey, Block::Honey => Block::Slime, x => x }
}

/// Heuristic index of the single +1-block widener on chain layer `m` (to free 1 block of PL15 weight on `m`).
fn widener_block(prof: &ChainProfile, chain: &str, m: i32) -> Option<usize> {
    if chain.contains("new11") || chain.contains("new3") || chain.contains("chain2") || chain.contains("chain1") {
        // Prefer Glass block on layer m if present
        if let Some(i) = prof.blocks.iter().position(|&(_, b, l)| l == m && matches!(b, Block::Glass)) {
            return Some(i);
        }
    }
    // new13 / fallback: max-y min-z glue block on layer m
    let gs: Vec<(usize, Pos)> = prof.blocks.iter().enumerate()
        .filter(|(_, &(_, b, l))| l == m && is_glue(b))
        .map(|(i, &(p, _, _))| (i, p))
        .collect();
    let max_y = gs.iter().map(|&(_, p)| p[1]).max()?;
    gs.iter().filter(|&&(_, p)| p[1] == max_y).min_by_key(|&&(_, p)| p[2]).map(|&(i, _)| i)
}

fn assemble(
    prof: &ChainProfile,
    eng: &[Eb],
    is_rear: bool,
    start_l: i32,
    end_l: i32,
    m: i32,
    wid_idx: Option<usize>,
    c: &Cand,
) -> Option<(Vec<Piece>, Vec<Pos>)> {
    let seam_nb = if is_rear {
        prof.front_seam.get(&(m + 1)).cloned().unwrap_or_default()
    } else {
        prof.rear_seam.get(&(m - 1)).cloned().unwrap_or_default()
    };
    let seam_m = if is_rear {
        prof.rear_seam.get(&m).cloned().unwrap_or_default()
    } else {
        prof.front_seam.get(&m).cloned().unwrap_or_default()
    };
    let mut keep_idx = HashSet::new();
    for (k, &idx) in seam_nb.iter().enumerate() {
        if k < 8 && (c.keep_seam >> k) & 1 == 1 { keep_idx.insert(idx); }
    }
    let mut drop_idx = HashSet::new();
    for (k, &idx) in seam_m.iter().enumerate() {
        if k < 8 && (c.drop_m >> k) & 1 == 1 { drop_idx.insert(idx); }
    }
    if c.strip_m {
        if let Some(wi) = wid_idx { drop_idx.insert(wi); }
    }

    let mut ps = Vec::with_capacity(prof.blocks.len() + eng.len() + 8);
    let mut kept_pos = HashSet::new();
    for (i, &(p, b, l)) in prof.blocks.iter().enumerate() {
        let in_ch = if is_rear { l >= start_l && l <= m } else { l >= m && l <= end_l };
        let inc = (in_ch && !drop_idx.contains(&i)) || keep_idx.contains(&i);
        if !inc { continue; }
        let nb = if c.par { flip_glue(b) } else { b };
        let is_anc = prof.core_anchor.get(&l) == Some(&i) && in_ch;
        let rest = prof.layer_rest.get(&l).copied().unwrap_or(0);
        let item = (rest & 7) | if is_anc { 16 } else { 0 };
        ps.push(Piece { at: p, block: nb, l, item, anchor: is_anc, mv: None, tag: 2 });
        kept_pos.insert(p);
    }
    let m_rest = prof.layer_rest.get(&m).copied().unwrap_or(0);
    for &(p, b) in &c.add_m {
        ps.push(Piece { at: p, block: b, l: m, item: (m_rest & 7) | 256, anchor: false, mv: None, tag: 2 });
        kept_pos.insert(p);
    }
    let etag = if is_rear { 3 } else { 0 };
    let aetag = if is_rear { 4 } else { 1 };
    for e in eng {
        ps.push(Piece { at: add(e.at, c.off), block: e.block, l: if is_rear { -2 } else { -1 }, item: 0, anchor: false, mv: Some(e.mv), tag: etag });
    }
    for &(p, b, mv) in &c.add_e {
        ps.push(Piece { at: add(p, c.off), block: b, l: if is_rear { -2 } else { -1 }, item: 1, anchor: false, mv: Some(mv), tag: aetag });
    }

    let mut seen = HashSet::with_capacity(ps.len());
    if !ps.iter().all(|p| seen.insert(p.at)) { return None; }

    let (kl_lo, kl_hi) = if is_rear { (start_l, m + 1) } else { (m - 1, end_l) };
    let ck: Vec<Pos> = prof.kicks.iter()
        .filter_map(|&(kp, kl)| (kl >= kl_lo && kl <= kl_hi && kept_pos.contains(&kp)).then_some(kp))
        .collect();
    let ek = engine_kicks(eng, c.off);
    let mut all_k = if c.first {
        ek.into_iter().chain(ck).collect::<Vec<_>>()
    } else {
        ck.into_iter().chain(ek).collect::<Vec<_>>()
    };
    if c.mix > 0 {
        let mut rng = Rng(c.mix.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        for i in (1..all_k.len()).rev() { all_k.swap(i, rng.n(i + 1)); }
    }
    Some((ps, all_k))
}

/// Evaluate engine + nearest 3 chain layers (boundary m ± 2) for `until` ticks.
/// Checks every 15 gt; returns (last_good_tick, bad_cnt, moves, max_st).
fn eval_end(
    sim: &mut Sim,
    codes: [u8; 2],
    ps: &[Piece],
    ks: &[Pos],
    until: i32,
    limit: usize,
    is_rear: bool,
    m: i32,
) -> (i32, usize, i32, usize) {
    let mac = Machine { blocks: ps.iter().map(|p| (p.at, p.block)).collect(), ..Machine::default() };
    if sim.start(&mac, limit).is_err() { return (-1, 999, 0, 0); }
    let mut at: HashMap<Pos, usize> = mac.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    if at.len() != ps.len() { return (-1, 999, 0, 0); }
    for &kp in ks {
        if let Some(&idx) = at.get(&kp) {
            if let Block::Piston { sticky, face, .. } = mac.blocks[idx].1 {
                let _ = sim.push_event(Event { at: kp, block: codes[sticky as usize], data: [0, face] });
            }
        }
    }
    let watch: Vec<usize> = (0..ps.len()).filter(|&i| {
        if is_rear { ps[i].tag >= 3 || (ps[i].tag == 2 && ps[i].l >= m - 2 && ps[i].l <= m) }
        else { ps[i].tag <= 1 || (ps[i].tag == 2 && ps[i].l >= m && ps[i].l <= m + 2) }
    }).collect();
    let is_eng: Vec<bool> = ps.iter().map(|p| if is_rear { p.tag >= 3 } else { p.tag <= 1 }).collect();
    let mut moved = vec![false; ps.len()];
    let mut z0: Vec<i32> = ps.iter().map(|p| p.at[2]).collect();
    let mut z_cur = z0.clone();
    let mut mst = 0usize;
    let mut tmv = 0i32;

    for t in 0..until {
        if sim.tick().is_err() { return (t, 999, tmv, mst); }
        moved.iter_mut().for_each(|x| *x = false);
        for s in sim.strokes() {
            let n = s.blocks.len();
            if n > mst { mst = n; }
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let ids: Vec<(Pos, usize)> = s.blocks.iter().filter_map(|p| at.remove(p).map(|i| (jsim::step(*p, way), i))).collect();
            for (p, i) in ids {
                at.insert(p, i);
                if way != 3 || moved[i] {
                    // Only abort immediately if a watched block moved wrong-way/twice
                    if watch.contains(&i) {
                        return (t, 50 + if is_eng[i] { 20 } else { 0 }, tmv, mst);
                    }
                }
                moved[i] = true;
                z_cur[i] = p[2];
                if watch.contains(&i) { tmv += 1; }
            }
        }
        if (t + 1) % 15 == 0 {
            let c = t / 15;
            let mut bad = 0usize;
            for &i in &watch {
                let dz = z_cur[i] - z0[i];
                if dz != 4 {
                    if c == 0 && dz == 3 && matches!(ps[i].block, Block::Terracotta(_)) { continue; }
                    bad += if is_eng[i] { 2 } else { 1 };
                }
            }
            if bad > 0 {
                return (t, bad, tmv - (bad as i32) * 100, mst);
            }
            z0.copy_from_slice(&z_cur);
        }
    }
    (until, 0, tmv, mst)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Usage: pl15_split MODE(rear|front) CHAIN ENGINES SCAN_SECS EVO_SECS OUT_DIR
    let mode = args.first().map(String::as_str).unwrap_or("rear");
    let is_rear = mode == "rear";
    let chain = args.get(1).map(String::as_str).unwrap_or("new13");
    let eng_list = args.get(2).map(String::as_str).unwrap_or("e48,e48m");
    let scan_secs: u64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(20);
    let evo_secs: u64 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(50);
    let out_dir = args.get(5).cloned().unwrap_or_else(|| format!("pl15_split_{mode}_{chain}"));

    let limit = env_usize("LIMIT", 15);
    let threads = env_usize("THREADS", 6).min(6);
    let until_scan = env_i32("UNTIL_SCAN", 45);
    let until_evo = env_i32("UNTIL_EVO", 150);
    let max_add_e = env_usize("MAX_ADD_E", 2);
    let max_add_m = env_usize("MAX_ADD_M", 4);
    let start_l = 0;
    let end_l = 28;
    let m_lo = if is_rear { 16 } else { 8 };
    let m_hi = if is_rear { 20 } else { 12 };

    let ch = load_chain_spec(chain);
    let prof = profile_chain(&ch, end_l + 4, limit);
    let engs: Vec<(String, Vec<Eb>)> = eng_list.split(',').map(|n| (n.to_string(), load_engine(n))).collect();
    let codes = piston_codes();

    // Precompute segment masks (c1, c2, c3, c0) for each engine
    let eng_segs: Vec<Vec<(String, [bool; 5], Vec<Pos>)>> = engs.iter().map(|(_, e)| {
        let mut by_s: BTreeMap<String, ([bool; 5], Vec<Pos>)> = BTreeMap::new();
        for b in e {
            if b.tag.starts_with('c') {
                let ent = by_s.entry(b.tag.clone()).or_insert((b.mv, vec![]));
                if is_glue(b.block) { ent.1.push(b.at); }
            }
        }
        by_s.into_iter().map(|(k, (mv, gs))| (k, mv, gs)).collect()
    }).collect();

    // Build jobs: (ei, m) across all 5 phases!
    let mut jobs: Vec<(usize, i32)> = Vec::new();
    for ei in 0..engs.len() {
        for m in m_lo..=m_hi { jobs.push((ei, m)); }
    }
    println!("pl15_split MODE={mode} CHAIN={chain} LIMIT={limit} jobs={} scan={scan_secs}s evo={evo_secs}s", jobs.len());

    let t0 = std::time::Instant::now();
    let jx = AtomicUsize::new(0);
    let tested = AtomicUsize::new(0);
    let prof_r = &prof; let engs_r = &engs; let esegs_r = &eng_segs; let jobs_r = &jobs;
    let jx_r = &jx; let te_r = &tested;
    let wid_map: HashMap<i32, Option<usize>> = (m_lo..=m_hi).map(|m| (m, widener_block(&prof, chain, m))).collect();
    let wid_r = &wid_map;

    let mut seeds: Vec<Cand> = std::thread::scope(|scope| {
        let hs: Vec<_> = (0..threads).map(|th| scope.spawn(move || {
            let mut sim = Sim::new();
            let mut out = Vec::new();
            loop {
                let ji = jx_r.fetch_add(1, Relaxed);
                if ji >= jobs_r.len() || t0.elapsed().as_secs() > scan_secs { break; }
                let (ei, m) = jobs_r[ji];
                let eng = &engs_r[ei].1;
                let wid = wid_r.get(&m).copied().flatten();
                let ch_sel: Vec<usize> = (0..prof_r.blocks.len()).filter(|&i| {
                    let l = prof_r.blocks[i].2;
                    if is_rear { l >= m - 4 && l <= m } else { l >= m && l <= m + 4 }
                }).collect();
                // Target seam pistons of m (rear: P3/Q3 facing south; front: Q2 facing north)
                let seam_p: Vec<usize> = (0..prof_r.blocks.len()).filter(|&i| {
                    prof_r.blocks[i].2 == m && if is_rear {
                        matches!(prof_r.blocks[i].1, Block::Piston { face: 3, .. })
                    } else {
                        matches!(prof_r.blocks[i].1, Block::Piston { sticky: true, face: 2, .. })
                    }
                }).collect();
                if seam_p.is_empty() { continue; }
                let ch_p5: Vec<Vec<Pos>> = (0..5).map(|q| ch_sel.iter().map(|&i| prof_r.pos5[i][q]).collect()).collect();
                let ep5: Vec<HashSet<Pos>> = (0..5).map(|q| {
                    eng.iter().map(|x| [x.at[0], x.at[1], x.at[2] + made(&x.mv, q)]).collect()
                }).collect();
                let seam_nb = if is_rear { prof_r.front_seam.get(&(m + 1)).cloned().unwrap_or_default() }
                              else { prof_r.rear_seam.get(&(m - 1)).cloned().unwrap_or_default() };
                let kn_opts: Vec<u8> = if seam_nb.is_empty() { vec![0] } else { vec![0, (1u8 << seam_nb.len().min(3)) - 1] };

                // Engine box is tiny (x:0..4, y:0..4, z:0..3)! Scan tight box around seam pistons!
                let p0 = prof_r.pos5[seam_p[0]][0];
                for ox in (p0[0] - 6)..=(p0[0] + 2) {
                    for oy in (p0[1] - 5)..=(p0[1] + 4) {
                        for oz in (p0[2] - 5)..=(p0[2] + 3) {
                            if t0.elapsed().as_secs() > scan_secs { break; }
                            let off = [ox, oy, oz];
                            // Must not collide across all 5 phases
                            if (0..5).any(|q| ch_p5[q].iter().any(|&p| ep5[q].contains(&sub(p, off)))) { continue; }
                            // Require at least 1 engine block at Manhattan distance <= 2 from a seam piston of m (t=0)
                            let close = seam_p.iter().any(|&si| {
                                let sp = sub(prof_r.pos5[si][0], off);
                                eng.iter().any(|e| {
                                    (e.at[0] - sp[0]).abs() + (e.at[1] - sp[1]).abs() + (e.at[2] - sp[2]).abs() <= 2
                                })
                            });
                            if !close { continue; }
                            for &kn in &kn_opts {
                                for &sm in &[false, true] {
                                    for &par in &[false, true] {
                                        let cand = Cand {
                                            t: 0, bad: 999, mv: 0, mst: 0, ei, m, off,
                                            add_e: vec![], add_m: vec![], keep_seam: kn, drop_m: 0,
                                            strip_m: sm, par, first: true, mix: 0,
                                        };
                                        let Some((ps, ks)) = assemble(prof_r, eng, is_rear, start_l, end_l, m, wid, &cand) else { continue };
                                        te_r.fetch_add(1, Relaxed);
                                        let (sc, bd, mv, mst) = eval_end(&mut sim, codes, &ps, &ks, until_scan, limit, is_rear, m);
                                        if sc >= 14 && bd <= 12 {
                                            let mut c2 = cand;
                                            c2.t = sc; c2.bad = bd; c2.mv = mv; c2.mst = mst;
                                            out.push(c2);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                let _ = th;
            }
            out
        })).collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });

    seeds.sort_by_key(|c| (std::cmp::Reverse(c.t), c.bad, std::cmp::Reverse(c.mv)));
    let mut hist: BTreeMap<(i32, usize), usize> = BTreeMap::new();
    for s in &seeds { *hist.entry((s.t, s.bad)).or_insert(0) += 1; }
    println!("SCAN done: tested={}, {:?}, hits={}, top hist={:?}", tested.load(Relaxed), t0.elapsed(), seeds.len(), hist.iter().rev().take(12).collect::<Vec<_>>());
    seeds.truncate(180);

    if seeds.is_empty() {
        println!("NO SEEDS!");
        return;
    }

    // EVO repair allowing multi-segment engine additions (c1, c2, c0, c3) + boundary layer m edits!
    let t1 = std::time::Instant::now();
    let sx = AtomicUsize::new(0);
    let sx_r = &sx; let seeds_r = &seeds;
    let out_r = &out_dir;
    let saved = AtomicUsize::new(0);
    let sa_r = &saved;

    let mut wins: Vec<Cand> = std::thread::scope(|scope| {
        let hs: Vec<_> = (0..threads).map(|th| scope.spawn(move || {
            let mut sim = Sim::new();
            let mut rng = Rng(77771 * (th as u64 + 1) + 37);
            let mut out = Vec::new();
            loop {
                if t1.elapsed().as_secs() >= evo_secs { break; }
                let si = sx_r.fetch_add(1, Relaxed);
                let mut cur = seeds_r[si % seeds_r.len()].clone();
                let eng = &engs_r[cur.ei].1;
                let segs = &esegs_r[cur.ei];
                let wid = wid_r.get(&cur.m).copied().flatten();
                let m_glue: Vec<(Pos, Block)> = prof_r.blocks.iter().filter(|&&(_, b, l)| l == cur.m && is_glue(b)).map(|&(p, b, _)| (p, b)).collect();
                let mut top = cur.clone();
                let mut calm = 0usize;

                for k in 0..2500 {
                    if k % 64 == 0 && t1.elapsed().as_secs() >= evo_secs { break; }
                    let mut h = cur.clone();
                    let nm = if rng.n(3) == 0 { 2 } else { 1 };
                    for _ in 0..nm {
                        match rng.n(14) {
                            // Add a block attached to ANY engine segment (prioritizing c1 & c2 which have +1 headroom!)
                            0..=3 => {
                                if h.add_e.len() < max_add_e && !segs.is_empty() {
                                    // Bias toward c1 / c2 (14-block segments!)
                                    let light: Vec<usize> = (0..segs.len()).filter(|&i| segs[i].0 == "c1" || segs[i].0 == "c2").collect();
                                    let si2 = if !light.is_empty() && rng.n(4) > 0 { light[rng.n(light.len())] } else { rng.n(segs.len()) };
                                    let (_, mv, ref gs) = segs[si2];
                                    if gs.is_empty() { continue; }
                                    let g = gs[rng.n(gs.len())];
                                    let np = jsim::step(g, rng.n(6) as u8);
                                    if !h.add_e.iter().any(|a| a.0 == np) {
                                        let bl = [Block::Slime, Block::Honey, Block::Glass, Block::Redstone, Block::Terracotta(2)][rng.n(5)];
                                        h.add_e.push((np, bl, mv));
                                    }
                                }
                            }
                            // Remove from add_e
                            4 => { if !h.add_e.is_empty() { let i = rng.n(h.add_e.len()); h.add_e.swap_remove(i); } }
                            // Add a block on boundary chain layer m (has 2-3 spare weight at PL15!)
                            5..=8 => {
                                if h.add_m.len() < max_add_m && !m_glue.is_empty() {
                                    let g = m_glue[rng.n(m_glue.len())];
                                    let np = jsim::step(g.0, rng.n(6) as u8);
                                    if !h.add_m.iter().any(|a| a.0 == np) {
                                        let bl = match rng.n(10) {
                                            0..=1 => if h.par { flip_glue(g.1) } else { g.1 },
                                            2..=3 => Block::Glass,
                                            4..=5 => Block::Redstone,
                                            6 => Block::Terracotta(2),
                                            7 => Block::Piston { sticky: false, face: 3, extended: false },
                                            8 => Block::Piston { sticky: true, face: 3, extended: false },
                                            _ => Block::Piston { sticky: true, face: 2, extended: false },
                                        };
                                        h.add_m.push((np, bl));
                                    }
                                }
                            }
                            // Remove / flip type on add_m
                            9 => { if !h.add_m.is_empty() { let i = rng.n(h.add_m.len()); h.add_m.swap_remove(i); } }
                            10 => {
                                if !h.add_m.is_empty() {
                                    let i = rng.n(h.add_m.len());
                                    h.add_m[i].1 = match rng.n(8) {
                                        0 => Block::Slime, 1 => Block::Honey, 2 => Block::Glass, 3 => Block::Redstone, 4 => Block::Terracotta(2),
                                        5 => Block::Piston { sticky: false, face: 3, extended: false },
                                        6 => Block::Piston { sticky: true, face: 3, extended: false },
                                        _ => Block::Piston { sticky: true, face: 2, extended: false },
                                    };
                                }
                            }
                            // Structural toggles
                            11 => match rng.n(6) {
                                0 => h.keep_seam ^= 1 << rng.n(3),
                                1 => h.drop_m ^= 1 << rng.n(4),
                                2 => h.strip_m = !h.strip_m,
                                3 => h.par = !h.par,
                                4 => { h.first = !h.first; h.mix = 0; }
                                _ => h.mix = 1 + rng.n(20000) as u64,
                            },
                            _ => {}
                        }
                    }
                    let Some((ps, ks)) = assemble(prof_r, eng, is_rear, start_l, end_l, h.m, wid, &h) else { continue };
                    let (sc, bd, mv, mst) = eval_end(&mut sim, codes, &ps, &ks, until_evo, limit, is_rear, h.m);
                    h.t = sc; h.bad = bd; h.mv = mv; h.mst = mst;
                    calm += 1;
                    let sz = |x: &Cand| (x.add_e.len() + x.add_m.len()) as i32;
                    let key = |x: &Cand| (x.t, -(x.bad as i32), x.mv, -sz(x));
                    if key(&h) >= key(&cur) || (h.t == cur.t && h.bad <= cur.bad + 1 && rng.n(5) == 0) {
                        cur = h.clone();
                    }
                    if key(&h) > key(&top) {
                        calm = 0;
                        top = h;
                        if top.t == until_evo && top.bad == 0 {
                            let id = sa_r.fetch_add(1, Relaxed);
                            if id < 10 {
                                std::fs::create_dir_all(out_r).ok();
                                save_machine(&format!("{out_r}/win_{id}_{}_m{}_PL{limit}", engs_r[top.ei].0, top.m), &ps, &ks);
                                println!("  *** WIN {out_r}/win_{id}_{}_m{}_PL{limit} ({}b, mst={}) ***", engs_r[top.ei].0, top.m, ps.len(), top.mst);
                            }
                            break;
                        }
                    }
                    if calm > 1000 && top.t < until_evo { break; }
                }
                out.push(top);
            }
            out
        })).collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });

    wins.sort_by_key(|c| (std::cmp::Reverse(c.t), c.bad, c.add_e.len() + c.add_m.len()));
    let mut wh: BTreeMap<(i32, usize), usize> = BTreeMap::new();
    for w in &wins { *wh.entry((w.t, w.bad)).or_insert(0) += 1; }
    println!("EVO done ({} results, {:?}): top hist={:?}", wins.len(), t1.elapsed(), wh.iter().rev().take(12).collect::<Vec<_>>());
    for (i, w) in wins.iter().take(6).enumerate() {
        println!(
            "  TOP {i}: t={} bad={} mv={} mst={} eng={} m={} off={:?} sm={} par={} kn={} dm={} mix={} add_e={:?} add_m={:?}",
            w.t, w.bad, w.mv, w.mst, engs[w.ei].0, w.m, w.off, w.strip_m, w.par, w.keep_seam, w.drop_m, w.mix,
            w.add_e.iter().map(|&(p,b,_)| (p,b)).collect::<Vec<_>>(), w.add_m
        );
        if i == 0 && env_usize("SAVE_TOP", 0) != 0 {
            let eng = &engs[w.ei].1;
            let wid = wid_map.get(&w.m).copied().flatten();
            if let Some((ps, ks)) = assemble(&prof, eng, is_rear, start_l, end_l, w.m, wid, w) {
                std::fs::create_dir_all(&out_dir).ok();
                save_machine(&format!("{out_dir}/top0_{mode}_{}_m{}_PL{limit}", engs[w.ei].0, w.m), &ps, &ks);
                println!("  SAVED TOP0 to {out_dir}/top0_{mode}_{}_m{}_PL{limit}", engs[w.ei].0, w.m);
            }
        }
    }
}
