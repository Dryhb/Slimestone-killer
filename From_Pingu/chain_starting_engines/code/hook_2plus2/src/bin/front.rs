use hook_2plus2::*;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

#[derive(Clone)]
struct FrontHit {
    score: i32,
    who: u8,
    moves: i32,
    max_st: usize,
    ei: usize,
    seg_i: usize,
    r: usize,
    l0: i32,
    off: Pos,
    add: Vec<(Pos, Block)>,
    add1: Vec<(Pos, Block)>,
    mask: u8,      // bits of front_seam(l0) to DROP
    keep_prev: u8, // bits of rear_seam(l0-1) to KEEP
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

fn assemble_front(
    prof: &ChainProfile,
    eng: &[Eb],
    r: usize,
    l0: i32,
    nl: i32,
    off: Pos,
    add_e: &[(Pos, Block)],
    add1: &[(Pos, Block)],
    mask: u8,
    keep_prev: u8,
    par: bool,
    first: bool,
    mix: u64,
) -> Option<(Vec<Piece>, Vec<Pos>, i32)> {
    let fm: [bool; 5] = [0, 1, 2, 3, 4].map(|q| q != r);
    let mut ps: Vec<Piece> = eng
        .iter()
        .map(|e| Piece {
            at: e.at,
            block: e.block,
            l: -1,
            item: 0,
            anchor: false,
            mv: Some(e.mv),
            tag: 0,
        })
        .collect();
    for &(p, b) in add_e {
        ps.push(Piece {
            at: p,
            block: b,
            l: -1,
            item: 1,
            anchor: false,
            mv: Some(fm),
            tag: 1,
        });
    }

    let fs = prof.front_seam.get(&l0).cloned().unwrap_or_default();
    let prev_rs = prof.rear_seam.get(&(l0 - 1)).cloned().unwrap_or_default();
    let mut keep_idx: HashSet<usize> = HashSet::new();
    let mut drop_idx: HashSet<usize> = HashSet::new();
    for (k, &idx) in fs.iter().enumerate() {
        if k < 8 && (mask >> k) & 1 == 1 {
            drop_idx.insert(idx);
        }
    }
    for (k, &idx) in prev_rs.iter().enumerate() {
        if k < 8 && (keep_prev >> k) & 1 == 1 {
            keep_idx.insert(idx);
        }
    }

    let end_l = l0 + nl;
    let mut kept_pos: HashSet<Pos> = HashSet::new();
    for (i, &(p, b, l)) in prof.blocks.iter().enumerate() {
        let include = (l >= l0 && l < end_l && !drop_idx.contains(&i)) || keep_idx.contains(&i);
        if !include {
            continue;
        }
        let np = add(p, off);
        let nb = if par { flip_glue(b) } else { b };
        let is_anc = prof.core_anchor.get(&l) == Some(&i) && l >= l0;
        let rest = prof.layer_rest.get(&l).copied().unwrap_or(0);
        let is_seam = fs.contains(&i) || keep_idx.contains(&i);
        let item = (rest & 7) | if is_anc { 16 } else { 0 } | if is_seam { 32 } else { 0 };
        ps.push(Piece {
            at: np,
            block: nb,
            l,
            item,
            anchor: is_anc,
            mv: None,
            tag: 2,
        });
        kept_pos.insert(np);
    }

    let l0_rest = prof.layer_rest.get(&l0).copied().unwrap_or(0);
    for &(p, b) in add1 {
        let np = add(p, off);
        ps.push(Piece {
            at: np,
            block: b,
            l: l0,
            item: (l0_rest & 7) | 256,
            anchor: false,
            mv: None,
            tag: 2,
        });
        kept_pos.insert(np);
    }

    // Check uniqueness
    let mut seen = HashSet::with_capacity(ps.len());
    if !ps.iter().all(|p| seen.insert(p.at)) {
        return None;
    }

    let ek = engine_kicks(eng, [0, 0, 0]);
    let ck: Vec<Pos> = prof
        .kicks
        .iter()
        .filter_map(|&(kp, kl)| {
            let np = add(kp, off);
            (kl >= l0 - 1 && kl < end_l && kept_pos.contains(&np)).then_some(np)
        })
        .collect();

    let kicks = if mix > 0 {
        let mut rng = Rng(mix.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let (mut i, mut j) = (0, 0);
        let mut o = Vec::with_capacity(ek.len() + ck.len());
        while i < ek.len() || j < ck.len() {
            if j == ck.len() || (i < ek.len() && rng.n(ek.len() + ck.len() - i - j) < ek.len() - i) {
                o.push(ek[i]);
                i += 1;
            } else {
                o.push(ck[j]);
                j += 1;
            }
        }
        o
    } else if first {
        ck.into_iter().chain(ek).collect()
    } else {
        ek.into_iter().chain(ck).collect()
    };

    Some((ps, kicks, end_l))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Usage: front CHAIN ENGINES SECS THREADS [OUT]
    let chain_name = args.first().map(String::as_str).unwrap_or("new13");
    let eng_list = args.get(1).map(String::as_str).unwrap_or("fm987,fm987m,v2,v2m,pat7,pat7m");
    let scan_secs: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(45);
    let threads: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(6).min(6);
    let out_dir = args.get(4).cloned().unwrap_or_else(|| format!("out_front_{chain_name}"));

    let limit = env_usize("LIMIT", 16);
    let evo_secs = env_usize("EVO", 60) as u64;
    let evo_steps = env_usize("STEPS", 2000);
    let cap = env_usize("ADD", 3);
    let max_add_evo = env_usize("MAX_ADD", 6);
    let nl_scan = env_i32("NL", 14);
    let nl_evo = env_i32("NL_EVO", 18);
    let nl_save = env_i32("NL_SAVE", 24);
    let until_scan = env_i32("UNTIL_SCAN", 60);
    let until_evo = env_i32("UNTIL_EVO", 120);
    let seg_filter = env_str("SEGS", "");
    let keep_n = env_usize("KEEP", 16);
    let seed_cap = env_usize("SEEDS", 400);
    let same_cap = env_usize("SAME", 8);
    let tries = env_usize("TRIES", 6);
    let skip_mask = env_usize("SKIP_MASK", 0);
    let allow_keep_prev = env_usize("KEEP_PREV", 0) != 0;
    let dx_pad = env_i32("PAD", 4);
    let dy_pad = env_i32("YPAD", 5);
    let dz_pad = env_i32("ZPAD", 5);
    let loose = env_usize("LOOSE", 0) != 0;

    let ch = load_chain_spec(chain_name);
    let prof_nl = 35;
    let prof = profile_chain(&ch, prof_nl, 15);
    println!(
        "Loaded chain {} ({} b/tile5, dy={}, dz={}), profiled {} layers",
        ch.name, ch.tile5.len(), ch.dy_per5, ch.dz_per5, prof_nl
    );
    for l in 5..10 {
        let fs = prof.front_seam.get(&l).cloned().unwrap_or_default();
        let rs = prof.rear_seam.get(&l).cloned().unwrap_or_default();
        println!(
            "  L={l}: rest_q={:?}, front_seam({}): {:?}, rear_seam({}): {:?}",
            prof.layer_rest.get(&l),
            fs.len(),
            fs.iter().map(|&i| (prof.blocks[i].0, block_name(prof.blocks[i].1), prof.mv[i].iter().position(|&m| !m))).collect::<Vec<_>>(),
            rs.len(),
            rs.iter().map(|&i| (prof.blocks[i].0, block_name(prof.blocks[i].1))).collect::<Vec<_>>(),
        );
    }

    let engs: Vec<(String, Vec<Eb>)> = eng_list
        .split(',')
        .map(|n| (n.to_string(), load_engine(n)))
        .collect();
    let codes = piston_codes();

    // Build jobs: (ei, seg_i, seg_name, r, l0)
    let mut jobs: Vec<(usize, usize, String, usize, i32)> = Vec::new();
    for (ei, (en, e)) in engs.iter().enumerate() {
        let segs = engine_segments(e);
        for (si, (sn, r, _)) in segs.iter().enumerate() {
            if !seg_filter.is_empty() && !seg_filter.split(',').any(|x| x == sn) {
                continue;
            }
            // Match chain layer l0-1 rest phase to r (so l0's front seam rides with `seg`!)
            if let Some(l0) = (6..11).find(|&l| prof.layer_rest.get(&(l - 1)) == Some(r)) {
                println!("Job: eng={en} seg={sn}(r={r}) -> l0={l0} (rest={:?})", prof.layer_rest.get(&l0));
                jobs.push((ei, si, sn.clone(), *r, l0));
            }
        }
    }
    let mut r0 = Rng(123456789);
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

    let mut hits: Vec<FrontHit> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|th| {
                scope.spawn(move || {
                    let mut sim = Sim::new();
                    let mut rng = Rng(7919 * (th as u64 + 17) + 42);
                    let mut out: Vec<FrontHit> = Vec::new();
                    loop {
                        let ji = nx_ref.fetch_add(1, Relaxed);
                        if ji >= jobs_ref.len() || t0.elapsed().as_secs() > scan_secs {
                            break;
                        }
                        let (ei, seg_i, ref seg_name, r, l0) = jobs_ref[ji];
                        let eng = &engs_ref[ei].1;
                        let fm: [bool; 5] = [0, 1, 2, 3, 4].map(|q| q != r);
                        let is_seg = |i: usize| eng[i].tag == *seg_name && eng[i].mv == fm;

                        // Engine positions per phase q=0..4, in frame of `seg` at phase 0
                        let ep: Vec<HashMap<Pos, usize>> = (0..5)
                            .map(|q| {
                                eng.iter()
                                    .enumerate()
                                    .map(|(i, x)| ([x.at[0], x.at[1], x.at[2] + made(&x.mv, q)], i))
                                    .collect()
                            })
                            .collect();
                        let ep_seg: Vec<HashSet<Pos>> = (0..5)
                            .map(|q| {
                                eng.iter()
                                    .enumerate()
                                    .filter(|(i, _)| is_seg(*i))
                                    .map(|(_, x)| [x.at[0], x.at[1], x.at[2] + made(&x.mv, q) - made(&fm, q)])
                                    .collect()
                            })
                            .collect();
                        let _ = &ep_seg;
                        let seg_glue0: HashSet<Pos> = eng
                            .iter()
                            .enumerate()
                            .filter(|(i, x)| is_seg(*i) && is_glue(x.block))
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

                        // Chain front layers (l0..l0+5) positions at q=0..4
                        let ch_idx: Vec<usize> = (0..prof_ref.blocks.len())
                            .filter(|&i| prof_ref.blocks[i].2 >= l0 && prof_ref.blocks[i].2 < l0 + 5)
                            .collect();
                        let fs = prof_ref.front_seam.get(&l0).cloned().unwrap_or_default();
                        if fs.is_empty() {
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

                        // Anchor seam block (first front_seam block) at q=0
                        let s0 = prof_ref.pos5[fs[0]][0];
                        // Translate chain so fs[0] sits near `seg`!
                        let ox_lo = seg_min[0] - s0[0] - dx_pad;
                        let ox_hi = seg_max[0] - s0[0] + dx_pad;
                        let oy_lo = seg_min[1] - s0[1] - dy_pad;
                        let oy_hi = seg_max[1] - s0[1] + dy_pad;
                        let oz_lo = seg_min[2] - s0[2] - dz_pad;
                        let oz_hi = seg_max[2] - s0[2] + dz_pad;

                        // Which phases does each seam block need to be glued to `seg`?
                        let seam_info: Vec<(usize, Vec<usize>, bool, u8)> = fs
                            .iter()
                            .map(|&idx| {
                                let b = prof_ref.blocks[idx].1;
                                let m = prof_ref.mv[idx];
                                // Carry phases: phases q where it moves with `seg` (`m[q] && fm[q]`), excluding its rest phase
                                let need_q: Vec<usize> = (0..5).filter(|&q| m[q] && fm[q]).collect();
                                let (is_p, face) = match b {
                                    Block::Piston { face, .. } => (true, face),
                                    _ => (false, 0),
                                };
                                (idx, need_q, is_p, face)
                            })
                            .collect();

                        for ox in ox_lo..=ox_hi {
                            for oy in oy_lo..=oy_hi {
                                for oz in oz_lo..=oz_hi {
                                    if t0.elapsed().as_secs() > scan_secs {
                                        break;
                                    }
                                    let off = [ox, oy, oz];
                                    // Non-collision at all 5 phases
                                    let collides = (0..5).any(|q| ch_pos[q].iter().any(|&p| ep[q].contains_key(&add(p, off))));
                                    if collides {
                                        continue;
                                    }
                                    // Require each seam block's rest/carry phases to stick to `seg` glue (or be reachable via `add`!)
                                    let mut need: Vec<Vec<Pos>> = Vec::new();
                                    let mut too_far = false;
                                    if loose {
                                        // Loose mode: require at least 1 seam piston to be within dist <= 2 of seg_glue0 at l0_rest
                                        let l0_rest = prof_ref.layer_rest[&l0];
                                        let mut close_cnt = 0;
                                        for &(idx, _, is_p, _) in &seam_info {
                                            if !is_p {
                                                continue;
                                            }
                                            let p = add(prof_ref.pos5[idx][l0_rest], off);
                                            let p0 = [p[0], p[1], p[2] - made(&fm, l0_rest)];
                                            let d = seg_glue_vec
                                                .iter()
                                                .map(|&g| (g[0] - p0[0]).abs() + (g[1] - p0[1]).abs() + (g[2] - p0[2]).abs())
                                                .min()
                                                .unwrap_or(99);
                                            if d <= 2 {
                                                close_cnt += 1;
                                                if d == 2 {
                                                    need.push((0..6).map(|dir| jsim::step(p0, dir)).collect());
                                                }
                                            }
                                        }
                                        if close_cnt == 0 {
                                            too_far = true;
                                        }
                                    } else {
                                    for &(idx, ref need_q, is_p, _) in &seam_info {
                                        if !is_p && !matches!(prof_ref.blocks[idx].1, Block::Redstone) {
                                            continue;
                                        }
                                        // Only require the phases where it rides directly with `seg` (specifically rest phase of layer l0!)
                                        let l0_rest = prof_ref.layer_rest[&l0];
                                        let check_qs: Vec<usize> = if is_p {
                                            let r_self = prof_ref.mv[idx].iter().position(|&m| !m).unwrap_or(0);
                                            // Must ride at l0_rest (and maybe l0_rest+1)
                                            let mut v = vec![l0_rest];
                                            if need_q.contains(&((l0_rest + 1) % 5)) {
                                                v.push((l0_rest + 1) % 5);
                                            }
                                            let _ = r_self;
                                            v
                                        } else {
                                            // Redstone block moving identically to `seg`
                                            vec![0]
                                        };
                                        for q in check_qs {
                                            let p = add(prof_ref.pos5[idx][q], off);
                                            let p0 = [p[0], p[1], p[2] - made(&fm, q)];
                                            if near6(&seg_glue0, p0) {
                                                continue;
                                            }
                                            // Also check if touching any other engine glue that shares move at q
                                            let already_any = (0..6).any(|d| {
                                                ep[q].get(&jsim::step(p, d)).is_some_and(|&ei2| {
                                                    is_glue(eng[ei2].block) && eng[ei2].mv[q]
                                                })
                                            });
                                            if already_any {
                                                continue;
                                            }
                                            // If piston/redstone is > cap+1 away from seg_glue0, prune!
                                            let min_d = seg_glue_vec
                                                .iter()
                                                .map(|&g| (g[0] - p0[0]).abs() + (g[1] - p0[1]).abs() + (g[2] - p0[2]).abs())
                                                .min()
                                                .unwrap_or(99);
                                            if min_d > (cap as i32) + 1 {
                                                too_far = true;
                                                break;
                                            }
                                            need.push((0..6).map(|d| jsim::step(p0, d)).collect());
                                        }
                                        if too_far {
                                            break;
                                        }
                                    }
                                    }
                                    if too_far {
                                        continue;
                                    }
                                    // Deduplicate identical need lists
                                    need.sort();
                                    need.dedup();
                                    if need.len() > 2 * cap {
                                        continue;
                                    }

                                    let free = |c: Pos| {
                                        !eng_all_frame0.contains(&c)
                                            && !ch_all_frame0.contains(&sub(c, off))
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
                                                        let m = jsim::step(p, d);
                                                        if free(m) && on(m) && !touch_bad(m) && !cur.contains(&m) {
                                                            let mut c = cur.clone();
                                                            c.push(m);
                                                            c.push(p);
                                                            stack.push(c);
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    for set in sets {
                                        pl_ref.fetch_add(1, Relaxed);
                                        let add_e: Vec<(Pos, Block)> = set.iter().map(|&p| (p, fkind)).collect();
                                        let mut best: Option<FrontHit> = None;
                                        for k in 0..tries {
                                            let par = k % 2 == 0;
                                            let first = (k / 2) % 2 == 0;
                                            let mask = if skip_mask == 0 { 0 } else if k < 4 { 0 } else { (k as u8) & 7 };
                                            let mut add_k = add_e.clone();
                                            // Also try 1 random glass/redstone on last iteration
                                            if k >= 4 && add_k.len() < cap {
                                                let gl: Vec<Pos> = seg_glue_vec.iter().chain(set.iter()).copied().collect();
                                                let sp: Vec<Pos> = round6(&gl).into_iter().filter(|&p| free(p) && !touch_bad(p) && !set.contains(&p)).collect();
                                                if !sp.is_empty() {
                                                    let p = sp[rng.n(sp.len())];
                                                    add_k.push((p, if k % 2 == 0 { Block::Redstone } else { Block::Glass }));
                                                }
                                            }
                                            let Some((ps, ks, end_l)) = assemble_front(
                                                prof_ref, eng, r, l0, nl_scan, off, &add_k, &[], mask, 0, par, first, 0,
                                            ) else {
                                                continue;
                                            };
                                            rn_ref.fetch_add(1, Relaxed);
                                            let (sc, who, mv_n, mst) = fly_check(
                                                &mut sim, codes, &ps, &ks, until_scan, limit, l0, end_l, false, true, false,
                                            );
                                            if sc > 0 && best.as_ref().is_none_or(|b| (sc, mv_n) > (b.score, b.moves)) {
                                                best = Some(FrontHit {
                                                    score: sc,
                                                    who,
                                                    moves: mv_n,
                                                    max_st: mst,
                                                    ei,
                                                    seg_i,
                                                    r,
                                                    l0,
                                                    off,
                                                    add: add_k,
                                                    add1: vec![],
                                                    mask,
                                                    keep_prev: 0,
                                                    par,
                                                    first,
                                                    mix: 0,
                                                });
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

    hits.sort_by_key(|h| std::cmp::Reverse((h.score, h.moves, -(h.add.len() as i32))));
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

    // Select diverse seeds for evolutionary repair
    let mut seeds: Vec<FrontHit> = Vec::new();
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

    let mut won: Vec<FrontHit> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|th| {
                scope.spawn(move || {
                    let mut sim = Sim::new();
                    let mut rng = Rng(99991 * (th as u64 + 7) + 13);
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
                        let l0_glue_base: Vec<(Pos, Block)> = prof_ref
                            .blocks
                            .iter()
                            .enumerate()
                            .filter(|(_, b)| b.2 == cur.l0 && is_glue(b.1))
                            .map(|(_, b)| (b.0, b.1))
                            .collect();

                        for k in 0..evo_steps {
                            if k % 64 == 0 && t1.elapsed().as_secs() > evo_secs {
                                break;
                            }
                            let mut h = cur.clone();
                            let nmut = 1 + rng.n(3);
                            for _ in 0..nmut {
                                let on1 = rng.n(3) == 0;
                                match rng.n(12) {
                                    0..=5 => {
                                        let glue: Vec<(Pos, Block)> = if on1 {
                                            l0_glue_base
                                                .iter()
                                                .map(|&(p, b)| (p, if h.par { flip_glue(b) } else { b }))
                                                .chain(h.add1.iter().filter(|a| is_glue(a.1)).copied())
                                                .collect()
                                        } else {
                                            seg_glue_base
                                                .iter()
                                                .copied()
                                                .chain(h.add.iter().filter(|a| is_glue(a.1)).copied())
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
                                        let v = if on1 { &mut h.add1 } else { &mut h.add };
                                        if v.len() < max_add_evo && !v.iter().any(|a| a.0 == p) {
                                            v.push((p, bl));
                                        }
                                    }
                                    6..=7 => {
                                        let v = if on1 { &mut h.add1 } else { &mut h.add };
                                        if !v.is_empty() {
                                            let idx = rng.n(v.len());
                                            v.swap_remove(idx);
                                        }
                                    }
                                    8 => {
                                        let v = if on1 { &mut h.add1 } else { &mut h.add };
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
                                        2 => h.mask ^= 1 << rng.n(3),
                                        3 => {
                                            if allow_keep_prev {
                                                h.keep_prev ^= 1 << rng.n(2);
                                            }
                                        }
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
                            let Some((ps, ks, end_l)) = assemble_front(
                                prof_ref, eng, h.r, h.l0, nl_evo, h.off, &h.add, &h.add1, h.mask, h.keep_prev, h.par, h.first, h.mix,
                            ) else {
                                continue;
                            };
                            let (sc, who, mv_n, mst) = fly_check(
                                &mut sim, codes, &ps, &ks, until_evo, limit, h.l0, end_l, false, true, false,
                            );
                            h.score = sc;
                            h.who = who;
                            h.moves = mv_n;
                            h.max_st = mst;
                            calm += 1;
                            let sz = |x: &FrontHit| (x.add.len() + x.add1.len()) as i32;
                            let key = |x: &FrontHit| (x.score, x.moves, -sz(x));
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

    won.sort_by_key(|h| (std::cmp::Reverse((h.score, h.moves)), h.add.len() + h.add1.len()));
    let mut wh: BTreeMap<(i32, u8), usize> = BTreeMap::new();
    for h in &won {
        *wh.entry((h.score, h.who)).or_insert(0) += 1;
    }
    println!("EVO done ({} results, {:?}): hist(t,who) {:?}", won.len(), t1.elapsed(), wh);

    // Deduplicate per (eng, seg)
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
            "FRONT {i}: t={} who={} mv={} mst={} eng={} seg={} r={} l0={} off={:?} add={:?} add1={:?} mask={} kp={} par={} first={} mix={}",
            h.score, h.who, h.moves, h.max_st, en, sn, h.r, h.l0, h.off, h.add, h.add1, h.mask, h.keep_prev, h.par, h.first, h.mix
        );
        if let Some((ps, ks, end_l)) = assemble_front(
            &prof, &engs[h.ei].1, h.r, h.l0, nl_save, h.off, &h.add, &h.add1, h.mask, h.keep_prev, h.par, h.first, h.mix,
        ) {
            if h.who == 0 {
                let sweep: Vec<String> = [14usize, 15, 16, 17, 18, 19, 20, 21, 22, 24, 25]
                    .iter()
                    .map(|&pl| {
                        let q = fly_check(&mut Sim::new(), codes, &ps, &ks, 240, pl, h.l0, end_l, false, true, false);
                        format!("{pl}:{}/{}/m{}", q.0, q.1, q.3)
                    })
                    .collect();
                println!("   PL sweep (240gt, {nl_save}L): {}", sweep.join(" "));
            }
            save_machine(&format!("{out_dir}/f{i}_{en}_{sn}"), &ps, &ks);
        }
    }
}
