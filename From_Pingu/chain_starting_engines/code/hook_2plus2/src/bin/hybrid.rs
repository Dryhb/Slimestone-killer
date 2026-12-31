use hook_2plus2::*;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

const WEAK_DIR: &str = "/home/dryhb/Documents/MC/AI/Slimestone-killer/From_Pingu/Chains_work_code/chains_joined_restart/join/A/hook/weak";
const HOOK_DIR: &str = "/home/dryhb/Documents/MC/AI/Slimestone-killer/From_Pingu/chain_starting_engines/hook_2plus2";

fn flip_glue(b: Block) -> Block {
    match b {
        Block::Slime => Block::Honey,
        Block::Honey => Block::Slime,
        x => x,
    }
}

fn mirror_x_block(b: Block) -> Block {
    match b {
        Block::Terracotta(4) => Block::Terracotta(5),
        Block::Terracotta(5) => Block::Terracotta(4),
        Block::Piston { sticky, face: 4, extended } => Block::Piston { sticky, face: 5, extended },
        Block::Piston { sticky, face: 5, extended } => Block::Piston { sticky, face: 4, extended },
        x => x,
    }
}

/// Load a machine prefix, run it for 15 gt at PL=20 (just to learn exact move mask mv[0..5] and pos5[0..5]).
#[derive(Clone)]
struct HookHalf {
    name: String,
    ps: Vec<Piece>,
    ks: Vec<Pos>,
    pos5: Vec<[Pos; 5]>,
    mv: Vec<[bool; 5]>,
    layer_rest: HashMap<i32, usize>,
    l_min: i32,
    l_max: i32,
}

fn load_half(prefix: &str, name: &str, is_rear: bool) -> HookHalf {
    let txt = std::fs::read_to_string(format!("{prefix}.txt")).unwrap();
    let lay = std::fs::read_to_string(format!("{prefix}.layers")).unwrap();
    let ktxt = std::fs::read_to_string(format!("{prefix}.kicks")).unwrap();
    let mut ps = Vec::new();
    for (a, b) in txt.lines().zip(lay.lines()) {
        if a.trim().is_empty() { continue; }
        let k = a.splitn(4, ' ').nth(3).unwrap();
        let w: Vec<&str> = b.split_whitespace().collect();
        let n = |i: usize| w[i].parse::<i32>().unwrap();
        let tag = match w[3] {
            "engine" => 0,
            "added" => 1,
            "chain" => 2,
            "rear" => 3,
            "rear_added" => 4,
            _ => 2,
        };
        let item = w[5].parse::<usize>().unwrap();
        ps.push(Piece {
            at: [n(0), n(1), n(2)],
            block: parse_block(k),
            l: n(4),
            item,
            anchor: false,
            mv: None,
            tag,
        });
    }
    let ks: Vec<Pos> = ktxt
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let v: Vec<i32> = l.split(',').map(|x| x.parse().unwrap()).collect();
            [v[0], v[1], v[2]]
        })
        .collect();

    let codes = piston_codes();
    let mut sim = Sim::new();
    let m = Machine { blocks: ps.iter().map(|p| (p.at, p.block)).collect(), ..Machine::default() };
    sim.start(&m, 20).expect("load_half start");
    let mut at: HashMap<Pos, usize> = m.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    for &kp in &ks {
        if let Some(&idx) = at.get(&kp) {
            if let Block::Piston { sticky, face, .. } = m.blocks[idx].1 {
                let _ = sim.push_event(Event { at: kp, block: codes[sticky as usize], data: [0, face] });
            }
        }
    }
    let mut now: Vec<Pos> = ps.iter().map(|p| p.at).collect();
    let mut pos5 = vec![[[0; 3]; 5]; ps.len()];
    let mut mv = vec![[false; 5]; ps.len()];
    for t in 0..15 {
        if t % 3 == 0 {
            let q = (t / 3) as usize;
            for i in 0..ps.len() { pos5[i][q] = now[i]; }
        }
        let _ = sim.tick();
        for s in sim.strokes() {
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let ids: Vec<(Pos, usize)> = s.blocks.iter().filter_map(|p| at.remove(p).map(|i| (jsim::step(*p, way), i))).collect();
            for (p, i) in ids {
                at.insert(p, i);
                now[i] = p;
                mv[i][(t / 3) as usize] = true;
            }
        }
    }
    // Check layer_rest for chain layers (using majority glue mv)
    let ch_ls: Vec<i32> = ps.iter().filter(|p| p.tag == 2).map(|p| p.l).collect();
    let l_min = *ch_ls.iter().min().unwrap();
    let l_max = *ch_ls.iter().max().unwrap();
    let mut layer_rest = HashMap::new();
    for l in l_min..=l_max {
        let mut counts: HashMap<[bool; 5], usize> = HashMap::new();
        for (i, p) in ps.iter().enumerate() {
            if p.tag == 2 && p.l == l && is_glue(p.block) {
                *counts.entry(mv[i]).or_insert(0) += 1;
            }
        }
        if let Some((&bmv, _)) = counts.iter().max_by_key(|x| x.1) {
            if let Some(r) = bmv.iter().position(|&x| !x) {
                layer_rest.insert(l, r);
            }
        }
    }
    let _ = is_rear;
    HookHalf { name: name.into(), ps, ks, pos5, mv, layer_rest, l_min, l_max }
}

