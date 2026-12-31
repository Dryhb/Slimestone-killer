use hook_2plus2::*;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

#[derive(Clone)]
struct RearHit {
    score: i32,
    who: u8,
    moves: i32,
    max_st: usize,
    ei: usize,
    seg_i: usize,
    r: usize,
    m: i32,
    off: Pos,
    add_e: Vec<(Pos, Block)>,
    add_m: Vec<(Pos, Block)>,
    keep_next: u8, // bits of front_seam(m+1) to KEEP
    drop_m: u8,    // bits of rear_seam(m) to DROP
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

fn assemble_rear(
    prof: &ChainProfile,
    eng: &[Eb],
    r: usize,
    start_l: i32,
    m: i32,
    off: Pos,
    add_e: &[(Pos, Block)],
    add_m: &[(Pos, Block)],
    keep_next: u8,
    drop_m: u8,
    par: bool,
    first: bool,
    mix: u64,
) -> Option<(Vec<Piece>, Vec<Pos>)> {
    let fm: [bool; 5] = [0, 1, 2, 3, 4].map(|q| q != r);
    let next_fs = prof.front_seam.get(&(m + 1)).cloned().unwrap_or_default();
    let cur_rs = prof.rear_seam.get(&m).cloned().unwrap_or_default();

    let mut keep_idx: HashSet<usize> = HashSet::new();
    let mut drop_idx: HashSet<usize> = HashSet::new();
    for (k, &idx) in next_fs.iter().enumerate() {
        if k < 8 && (keep_next >> k) & 1 == 1 {
            keep_idx.insert(idx);
        }
    }
    for (k, &idx) in cur_rs.iter().enumerate() {
        if k < 8 && (drop_m >> k) & 1 == 1 {
            drop_idx.insert(idx);
        }
    }

    let mut ps: Vec<Piece> = Vec::new();
    let mut kept_pos: HashSet<Pos> = HashSet::new();
    for (i, &(p, b, l)) in prof.blocks.iter().enumerate() {
        let include = (l >= start_l && l <= m && !drop_idx.contains(&i)) || keep_idx.contains(&i);
        if !include {
            continue;
        }
        let nb = if par { flip_glue(b) } else { b };
        let is_anc = prof.core_anchor.get(&l) == Some(&i) && l <= m;
        let rest = prof.layer_rest.get(&l).copied().unwrap_or(0);
        let item = (rest & 7) | if is_anc { 16 } else { 0 };
        ps.push(Piece {
            at: p,
            block: nb,
            l,
            item,
            anchor: is_anc,
            mv: None,
            tag: 2,
        });
        kept_pos.insert(p);
    }

    let m_rest = prof.layer_rest.get(&m).copied().unwrap_or(0);
    for &(p, b) in add_m {
        ps.push(Piece {
            at: p,
            block: b,
            l: m,
            item: (m_rest & 7) | 256,
            anchor: false,
            mv: None,
            tag: 2,
        });
        kept_pos.insert(p);
    }

    for e in eng {
        ps.push(Piece {
            at: add(e.at, off),
            block: e.block,
            l: -2,
            item: 0,
            anchor: false,
            mv: Some(e.mv),
            tag: 3,
        });
    }
    for &(p, b) in add_e {
        ps.push(Piece {
            at: add(p, off),
            block: b,
            l: -2,
            item: 1,
            anchor: false,
            mv: Some(fm),
            tag: 4,
        });
    }

    let mut seen = HashSet::with_capacity(ps.len());
    if !ps.iter().all(|p| seen.insert(p.at)) {
        return None;
    }

    let ck: Vec<Pos> = prof
        .kicks
        .iter()
        .filter_map(|&(kp, kl)| (kl >= start_l && kl <= m + 1 && kept_pos.contains(&kp)).then_some(kp))
        .collect();
    let ek = engine_kicks(eng, off);
    let kicks = if mix > 0 {
        let mut rng = Rng(mix.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let (mut i, mut j) = (0, 0);
        let mut o = Vec::with_capacity(ck.len() + ek.len());
        while i < ck.len() || j < ek.len() {
            if j == ek.len() || (i < ck.len() && rng.n(ck.len() + ek.len() - i - j) < ck.len() - i) {
                o.push(ck[i]);
                i += 1;
            } else {
                o.push(ek[j]);
                j += 1;
            }
        }
        o
    } else if first {
        ek.into_iter().chain(ck).collect()
    } else {
        ck.into_iter().chain(ek).collect()
    };

    Some((ps, kicks))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Usage: rear CHAIN ENGINES SECS THREADS [OUT]
    let chain_name = args.first().map(String::as_str).unwrap_or("new13");
    let eng_list = args.get(1).map(String::as_str).unwrap_or("fm987,fm987m,v2,v2m,pat7,pat7m");
    let scan_secs: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(45);
    let threads: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(6).min(6);
    let out_dir = args.get(4).cloned().unwrap_or_else(|| format!("out_rear_{chain_name}"));

    let limit = env_usize("LIMIT", 16);
    let evo_secs = env_usize("EVO", 60) as u64;
    let evo_steps = env_usize("STEPS", 2000);
    let cap = env_usize("ADD", 3);
    let max_add_evo = env_usize("MAX_ADD", 6);
    let start_l = env_i32("START_L", 0);
    let m_base = env_i32("M_BASE", 16);
    let until_scan = env_i32("UNTIL_SCAN", 60);
    let until_evo = env_i32("UNTIL_EVO", 120);
    let seg_filter = env_str("SEGS", "");
    let keep_n = env_usize("KEEP", 16);
    let seed_cap = env_usize("SEEDS", 400);
    let same_cap = env_usize("SAME", 8);
    let dx_pad = env_i32("PAD", 4);
    let dy_pad = env_i32("YPAD", 5);
    let dz_pad = env_i32("ZPAD", 5);

    let ch = load_chain_spec(chain_name);
    let prof_nl = m_base + 12;
    let prof = profile_chain(&ch, prof_nl, 15);
    println!(
        "Loaded chain {} (dy={}, dz={}), profiled {} layers",
        ch.name, ch.dy_per5, ch.dz_per5, prof_nl
    );

    let engs: Vec<(String, Vec<Eb>)> = eng_list
        .split(',')
        .map(|n| (n.to_string(), load_engine(n)))
        .collect();
    let codes = piston_codes();

    // Build jobs: (ei, seg_i, seg_name, r, m)
    let mut jobs: Vec<(usize, usize, String, usize, i32)> = Vec::new();
    for (ei, (en, e)) in engs.iter().enumerate() {
        let segs = engine_segments(e);
        for (si, (sn, r, _)) in segs.iter().enumerate() {
            if !seg_filter.is_empty() && !seg_filter.split(',').any(|x| x == sn) {
                continue;
            }
            // Match chain layer m+1 rest phase to r (so m's rear seam rides on/pushed by `seg`!)
            if let Some(m) = (m_base..m_base + 5).find(|&l| prof.layer_rest.get(&(l + 1)) == Some(r)) {
                println!("Job: eng={en} seg={sn}(r={r}) -> m={m} (rest={:?}, m+1 rest={:?})", prof.layer_rest.get(&m), prof.layer_rest.get(&(m + 1)));
                jobs.push((ei, si, sn.clone(), *r, m));
            }
        }
    }
    let mut r0 = Rng(987654321);
    for i in (1..jobs.len()).rev() {
        jobs.swap(i, r0.n(i + 1));
    }
    println!("Total jobs: {}, LIMIT={limit}, threads={threads}, scan={scan_secs}s, evo={evo_secs}s", jobs.len());

    let t0 = std::time::Instant::now();
    let nx = AtomicUsize::new(0);
    let places = AtomicUsize::new(0);
    let runs = AtomicUsize::new(0);
    let prof_ref = &prof;
    let engs_ref = &engs;
    let jobs_ref = &jobs;
    let nx_ref = &nx;
    let pl_ref = &places;
    let rn_ref = &runs;

    let mut hits: Vec<RearHit> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|th| {
                scope.spawn(move || {
                    let mut sim = Sim::new();
                    let mut rng = Rng(13337 * (th as u64 + 11) + 99);
                    let mut out: Vec<RearHit> = Vec::new();
                    loop {
                        let ji = nx_ref.fetch_add(1, Relaxed);
                        if ji >= jobs_ref.len() || t0.elapsed().as_secs() > scan_secs {
                            break;
                        }
                        let (ei, seg_i, ref seg_name, r, m) = jobs_ref[ji];
                        let eng = &engs_ref[ei].1;
                        let fm: [bool; 5] = [0, 1, 2, 3, 4].map(|q| q != r);
                        let is_seg = |i: usize| eng[i].tag == *seg_name && eng[i].mv == fm;

                        let ep: Vec<HashMap<Pos, usize>> = (0..5)
                            .map(|q| {
                                eng.iter()
                                    .enumerate()
                                    .map(|(i, x)| ([x.at[0], x.at[1], x.at[2] + made(&x.mv, q)], i))
                                    .collect()
                            })
                            .collect();
                        let seg_glue0: HashSet<Pos> = eng
                            .iter()
                            .enumerate()
                            .filter(|(i, x)| is_seg(*i) && is_glue(x.block))
                            .map(|(_, x)| x.at)
                            .collect();
                        let seg_all0: HashSet<Pos> = eng
                            .iter()
                            .enumerate()
                            .filter(|(i, _)| is_seg(*i))
                            .map(|(_, x)| x.at)
                            .collect();
                        let seg_glue_vec: Vec<Pos> = seg_glue0.iter().copied().collect();
                        let Some(&fkind) = eng
                            .iter()
                            .enumerate()
                            .find(|(i, x)| is_seg(*i) && is_glue(x.block))
                            .map(|(_, x)| &x.block)
                        else {
                            continue;
                        };
                        let seg_min = [0, 1, 2].map(|a| eng.iter().enumerate().filter(|(i, _)| is_seg(*i)).map(|(_, x)| x.at[a]).min().unwrap());
                        let seg_max = [0, 1, 2].map(|a| eng.iter().enumerate().filter(|(i, _)| is_seg(*i)).map(|(_, x)| x.at[a]).max().unwrap());

                        // Chain rear layers (m-4..=m) + front_seam(m+1)
                        let next_fs = prof_ref.front_seam.get(&(m + 1)).cloned().unwrap_or_default();
                        let ch_idx: Vec<usize> = (0..prof_ref.blocks.len())
                            .filter(|&i| (prof_ref.blocks[i].2 >= m - 4 && prof_ref.blocks[i].2 <= m))
                            .collect();
                        // Target seam pistons of layer m that need pushing/holding by `seg`:
                        // all P3 (facing south) pistons of layer m!
                        let m_push: Vec<usize> = (0..prof_ref.blocks.len())
                            .filter(|&i| prof_ref.blocks[i].2 == m && matches!(prof_ref.blocks[i].1, Block::Piston { face: 3, .. }))
                            .collect();
                        if m_push.is_empty() {
                            continue;
                        }
                        let ch_pos: Vec<Vec<Pos>> = (0..5)
                            .map(|q| ch_idx.iter().map(|&i| prof_ref.pos5[i][q]).collect())
                            .collect();
                        let ch_all_frame0: HashSet<Pos> = (0..5)
                            .flat_map(|q| {
                                ch_idx.iter().map(move |&i| {
                                    let p = prof_ref.pos5[i][q];
                                    [p[0], p[1], p[2] - made(&fm, q)]
                                })
                            })
                            .collect();
                        let eng_all_frame0: HashSet<Pos> = (0..5)
                            .flat_map(|q| {
                                eng.iter().map(move |x| {
                                    [x.at[0], x.at[1], x.at[2] + made(&x.mv, q) - made(&fm, q)]
                                })
                            })
                            .collect();

                        let p0_anchor = prof_ref.pos5[m_push[0]][0];
                        let ox_lo = p0_anchor[0] - seg_max[0] - dx_pad;
                        let ox_hi = p0_anchor[0] - seg_min[0] + dx_pad;
                        let oy_lo = p0_anchor[1] - seg_max[1] - dy_pad;
                        let oy_hi = p0_anchor[1] - seg_min[1] + dy_pad;
                        let oz_lo = p0_anchor[2] - seg_max[2] - dz_pad;
                        let oz_hi = p0_anchor[2] - seg_min[2] + dz_pad;

                        let m_rest = prof_ref.layer_rest[&m];
                        // In new_13/new_11, m's pushers rest at q = (m_rest+3)%5 and (m_rest+4)%5 (Wait: let's read from mv!)
                        // When a pusher rests at q_p, the rear engine pushes it from behind (-z, north!) at q_p+1!
                        let push_qs: Vec<(usize, usize)> = m_push
                            .iter()
                            .filter_map(|&idx| {
                                let rp = prof_ref.mv[idx].iter().position(|&mv| !mv)?;
                                Some((idx, (rp + 1) % 5))
                            })
                            .collect();
                        let _ = m_rest;

                        for ox in ox_lo..=ox_hi {
                            for oy in oy_lo..=oy_hi {
                                for oz in oz_lo..=oz_hi {
                                    if t0.elapsed().as_secs() > scan_secs {
                                        break;
                                    }
                                    let off = [ox, oy, oz];
                                    let collides = (0..5).any(|q| ch_pos[q].iter().any(|&p| ep[q].contains_key(&sub(p, off))));
                                    if collides {
                                        continue;
                                    }
                                    // For each push piston of layer m, check if it is pushed from behind (north, -z) OR glued to `seg` at push phase q!
                                    let mut need: Vec<Vec<Pos>> = Vec::new();
                                    let mut too_far = false;
                                    for &(idx, q) in &push_qs {
                                        let p_w = prof_ref.pos5[idx][q];
                                        let p = sub(p_w, off);
                                        let p0 = [p[0], p[1], p[2] - made(&fm, q)];
                                        let behind = jsim::step(p0, 2); // north (-z) pushes south (+z)!
                                        if seg_all0.contains(&behind) || near6(&seg_glue0, p0) {
                                            continue;
                                        }
                                        // Check distance from seg_glue0
                                        let min_d = seg_glue_vec
                                            .iter()
                                            .map(|&g| (g[0] - p0[0]).abs() + (g[1] - p0[1]).abs() + (g[2] - p0[2]).abs())
                                            .min()
                                            .unwrap_or(99);
                                        if min_d > (cap as i32) + 1 {
                                            too_far = true;
                                            break;
                                        }
                                        let mut opts: Vec<Pos> = (0..6).map(|d| jsim::step(p0, d)).collect();
                                        if !opts.contains(&behind) {
                                            opts.push(behind);
                                        }
                                        need.push(opts);
                                    }
                                    if too_far {
                                        continue;
                                    }
                                    need.sort();
                                    need.dedup();
                                    if need.len() > 2 * cap {
                                        continue;
                                    }

                                    let free = |c: Pos| {
                                        !eng_all_frame0.contains(&c)
                                            && !ch_all_frame0.contains(&add(c, off))
                                    };
                                    let touch_bad = |c: Pos| {
                                        (0..5).any(|q| {
                                            let cq = [c[0], c[1], c[2] + made(&fm, q)];
                                            (0..6).any(|d| {
                                                ep[q].get(&jsim::step(cq, d)).is_some_and(|&i2| {
                                                    !is_seg(i2) && is_glue(eng[i2].block)
                                                })
                                            })
                                        })
                                    };

                                    let mut sets: Vec<Vec<Pos>> = Vec::new();
                                    if need.is_empty() {
                                        sets.push(vec![]);
                                    } else {
                                        let mut stack: Vec<Vec<Pos>> = vec![vec![]];
                                        let mut guard = 0;
                                        while let Some(cur) = stack.pop() {
                                            guard += 1;
                                            if guard > 1500 || sets.len() >= 10 {
                                                break;
                                            }
                                            let Some(nd) = need.iter().find(|n| !n.iter().any(|p| cur.contains(p))) else {
                                                if !sets.contains(&cur) {
                                                    sets.push(cur);
                                                }
                                                continue;
                                            };
                                            if cur.len() >= cap {
                                                continue;
                                            }
                                            let on = |p: Pos| near6(&seg_glue0, p) || (0..6).any(|d| cur.contains(&jsim::step(p, d)));
                                            for &p in nd {
                                                if !free(p) || cur.contains(&p) || touch_bad(p) {
                                                    continue;
                                                }
                                                if on(p) {
                                                    let mut c = cur.clone();
                                                    c.push(p);
                                                    stack.push(c);
                                                } else if cur.len() + 2 <= cap {
                                                    for d in 0..6 {
                                                        let md = jsim::step(p, d);
                                                        if free(md) && on(md) && !touch_bad(md) && !cur.contains(&md) {
                                                            let mut c = cur.clone();
                                                            c.push(md);
                                                            c.push(p);
                                                            stack.push(c);
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    // Also test keeping all/none of next_fs (front_seam(m+1))!
                                    let kn_opts: Vec<u8> = if next_fs.is_empty() {
                                        vec![0]
                                    } else {
                                        let all_mask = (1u8 << next_fs.len().min(3)) - 1;
                                        vec![0, all_mask]
                                    };

                                    for set in sets {
                                        pl_ref.fetch_add(1, Relaxed);
                                        let mut best: Option<RearHit> = None;
                                        for &kn in &kn_opts {
                                            for k in 0..4 {
                                                let par = k % 2 == 0;
                                                let first = k / 2 == 0;
                                                let bl = if k == 0 { fkind } else { Block::Glass };
                                                let add_e: Vec<(Pos, Block)> = set.iter().map(|&p| (p, bl)).collect();
                                                let _ = &rng;
                                                let Some((ps, ks)) = assemble_rear(
                                                    prof_ref, eng, r, start_l, m, off, &add_e, &[], kn, 0, par, first, 0,
                                                ) else {
                                                    continue;
                                                };
                                                rn_ref.fetch_add(1, Relaxed);
                                                let (sc, who, mv_n, mst) = fly_check(
                                                    &mut sim, codes, &ps, &ks, until_scan, limit, start_l, m, true, false, false,
                                                );
                                                if sc > 0 && best.as_ref().is_none_or(|b| (sc, mv_n) > (b.score, b.moves)) {
                                                    best = Some(RearHit {
                                                        score: sc,
                                                        who,
                                                        moves: mv_n,
                                                        max_st: mst,
                                                        ei,
                                                        seg_i,
                                                        r,
                                                        m,
                                                        off,
                                                        add_e,
                                                        add_m: vec![],
                                                        keep_next: kn,
                                                        drop_m: 0,
                                                        par,
                                                        first,
                                                        mix: 0,
                                                    });
                                                }
                                            }
                                        }
                                        if let Some(b) = best {
                                            out.push(b);
                                        }
                                    }
                                }
                            }
                        }
                        if out.len() > 6000 {
                            out.sort_by_key(|h| std::cmp::Reverse((h.score, h.moves)));
                            out.truncate(1500);
                        }
                    }
                    out
                })
            })
            .collect();
        handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });

    hits.sort_by_key(|h| std::cmp::Reverse((h.score, h.moves, -(h.add_e.len() as i32))));
    let mut hist: BTreeMap<(i32, u8), usize> = BTreeMap::new();
    for h in &hits {
        *hist.entry((h.score, h.who)).or_insert(0) += 1;
    }
    println!(
        "SCAN done: jobs {}/{}, places {}, runs {}, {:?}, hist(t,who) {:?}",
        nx.load(Relaxed).min(jobs.len()),
        jobs.len(),
        places.load(Relaxed),
        runs.load(Relaxed),
        t0.elapsed(),
        hist
    );

    let mut seeds: Vec<RearHit> = Vec::new();
    let mut cnt: HashMap<(usize, usize, i32), usize> = HashMap::new();
    for h in &hits {
        let c = cnt.entry((h.ei, h.seg_i, h.score)).or_insert(0);
        *c += 1;
        if *c <= same_cap && seeds.len() < seed_cap {
            seeds.push(h.clone());
        }
    }
    println!("Selected {} seeds for EVO repair ({}s, until={})", seeds.len(), evo_secs, until_evo);

    let t1 = std::time::Instant::now();
    let sx = AtomicUsize::new(0);
    let sx_ref = &sx;
    let seeds_ref = &seeds;

    let mut won: Vec<RearHit> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|th| {
                scope.spawn(move || {
                    let mut sim = Sim::new();
                    let mut rng = Rng(77773 * (th as u64 + 3) + 7);
                    let mut out = Vec::new();
                    if seeds_ref.is_empty() {
                        return out;
                    }
                    loop {
                        if t1.elapsed().as_secs() > evo_secs {
                            break;
                        }
                        let si = sx_ref.fetch_add(1, Relaxed);
                        if si >= seeds_ref.len() * 3 {
                            break;
                        }
                        let mut cur = seeds_ref[si % seeds_ref.len()].clone();
                        let eng = &engs_ref[cur.ei].1;
                        let seg_name = engine_segments(eng)[cur.seg_i].0.clone();
                        let fm: [bool; 5] = [0, 1, 2, 3, 4].map(|q| q != cur.r);
                        let mut top = cur.clone();
                        let mut calm = 0usize;

                        let seg_glue_base: Vec<(Pos, Block)> = eng
                            .iter()
                            .filter(|x| x.tag == seg_name && x.mv == fm && is_glue(x.block))
                            .map(|x| (x.at, x.block))
                            .collect();
                        let m_glue_base: Vec<(Pos, Block)> = prof_ref
                            .blocks
                            .iter()
                            .filter(|b| b.2 == cur.m && is_glue(b.1))
                            .map(|b| (b.0, b.1))
                            .collect();

                        for k in 0..evo_steps {
                            if k % 64 == 0 && t1.elapsed().as_secs() > evo_secs {
                                break;
                            }
                            let mut h = cur.clone();
                            for _ in 0..1 + rng.n(3) {
                                let on_m = rng.n(3) == 0;
                                match rng.n(12) {
                                    0..=5 => {
                                        let glue: Vec<(Pos, Block)> = if on_m {
                                            m_glue_base
                                                .iter()
                                                .map(|&(p, b)| (p, if h.par { flip_glue(b) } else { b }))
                                                .chain(h.add_m.iter().filter(|a| is_glue(a.1)).copied())
                                                .collect()
                                        } else {
                                            seg_glue_base
                                                .iter()
                                                .copied()
                                                .chain(h.add_e.iter().filter(|a| is_glue(a.1)).copied())
                                                .collect()
                                        };
                                        if glue.is_empty() {
                                            continue;
                                        }
                                        let g = glue[rng.n(glue.len())];
                                        let p = jsim::step(g.0, rng.n(6) as u8);
                                        let bl = match rng.n(14) {
                                            0..=3 => Block::Glass,
                                            4..=7 => g.1,
                                            8..=10 => Block::Redstone,
                                            11 => Block::Terracotta(2),
                                            _ => Block::Piston {
                                                sticky: rng.n(2) == 0,
                                                face: if rng.n(2) == 0 { 2 } else { 3 },
                                                extended: false,
                                            },
                                        };
                                        let v = if on_m { &mut h.add_m } else { &mut h.add_e };
                                        if v.len() < max_add_evo && !v.iter().any(|a| a.0 == p) {
                                            v.push((p, bl));
                                        }
                                    }
                                    6..=7 => {
                                        let v = if on_m { &mut h.add_m } else { &mut h.add_e };
                                        if !v.is_empty() {
                                            let idx = rng.n(v.len());
                                            v.swap_remove(idx);
                                        }
                                    }
                                    8 => {
                                        let v = if on_m { &mut h.add_m } else { &mut h.add_e };
                                        if !v.is_empty() {
                                            let idx = rng.n(v.len());
                                            v[idx].1 = match rng.n(6) {
                                                0 => Block::Glass,
                                                1 => Block::Slime,
                                                2 => Block::Honey,
                                                3 => Block::Redstone,
                                                4 => Block::Terracotta(2),
                                                _ => Block::Piston {
                                                    sticky: rng.n(2) == 0,
                                                    face: if rng.n(2) == 0 { 2 } else { 3 },
                                                    extended: false,
                                                },
                                            };
                                        }
                                    }
                                    9 => match rng.n(5) {
                                        0 => h.par = !h.par,
                                        1 => {
                                            h.first = !h.first;
                                            h.mix = 0;
                                        }
                                        2 => h.keep_next ^= 1 << rng.n(3),
                                        3 => h.drop_m ^= 1 << rng.n(3),
                                        _ => h.mix = 1 + rng.n(10000) as u64,
                                    },
                                    10 => {
                                        let ax = rng.n(3);
                                        let d = if rng.n(2) == 0 { 1 } else { -1 };
                                        h.off[ax] += d;
                                    }
                                    _ => {}
                                }
                            }
                            let Some((ps, ks)) = assemble_rear(
                                prof_ref, eng, h.r, start_l, h.m, h.off, &h.add_e, &h.add_m, h.keep_next, h.drop_m, h.par, h.first, h.mix,
                            ) else {
                                continue;
                            };
                            let (sc, who, mv_n, mst) = fly_check(
                                &mut sim, codes, &ps, &ks, until_evo, limit, start_l, h.m, true, false, false,
                            );
                            h.score = sc;
                            h.who = who;
                            h.moves = mv_n;
                            h.max_st = mst;
                            calm += 1;
                            let sz = |x: &RearHit| (x.add_e.len() + x.add_m.len()) as i32;
                            let key = |x: &RearHit| (x.score, x.moves, -sz(x));
                            if key(&h) >= key(&cur)
                                || (h.score == cur.score && rng.n(6) == 0)
                                || (h.score + 3 >= cur.score && rng.n(60) == 0)
                            {
                                cur = h.clone();
                            }
                            if key(&h) > key(&top) {
                                if h.score > top.score {
                                    calm = 0;
                                }
                                top = h;
                            }
                            if calm > 800 && top.score < until_evo {
                                break;
                            }
                        }
                        out.push(top);
                    }
                    out
                })
            })
            .collect();
        handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });

    won.sort_by_key(|h| (std::cmp::Reverse((h.score, h.moves)), h.add_e.len() + h.add_m.len()));
    let mut wh: BTreeMap<(i32, u8), usize> = BTreeMap::new();
    for h in &won {
        *wh.entry((h.score, h.who)).or_insert(0) += 1;
    }
    println!("EVO done ({} results, {:?}): hist(t,who) {:?}", won.len(), t1.elapsed(), wh);

    let mut seen: HashMap<(usize, usize), usize> = HashMap::new();
    won.retain(|h| {
        let c = seen.entry((h.ei, h.seg_i)).or_insert(0);
        *c += 1;
        *c <= 3
    });

    std::fs::create_dir_all(&out_dir).unwrap();
    for (i, h) in won.iter().take(keep_n).enumerate() {
        let en = &engs[h.ei].0;
        let sn = &engine_segments(&engs[h.ei].1)[h.seg_i].0;
        println!(
            "REAR {i}: t={} who={} mv={} mst={} eng={} seg={} r={} m={} off={:?} add_e={:?} add_m={:?} kn={} dm={} par={} first={} mix={}",
            h.score, h.who, h.moves, h.max_st, en, sn, h.r, h.m, h.off, h.add_e, h.add_m, h.keep_next, h.drop_m, h.par, h.first, h.mix
        );
        if let Some((ps, ks)) = assemble_rear(
            &prof, &engs[h.ei].1, h.r, start_l, h.m, h.off, &h.add_e, &h.add_m, h.keep_next, h.drop_m, h.par, h.first, h.mix,
        ) {
            if h.who == 0 {
                let sweep: Vec<String> = [14usize, 15, 16, 17, 18, 19, 20, 21, 22, 24, 25]
                    .iter()
                    .map(|&pl| {
                        let q = fly_check(&mut Sim::new(), codes, &ps, &ks, 240, pl, start_l, h.m, true, false, false);
                        format!("{pl}:{}/{}/m{}", q.0, q.1, q.3)
                    })
                    .collect();
                println!("   PL sweep (240gt): {}", sweep.join(" "));
            }
            save_machine(&format!("{out_dir}/r{i}_{en}_{sn}"), &ps, &ks);
        }
    }
}