/// Strict full-machine check: returns (first_bad_tick_or_until, bad_tag, moves_sum, max_st).
/// If `allow_c0_t` is true, permits 1 terracotta (`Block::Terracotta`) to move 3/4 in cycle 0 (`t=0..15`).
fn check_hybrid(
    sim: &mut Sim,
    codes: [u8; 2],
    ps: &[Piece],
    ks: &[Pos],
    until: i32,
    limit: usize,
    allow_c0_t: bool,
) -> (i32, u8, i32, usize) {
    let m = Machine { blocks: ps.iter().map(|p| (p.at, p.block)).collect(), ..Machine::default() };
    if sim.start(&m, limit).is_err() {
        return (-1, 3, 0, 0);
    }
    let mut at: HashMap<Pos, usize> = m.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    if at.len() != ps.len() {
        return (-1, 3, 0, 0);
    }
    for &kp in ks {
        if let Some(&idx) = at.get(&kp) {
            if let Block::Piston { sticky, face, .. } = m.blocks[idx].1 {
                let _ = sim.push_event(Event { at: kp, block: codes[sticky as usize], data: [0, face] });
            }
        }
    }
    let mut moved = vec![false; ps.len()];
    let mut z0: Vec<i32> = ps.iter().map(|p| p.at[2]).collect();
    let mut z_cur: Vec<i32> = z0.clone();
    let mut total_mv = 0i32;
    let mut max_st = 0usize;
    for t in 0..until {
        if sim.tick().is_err() {
            return (t, 3, total_mv, max_st);
        }
        moved.iter_mut().for_each(|x| *x = false);
        for s in sim.strokes() {
            let n = s.blocks.len();
            if n > max_st { max_st = n; }
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let ids: Vec<(Pos, usize)> = s.blocks.iter().filter_map(|p| at.remove(p).map(|i| (jsim::step(*p, way), i))).collect();
            for (p, i) in ids {
                at.insert(p, i);
                if way != 3 || moved[i] {
                    return (t, ps[i].tag, total_mv, max_st);
                }
                moved[i] = true;
                z_cur[i] = p[2];
                total_mv += 1;
            }
        }
        // Check exact 4 in 15 every cycle (allow scoring past cycle 0 with count of bad blocks)
        if (t + 1) % 15 == 0 {
            let c = t / 15;
            let mut bad_n = 0i32;
            let mut first_bad_tag = 2u8;
            for i in 0..ps.len() {
                let dz = z_cur[i] - z0[i];
                if dz != 4 {
                    if allow_c0_t && c == 0 && dz == 3 && matches!(ps[i].block, Block::Terracotta(_)) {
                        continue;
                    }
                    if bad_n == 0 { first_bad_tag = ps[i].tag; }
                    bad_n += 1;
                }
            }
            if bad_n > 0 {
                // Penalize bad_n in moves so EVO immediately minimizes bad blocks at cycle end!
                return (t, first_bad_tag, -(bad_n * 1000) + total_mv, max_st);
            }
            z0.copy_from_slice(&z_cur);
        }
    }
    (until, 99, total_mv, max_st)
}

#[derive(Clone)]
struct HybCand {
    score: i32,
    tag: u8,
    moves: i32,
    max_st: usize,
    fi: usize,
    ri: usize,
    lk: i32,
    m1: i32,
    off: Pos,
    mx: bool,
    par_r: bool,
    add_lk: Vec<(Pos, Block)>,
    add_m1: Vec<(Pos, Block)>,
    drop_lk: u8, // bits into lk's seam pistons (items >= 300)
    k_order: u8, // 0=fr, 1=rf
    mix: u64,
}

fn assemble_hybrid(
    f: &HookHalf,
    r: &HookHalf,
    c: &HybCand,
) -> Option<(Vec<Piece>, Vec<Pos>)> {
    let mut ps: Vec<Piece> = Vec::with_capacity(f.ps.len() + r.ps.len());
    let mut kept_f: HashSet<Pos> = HashSet::new();
    let mut lk_p_idx = 0usize;
    for p in &f.ps {
        if p.tag <= 1 || p.l < c.lk {
            ps.push(p.clone());
            kept_f.insert(p.at);
        } else if p.l == c.lk {
            if matches!(p.block, Block::Piston { .. }) {
                let drop = lk_p_idx < 8 && (c.drop_lk >> lk_p_idx) & 1 == 1;
                lk_p_idx += 1;
                if drop { continue; }
            }
            ps.push(p.clone());
            kept_f.insert(p.at);
        }
    }
    for &(pos, bl) in &c.add_lk {
        ps.push(Piece { at: pos, block: bl, l: c.lk, item: 250, anchor: false, mv: None, tag: 2 });
        kept_f.insert(pos);
    }

    let tf = |p: Pos| -> Pos {
        let q = if c.mx { [-p[0], p[1], p[2]] } else { p };
        add(q, c.off)
    };
    let tb = |b: Block| -> Block {
        let b2 = if c.mx { mirror_x_block(b) } else { b };
        if c.par_r { flip_glue(b2) } else { b2 }
    };
    let mut kept_r: HashSet<Pos> = HashSet::new();
    for p in &r.ps {
        if p.tag >= 3 || p.l >= c.m1 {
            let np = tf(p.at);
            let nb = if p.tag >= 3 { if c.mx { mirror_x_block(p.block) } else { p.block } } else { tb(p.block) };
            let mut q = p.clone();
            q.at = np;
            q.block = nb;
            if q.tag == 2 { q.l = p.l + 100; }
            ps.push(q);
            kept_r.insert(np);
        }
    }
    for &(pos, bl) in &c.add_m1 {
        let np = tf(pos);
        ps.push(Piece { at: np, block: bl, l: c.m1 + 100, item: 251, anchor: false, mv: None, tag: 2 });
        kept_r.insert(np);
    }

    let mut seen = HashSet::with_capacity(ps.len());
    if !ps.iter().all(|p| seen.insert(p.at)) {
        return None;
    }

    let fk: Vec<Pos> = f.ks.iter().copied().filter(|k| kept_f.contains(k)).collect();
    let rk: Vec<Pos> = r.ks.iter().map(|&k| tf(k)).filter(|k| kept_r.contains(k)).collect();
    let mut sk = HashSet::new();
    let ks = if c.mix > 0 {
        let mut rng = Rng(c.mix.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let (mut i, mut j) = (0, 0);
        let mut o = Vec::with_capacity(fk.len() + rk.len());
        while i < fk.len() || j < rk.len() {
            let p = if j == rk.len() || (i < fk.len() && rng.n(fk.len() + rk.len() - i - j) < fk.len() - i) {
                let x = fk[i]; i += 1; x
            } else {
                let x = rk[j]; j += 1; x
            };
            if sk.insert(p) { o.push(p); }
        }
        o
    } else if c.k_order == 0 {
        fk.into_iter().chain(rk).filter(|k| sk.insert(*k)).collect()
    } else {
        rk.into_iter().chain(fk).filter(|k| sk.insert(*k)).collect()
    };

    Some((ps, ks))
}

fn main() {
    let limit = env_usize("LIMIT", 16);
    let fronts_s = env_str("FRONTS", "w2,w0,w1");
    let rears_s = env_str("REARS", "rear_new13_fm987_c0_PL16,rear_new11_fm987_c1_PL16");
    let out_dir = env_str("OUT", &format!("{HOOK_DIR}/hybrid_3to2"));
    let scan_secs = env_usize("SCAN", 45) as u64;
    let evo_secs = env_usize("EVO", 90) as u64;
    let until_scan = env_i32("UNTIL_SCAN", 60);
    let until_evo = env_i32("UNTIL_EVO", 150);
    let allow_c0_t = env_usize("ALLOW_C0T", 1) != 0;
    let max_add_scan = env_usize("ADD", 3);
    let max_add_evo = env_usize("MAX_ADD", 5);
    let threads = env_usize("THREADS", 6).min(6);
    let n1_lo = env_i32("N1_LO", 2);
    let n1_hi = env_i32("N1_HI", 6);
    let n2_lo = env_i32("N2_LO", 1);
    let n2_hi = env_i32("N2_HI", 6);
    let use_mx = env_usize("MX", 1) != 0;

    let codes = piston_codes();
    let fronts: Vec<HookHalf> = fronts_s.split(',').map(|n| load_half(&format!("{WEAK_DIR}/{n}"), n, false)).collect();
    let rears: Vec<HookHalf> = rears_s.split(',').map(|n| load_half(&format!("{HOOK_DIR}/{n}"), n, true)).collect();

    for f in &fronts {
        println!("FRONT {}: {}b, {}k, ch={}..{}", f.name, f.ps.len(), f.ks.len(), f.l_min, f.l_max);
    }
    for r in &rears {
        println!("REAR  {}: {}b, {}k, ch={}..{}", r.name, r.ps.len(), r.ks.len(), r.l_min, r.l_max);
    }

    // Build jobs: (fi, ri, lk, m1, mx, par_r)
    // Match `m1`'s rest phase to `(lk_rest + 1) mod 5`!
    let mut jobs: Vec<(usize, usize, i32, i32, bool, bool)> = Vec::new();
    for (fi, f) in fronts.iter().enumerate() {
        for (ri, r) in rears.iter().enumerate() {
            for n1 in n1_lo..=n1_hi {
                let lk = f.l_min + n1 - 1;
                let Some(&lk_r) = f.layer_rest.get(&lk) else { continue };
                let want_m1_r = (lk_r + 1) % 5;
                for n2 in n2_lo..=n2_hi {
                    let m1 = r.l_max - n2 + 1;
                    if m1 < r.l_min + 2 { continue; }
                    if r.layer_rest.get(&m1) != Some(&want_m1_r) { continue; }
                    for &mx in (if use_mx { &[false, true][..] } else { &[false][..] }) {
                        for &par_r in &[false, true] {
                            jobs.push((fi, ri, lk, m1, mx, par_r));
                        }
                    }
                }
            }
        }
    }
    let mut r0 = Rng(20261231);
    for i in (1..jobs.len()).rev() { jobs.swap(i, r0.n(i + 1)); }
    println!("Jobs: {}, LIMIT={limit}, threads={threads}, scan={scan_secs}s, evo={evo_secs}s", jobs.len());

    let t0 = std::time::Instant::now();
    let nx = AtomicUsize::new(0);
    let tested = AtomicUsize::new(0);
    let fronts_r = &fronts;
    let rears_r = &rears;
    let jobs_r = &jobs;
    let nx_r = &nx;
    let te_r = &tested;

    let mut hits: Vec<HybCand> = std::thread::scope(|scope| {
        let hs: Vec<_> = (0..threads).map(|th| scope.spawn(move || {
            let mut sim = Sim::new();
            let mut _rng = Rng(99173 * (th as u64 + 1) + 7);
            let mut out: Vec<HybCand> = Vec::new();
            loop {
                let ji = nx_r.fetch_add(1, Relaxed);
                if ji >= jobs_r.len() || t0.elapsed().as_secs() > scan_secs { break; }
                let (fi, ri, lk, m1, mx, par_r) = jobs_r[ji];
                let f = &fronts_r[fi];
                let r = &rears_r[ri];
                let lk_rest = f.layer_rest[&lk];
                let fm: [bool; 5] = [0, 1, 2, 3, 4].map(|q| q != lk_rest);

                // Collect lk's glue blocks at q=0!
                let lk_glue_idx: Vec<usize> = (0..f.ps.len()).filter(|&i| f.ps[i].tag == 2 && f.ps[i].l == lk && is_glue(f.ps[i].block)).collect();
                if lk_glue_idx.is_empty() { continue; }
                let lk_gkind = f.ps[lk_glue_idx[0]].block;
                let lk_g0: HashSet<Pos> = lk_glue_idx.iter().map(|&i| f.pos5[i][0]).collect();

                // Collect m1's 2 Q2 pullers (facing north, sticky=1)!
                let m1_q2: Vec<usize> = (0..r.ps.len())
                    .filter(|&i| r.ps[i].tag == 2 && r.ps[i].l == m1 && matches!(r.ps[i].block, Block::Piston { sticky: true, face: 2, .. }))
                    .collect();
                if m1_q2.len() != 2 { continue; }
                let tf0 = |p: Pos| if mx { [-p[0], p[1], p[2]] } else { p };
                let q1_0 = tf0(r.pos5[m1_q2[0]][0]);
                let q2_0 = tf0(r.pos5[m1_q2[1]][0]);
                let y_lo = q1_0[1].min(q2_0[1]);
                let y_hi = q1_0[1].max(q2_0[1]);
                let bx = if mx { q1_0[0] + 1 } else { q1_0[0] - 1 };
                let bz = q1_0[2].max(q2_0[2]);
                // Exact proven `b5lo` slime bar in transformed rear frame!
                let b5: Vec<Pos> = (y_lo..=y_hi).map(|y| [bx, y, bz]).chain(std::iter::once([bx, y_lo, bz - 1])).collect();

                // Check collisions using last 3 layers of f (`lk-2..=lk`) vs first 3 layers of r (`m1..=m1+2`)
                let f_sel: Vec<usize> = (0..f.ps.len()).filter(|&i| f.ps[i].tag <= 1 || (f.ps[i].l >= lk - 3 && f.ps[i].l <= lk)).collect();
                let r_sel: Vec<usize> = (0..r.ps.len()).filter(|&i| r.ps[i].tag >= 3 || (r.ps[i].l >= m1 && r.ps[i].l <= m1 + 3)).collect();
                let fp: Vec<HashSet<Pos>> = (0..5).map(|q| f_sel.iter().map(|&i| f.pos5[i][q]).collect()).collect();
                let rp: Vec<Vec<Pos>> = (0..5).map(|q| r_sel.iter().map(|&i| tf0(r.pos5[i][q])).collect()).collect();
                let f_all_f0: HashSet<Pos> = (0..5)
                    .flat_map(|q| f_sel.iter().map(move |&i| { let p = f.pos5[i][q]; [p[0], p[1], p[2] - made(&fm, q)] }))
                    .collect();

                // Align every point of b5 onto every glue block of lk!
                let mut seen_off = HashSet::new();
                for &g in &lk_g0 {
                    for &bp in &b5 {
                        let off = sub(g, bp);
                        if !seen_off.insert(off) { continue; }
                        if (0..5).any(|q| rp[q].iter().any(|&p| fp[q].contains(&add(p, off)))) {
                            continue;
                        }
                        // Compute missing cells of b5 on lk
                        let miss: Vec<Pos> = b5.iter().map(|&p| add(p, off)).filter(|p| !lk_g0.contains(p)).collect();
                        if miss.len() > max_add_scan { continue; }
                        if miss.iter().any(|p| f_all_f0.contains(p)) { continue; }
                        // Also make sure miss doesn't hit r at any phase
                        let r_hit = miss.iter().any(|&c| {
                            (0..5).any(|q| {
                                let cq = [c[0], c[1], c[2] + made(&fm, q)];
                                rp[q].iter().any(|&p| add(p, off) == cq)
                            })
                        });
                        if r_hit { continue; }
                        // Use lk's own glue kind for `miss` (Wait: also test opposite glue!)
                        let alt_g = flip_glue(lk_gkind);
                        let g_opts: &[Block] = if miss.is_empty() { &[lk_gkind] } else { &[lk_gkind, alt_g] };
                        for &gbl in g_opts {
                            let add_lk: Vec<(Pos, Block)> = miss.iter().map(|&p| (p, gbl)).collect();
                            for &dm in &[0u8, 1, 2, 4, 8, 14, 15] {
                                for &ko in &[0u8, 1] {
                                    let mut cand = HybCand {
                                        score: 0, tag: 0, moves: 0, max_st: 0,
                                        fi, ri, lk, m1, off, mx, par_r,
                                        add_lk: add_lk.clone(), add_m1: vec![],
                                        drop_lk: dm, k_order: ko, mix: 0,
                                    };
                                    let Some((ps, ks)) = assemble_hybrid(f, r, &cand) else { continue };
                                    te_r.fetch_add(1, Relaxed);
                                    let (sc, tg, mv, mst) = check_hybrid(&mut sim, codes, &ps, &ks, until_scan, limit, allow_c0_t);
                                    cand.score = sc; cand.tag = tg; cand.moves = mv; cand.max_st = mst;
                                    if sc >= 14 {
                                        out.push(cand);
                                        if sc == until_scan {
                                            break;
                                        }
                                    }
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
        })).collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });

    hits.sort_by_key(|h| (std::cmp::Reverse((h.score, h.moves)), h.add_lk.len(), h.max_st));
    let mut hist: BTreeMap<(i32, u8), usize> = BTreeMap::new();
    for h in &hits { *hist.entry((h.score, h.tag)).or_insert(0) += 1; }
    println!(
        "SCAN done: jobs {}/{}, tested {}, {:?}, hits {}, hist(t,tag) {:?}",
        nx.load(Relaxed).min(jobs.len()), jobs.len(), tested.load(Relaxed), t0.elapsed(), hits.len(), hist
    );

    // Quick dump of any immediate full scan winners!
    std::fs::create_dir_all(&out_dir).unwrap();
    let mut saved_full = 0usize;
    for h in hits.iter().filter(|h| h.score == until_scan).take(20) {
        let f = &fronts[h.fi]; let r = &rears[h.ri];
        if let Some((ps, ks)) = assemble_hybrid(f, r, h) {
            let mut pls = Vec::new();
            for pl in 14..=26 {
                let q = check_hybrid(&mut Sim::new(), codes, &ps, &ks, 900, pl, allow_c0_t);
                if q.0 == 900 { pls.push(pl); }
            }
            println!(
                "  FULL SCAN WIN: {}+{} lk={} m1={} mx={} par={} add={} dm={} ko={} mst={} blk={} | 900gt PLs={:?}",
                f.name, r.name, h.lk, h.m1, h.mx, h.par_r, h.add_lk.len(), h.drop_lk, h.k_order, h.max_st, ps.len(), pls
            );
            if !pls.is_empty() {
                let mn = pls[0];
                save_machine(&format!("{out_dir}/hyb{saved_full}_{}_{}_N1{}_N2{}_PL{mn}", f.name, r.name, h.lk - f.l_min + 1, r.l_max - h.m1 + 1), &ps, &ks);
                saved_full += 1;
            }
        }
    }

    // EVO repair on top diverse seeds (even if we already found some full wins, search for even lighter/lower-PL ones!)
    let mut seeds: Vec<HybCand> = Vec::new();
    let mut cnt: HashMap<(usize, usize, i32, bool), usize> = HashMap::new();
    for h in &hits {
        let c = cnt.entry((h.fi, h.ri, h.lk - fronts[h.fi].l_min, h.mx)).or_insert(0);
        *c += 1;
        if *c <= 6 && seeds.len() < 300 {
            seeds.push(h.clone());
        }
    }
    println!("EVO starting on {} seeds ({}s, until={until_evo}, LIMIT={limit})", seeds.len(), evo_secs);
    let t1 = std::time::Instant::now();
    let sx = AtomicUsize::new(0);
    let sx_r = &sx;
    let seeds_r = &seeds;

    let mut won: Vec<HybCand> = std::thread::scope(|scope| {
        let hs: Vec<_> = (0..threads).map(|th| scope.spawn(move || {
            let mut sim = Sim::new();
            let mut rng = Rng(55551 * (th as u64 + 3) + 19);
            let mut out = Vec::new();
            if seeds_r.is_empty() { return out; }
            loop {
                if t1.elapsed().as_secs() > evo_secs { break; }
                let si = sx_r.fetch_add(1, Relaxed);
                if si >= seeds_r.len() * 3 { break; }
                let mut cur = seeds_r[si % seeds_r.len()].clone();
                let f = &fronts_r[cur.fi]; let r = &rears_r[cur.ri];
                let mut top = cur.clone();
                let mut calm = 0usize;
                let lk_glue_base: Vec<(Pos, Block)> = f.ps.iter().filter(|p| p.tag == 2 && p.l == cur.lk && is_glue(p.block)).map(|p| (p.at, p.block)).collect();
                let m1_glue_base: Vec<(Pos, Block)> = r.ps.iter().filter(|p| p.tag == 2 && p.l == cur.m1 && is_glue(p.block)).map(|p| (p.at, p.block)).collect();

                for k in 0..2500 {
                    if k % 64 == 0 && t1.elapsed().as_secs() > evo_secs { break; }
                    let mut h = cur.clone();
                    for _ in 0..1 + rng.n(3) {
                        let on_m1 = rng.n(2) == 0;
                        match rng.n(12) {
                            0..=5 => {
                                let gl: Vec<(Pos, Block)> = if on_m1 {
                                    m1_glue_base.iter().copied().chain(h.add_m1.iter().filter(|a| is_glue(a.1)).copied()).collect()
                                } else {
                                    lk_glue_base.iter().copied().chain(h.add_lk.iter().filter(|a| is_glue(a.1)).copied()).collect()
                                };
                                if gl.is_empty() { continue; }
                                let g = gl[rng.n(gl.len())];
                                let np = jsim::step(g.0, rng.n(6) as u8);
                                let bl = match rng.n(14) {
                                    0..=4 => g.1,
                                    5..=7 => Block::Glass,
                                    8..=10 => Block::Redstone,
                                    11 => Block::Terracotta(2),
                                    _ => Block::Piston { sticky: rng.n(2) == 0, face: if rng.n(2) == 0 { 2 } else { 3 }, extended: false },
                                };
                                let v = if on_m1 { &mut h.add_m1 } else { &mut h.add_lk };
                                if v.len() < max_add_evo && !v.iter().any(|a| a.0 == np) {
                                    v.push((np, bl));
                                }
                            }
                            6..=7 => {
                                let v = if on_m1 { &mut h.add_m1 } else { &mut h.add_lk };
                                if !v.is_empty() { let i = rng.n(v.len()); v.swap_remove(i); }
                            }
                            8 => {
                                let v = if on_m1 { &mut h.add_m1 } else { &mut h.add_lk };
                                if !v.is_empty() {
                                    let i = rng.n(v.len());
                                    v[i].1 = [Block::Slime, Block::Honey, Block::Glass, Block::Redstone, Block::Terracotta(2)][rng.n(5)];
                                }
                            }
                            9 => match rng.n(4) {
                                0 => h.drop_lk ^= 1 << rng.n(4),
                                1 => h.par_r = !h.par_r,
                                2 => { h.k_order ^= 1; h.mix = 0; }
                                _ => h.mix = 1 + rng.n(20000) as u64,
                            },
                            _ => {}
                        }
                    }
                    let Some((ps, ks)) = assemble_hybrid(f, r, &h) else { continue };
                    let (sc, tg, mv, mst) = check_hybrid(&mut sim, codes, &ps, &ks, until_evo, limit, allow_c0_t);
                    h.score = sc; h.tag = tg; h.moves = mv; h.max_st = mst;
                    calm += 1;
                    let sz = |x: &HybCand| (x.add_lk.len() + x.add_m1.len()) as i32;
                    let key = |x: &HybCand| (x.score, x.moves, -sz(x));
                    if key(&h) >= key(&cur) || (h.score == cur.score && rng.n(6) == 0) || (h.score + 5 >= cur.score && rng.n(50) == 0) {
                        cur = h.clone();
                    }
                    if key(&h) > key(&top) {
                        if h.score > top.score { calm = 0; }
                        top = h;
                    }
                    if calm > 900 && top.score < until_evo { break; }
                }
                out.push(top);
            }
            out
        })).collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });

    won.sort_by_key(|h| (std::cmp::Reverse((h.score, h.moves)), h.add_lk.len() + h.add_m1.len()));
    let mut wh: BTreeMap<(i32, u8), usize> = BTreeMap::new();
    for h in &won { *wh.entry((h.score, h.tag)).or_insert(0) += 1; }
    println!("EVO done ({} results, {:?}): {:?}", won.len(), t1.elapsed(), wh);

    for (i, h) in won.iter().take(12).enumerate() {
        let f = &fronts[h.fi]; let r = &rears[h.ri];
        println!(
            "HYB {i}: t={} tag={} mv={} mst={} {}+{} lk={} m1={} mx={} par={} off={:?} add_lk={:?} add_m1={:?} dm={} ko={} mix={}",
            h.score, h.tag, h.moves, h.max_st, f.name, r.name, h.lk, h.m1, h.mx, h.par_r, h.off, h.add_lk, h.add_m1, h.drop_lk, h.k_order, h.mix
        );
        if h.score == until_evo {
            if let Some((ps, ks)) = assemble_hybrid(f, r, h) {
                let mut pls = Vec::new();
                for pl in 14..=26 {
                    let q = check_hybrid(&mut Sim::new(), codes, &ps, &ks, 900, pl, allow_c0_t);
                    if q.0 == 900 { pls.push(pl); }
                }
                println!("   900gt PL sweep: {:?}", pls);
                save_machine(&format!("{out_dir}/evo{i}_{}_{}_N1{}_N2{}_PL{}", f.name, r.name, h.lk - f.l_min + 1, r.l_max - h.m1 + 1, pls.first().copied().unwrap_or(0)), &ps, &ks);
            }
        }
    }
}
