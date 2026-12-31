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

/// Remove the single +1-block widener from boundary layer `m1` (so the seam layer is a clean 12 b/l PL12# layer!)
/// Exact widener positions relative to each layer's anchor/shape, identified by matching the repeating layer difference
/// OR directly stripping the unique block that distinguishes adapted w1 from base PL12# layer!
fn strip_widener_at_layer(ps: &mut Vec<Piece>, ks: &mut Vec<Pos>, target_l: i32, chain_kind: &str) {
    // Wait: we can identify the exact widener block on each adapted chain:
    // - new_13_straight_w1: `(0,4,-1):S` -> in layer l, the slime/honey block at `y=4` with minimum z among its layer's glue!
    //   Wait: check new_13_straight layer 12:
    //   (12,0,23)H, (12,0,24)H, (12,1,23)H, (12,2,23)H, (12,3,23)H, (12,4,22)H*, (12,4,23)H  --> (y=4, min_z)!
    // - new_11_diagonal_down_w1: `(0,2,2):G` -> the UNIQUE `Block::Glass`? Wait: in specs it's `(0,2,2):G` -> check `Glass`!
    // - chain_2_w1: `(1,2,3):G` -> check `Glass`!
    // - chain_1_w1: `(1,0,1):G` -> check `Glass`!
    // - new_3_diagonal_down_w1: `(0,1,3):G` -> check `Glass`!
    let drop_pos: Option<Pos> = match chain_kind {
        "new13" | "new11" => {
            // First check if there is a Glass block on target_l
            if let Some(p) = ps.iter().find(|p| p.tag == 2 && p.l == target_l && matches!(p.block, Block::Glass)).map(|p| p.at) {
                Some(p)
            } else {
                // new_13_straight_w1 widener is the glue block at max_y and min_z!
                let g: Vec<&Piece> = ps.iter().filter(|p| p.tag == 2 && p.l == target_l && is_glue(p.block)).collect();
                if g.is_empty() {
                    None
                } else {
                    let max_y = g.iter().map(|p| p.at[1]).max().unwrap();
                    g.iter()
                        .filter(|p| p.at[1] == max_y)
                        .min_by_key(|p| p.at[2])
                        .map(|p| p.at)
                }
            }
        }
        "chain2" | "chain1" | "new3" | "chain4" => {
            ps.iter().find(|p| p.tag == 2 && p.l == target_l && matches!(p.block, Block::Glass)).map(|p| p.at)
        }
        _ => None,
    };
    if let Some(dp) = drop_pos {
        ps.retain(|p| !(p.tag == 2 && p.l == target_l && p.at == dp));
        ks.retain(|&k| k != dp);
    }
}

#[derive(Clone)]
struct Half {
    name: String,
    kind: String, // "new13", "new11", "chain2", "chain1", "new3", "w0", "w1", "w2", "chain4"
    ps: Vec<Piece>,
    ks: Vec<Pos>,
    pos5: Vec<[Pos; 5]>,
    mv: Vec<[bool; 5]>,
    layer_rest: HashMap<i32, usize>,
    l_min: i32,
    l_max: i32,
}

fn load_half_from_file(prefix: &str, name: &str, kind: &str) -> Half {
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
            "engine" => 0, "added" => 1, "chain" => 2, "rear" => 3, "rear_added" => 4, _ => 2,
        };
        ps.push(Piece { at: [n(0), n(1), n(2)], block: parse_block(k), l: n(4), item: w[5].parse().unwrap(), anchor: false, mv: None, tag });
    }
    let ks: Vec<Pos> = ktxt.lines().filter(|l| !l.trim().is_empty()).map(|l| {
        let v: Vec<i32> = l.split(',').map(|x| x.parse().unwrap()).collect(); [v[0], v[1], v[2]]
    }).collect();
    finalize_half(name, kind, ps, ks)
}

fn load_chain_half(short: &str, nl: i32) -> Half {
    let ch = load_chain_spec(short);
    let (blocks, kicks) = build_chain_layers(&ch, 0, nl, false);
    let ps: Vec<Piece> = blocks.into_iter().map(|(at, block, l)| Piece { at, block, l, item: 0, anchor: false, mv: None, tag: 2 }).collect();
    let ks: Vec<Pos> = kicks.into_iter().map(|(k, _)| k).collect();
    finalize_half(&ch.name, short, ps, ks)
}

fn finalize_half(name: &str, kind: &str, ps: Vec<Piece>, ks: Vec<Pos>) -> Half {
    let codes = piston_codes();
    let mut sim = Sim::new();
    let m = Machine { blocks: ps.iter().map(|p| (p.at, p.block)).collect(), ..Machine::default() };
    sim.start(&m, 20).expect("finalize_half start");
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
    // Better: use t=15..30 shifted by -4 for pure chain halves! Wait: t=0..14 matches open ends before stall arrives!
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
    Half { name: name.into(), kind: kind.into(), ps, ks, pos5, mv, layer_rest, l_min, l_max }
}

/// Evaluate a 3+1 → 2+2 transition!
/// Checks exact `4 in 15` on:
/// - Front engine (if present)
/// - Rear engine (if present)
/// - Transition zone `lk-2 ..= lk` and `m1 ..= m1+2`!
/// Uses open-end stall margins for open chain ends (so a pure chain-to-chain transition can be watched for 90+ gt!).
fn check_trans(
    sim: &mut Sim,
    codes: [u8; 2],
    ps: &[Piece],
    ks: &[Pos],
    until: i32,
    limit: usize,
    f_open: bool,
    r_open: bool,
    f_lo: i32,
    r_hi: i32,
) -> (i32, i32, usize, usize) {
    // Returns (first_bad_tick_or_until, score_moves, bad_at_last_cyc, max_st)
    let m = Machine { blocks: ps.iter().map(|p| (p.at, p.block)).collect(), ..Machine::default() };
    if sim.start(&m, limit).is_err() { return (-1, -99999, ps.len(), 0); }
    let mut at: HashMap<Pos, usize> = m.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    if at.len() != ps.len() { return (-1, -99999, ps.len(), 0); }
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
    let mut max_st = 0usize;
    let mut total_mv = 0i32;

    for t in 0..until {
        if sim.tick().is_err() { return (t, -50000 + total_mv, ps.len(), max_st); }
        moved.iter_mut().for_each(|x| *x = false);
        for s in sim.strokes() {
            let n = s.blocks.len();
            if n > max_st { max_st = n; }
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let ids: Vec<(Pos, usize)> = s.blocks.iter().filter_map(|p| at.remove(p).map(|i| (jsim::step(*p, way), i))).collect();
            for (p, i) in ids {
                at.insert(p, i);
                // Ignore wrong-way only inside the active checked zone
                let check_i = if ps[i].tag != 2 {
                    true
                } else if ps[i].l < 100 {
                    !f_open || t < 3 * (ps[i].l - f_lo) - 15
                } else {
                    !r_open || t < 12 * (r_hi - (ps[i].l - 100)) - 20
                };
                if (way != 3 || moved[i]) && check_i {
                    return (t, -20000 + total_mv, 1, max_st);
                }
                moved[i] = true;
                z_cur[i] = p[2];
                if check_i { total_mv += 1; }
            }
        }
        if (t + 1) % 15 == 0 {
            let c = t / 15;
            let mut bad = 0usize;
            for i in 0..ps.len() {
                let check_i = if ps[i].tag != 2 {
                    true
                } else if ps[i].l < 100 {
                    !f_open || t < 3 * (ps[i].l - f_lo) - 15
                } else {
                    !r_open || t < 12 * (r_hi - (ps[i].l - 100)) - 20
                };
                if !check_i { continue; }
                let dz = z_cur[i] - z0[i];
                if dz != 4 {
                    if c == 0 && dz == 3 && matches!(ps[i].block, Block::Terracotta(_)) { continue; }
                    bad += 1;
                }
            }
            if bad > 0 {
                return (t, total_mv - (bad as i32) * 1000, bad, max_st);
            }
            z0.copy_from_slice(&z_cur);
        }
    }
    (until, total_mv, 0, max_st)
}

#[derive(Clone)]
struct TransCand {
    score: i32,
    mv: i32,
    bad: usize,
    mst: usize,
    fi: usize,
    ri: usize,
    lk: i32,
    m1: i32,
    off: Pos,
    mx: bool,
    par_r: bool,
    strip_m1: bool,
    strip_lk: bool,
    add_lk: Vec<(Pos, Block)>,
    add_m1: Vec<(Pos, Block)>,
    drop_lk: u8,
    ko: u8,
    mix: u64,
}

fn assemble(f: &Half, r: &Half, c: &TransCand) -> Option<(Vec<Piece>, Vec<Pos>)> {
    let mut fp: Vec<Piece> = Vec::new();
    let mut fk: Vec<Pos> = f.ks.clone();
    let mut lk_p = 0usize;
    for p in &f.ps {
        if p.tag <= 1 || p.l < c.lk {
            fp.push(p.clone());
        } else if p.l == c.lk {
            if matches!(p.block, Block::Piston { .. }) {
                let d = lk_p < 8 && (c.drop_lk >> lk_p) & 1 == 1;
                lk_p += 1;
                if d { continue; }
            }
            fp.push(p.clone());
        }
    }
    if c.strip_lk {
        strip_widener_at_layer(&mut fp, &mut fk, c.lk, &f.kind);
    }
    for &(pos, bl) in &c.add_lk {
        fp.push(Piece { at: pos, block: bl, l: c.lk, item: 250, anchor: false, mv: None, tag: 2 });
    }
    let kept_f: HashSet<Pos> = fp.iter().map(|p| p.at).collect();
    fk.retain(|k| kept_f.contains(k));

    let mut rp_raw: Vec<Piece> = Vec::new();
    let mut rk_raw: Vec<Pos> = r.ks.clone();
    for p in &r.ps {
        if p.tag >= 3 || p.l >= c.m1 {
            rp_raw.push(p.clone());
        }
    }
    if c.strip_m1 {
        strip_widener_at_layer(&mut rp_raw, &mut rk_raw, c.m1, &r.kind);
    }
    let tf = |p: Pos| -> Pos {
        let q = if c.mx { [-p[0], p[1], p[2]] } else { p };
        add(q, c.off)
    };
    let mut ps = fp;
    let mut kept_r: HashSet<Pos> = HashSet::new();
    for mut p in rp_raw {
        p.at = tf(p.at);
        if c.mx { p.block = mirror_x_block(p.block); }
        if p.tag == 2 {
            if c.par_r { p.block = flip_glue(p.block); }
            p.l += 100;
        }
        kept_r.insert(p.at);
        ps.push(p);
    }
    for &(pos, bl) in &c.add_m1 {
        let np = tf(pos);
        ps.push(Piece { at: np, block: bl, l: c.m1 + 100, item: 251, anchor: false, mv: None, tag: 2 });
        kept_r.insert(np);
    }
    let mut uniq = HashSet::with_capacity(ps.len());
    if !ps.iter().all(|p| uniq.insert(p.at)) { return None; }

    let rk: Vec<Pos> = rk_raw.into_iter().map(tf).filter(|k| kept_r.contains(k)).collect();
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
    } else if c.ko == 0 {
        fk.into_iter().chain(rk).filter(|k| sk.insert(*k)).collect()
    } else {
        rk.into_iter().chain(fk).filter(|k| sk.insert(*k)).collect()
    };
    Some((ps, ks))
}

fn main() {
    let limit = env_usize("LIMIT", 16);
    let mode = env_str("MODE", "hybrid"); // "hybrid" = w0/w1/w2 + rear_new13/11; "pure" = 3+1 chain + 2+2 chain
    let out_dir = env_str("OUT", &format!("{HOOK_DIR}/hybrid_3to2"));
    let evo_secs = env_usize("EVO", 90) as u64;
    let until_scan = env_i32("UNTIL_SCAN", 45);
    let until_evo = env_i32("UNTIL_EVO", 120);
    let threads = env_usize("THREADS", 6).min(6);
    let max_add_evo = env_usize("MAX_ADD", 6);
    let codes = piston_codes();

    let (fronts, rears, f_open, r_open): (Vec<Half>, Vec<Half>, bool, bool) = if mode == "pure" {
        (
            vec![load_chain_half("chain4", 24)],
            vec![
                load_chain_half("new13", 24),
                load_chain_half("new11", 24),
                load_chain_half("chain2", 24),
                load_chain_half("chain1", 24),
                load_chain_half("new3", 24),
            ],
            true,
            true,
        )
    } else {
        (
            vec![
                load_half_from_file(&format!("{WEAK_DIR}/w2"), "w2", "w2"),
                load_half_from_file(&format!("{WEAK_DIR}/w0"), "w0", "w0"),
                load_half_from_file(&format!("{WEAK_DIR}/w1"), "w1", "w1"),
            ],
            vec![
                load_half_from_file(&format!("{HOOK_DIR}/rear_new13_fm987_c0_PL16"), "new13_r16", "new13"),
                load_half_from_file(&format!("{HOOK_DIR}/rear_new11_fm987_c1_PL16"), "new11_r16", "new11"),
            ],
            false,
            false,
        )
    };

    for f in &fronts { println!("FRONT {}: {}b, ch={}..{}", f.name, f.ps.len(), f.l_min, f.l_max); }
    for r in &rears  { println!("REAR  {}: {}b, ch={}..{}", r.name, r.ps.len(), r.l_min, r.l_max); }

    // Build jobs: (fi, ri, lk, m1, mx, par_r, strip_m1, strip_lk)
    // Choose lk in front's range, m1 matched to `(lk_rest + 1) % 5`!
    let mut jobs = Vec::new();
    for (fi, f) in fronts.iter().enumerate() {
        let lk_range: Vec<i32> = if f_open { (12..=16).collect() } else { (f.l_min + 2..=f.l_min + 6).collect() };
        for (ri, r) in rears.iter().enumerate() {
            for &lk in &lk_range {
                let Some(&lk_r) = f.layer_rest.get(&lk) else { continue };
                let want_m1 = (lk_r + 1) % 5;
                let m1_base = if r_open { 8 } else { r.l_max - 6 };
                let m1_opt = (m1_base..m1_base + 5).find(|&m| r.layer_rest.get(&m) == Some(&want_m1));
                let Some(m1) = m1_opt else { continue };
                for &mx in &[false, true] {
                    for &par_r in &[false, true] {
                        for &strip_m1 in &[true, false] {
                            let strip_lk = f_open;
                            jobs.push((fi, ri, lk, m1, mx, par_r, strip_m1, strip_lk));
                        }
                    }
                }
            }
        }
    }
    let mut r0 = Rng(11223344);
    for i in (1..jobs.len()).rev() { jobs.swap(i, r0.n(i + 1)); }
    println!("MODE={mode}, LIMIT={limit}, Jobs={}, evo={evo_secs}s", jobs.len());

    let t0 = std::time::Instant::now();
    let nx = AtomicUsize::new(0);
    let tested = AtomicUsize::new(0);
    let (fr, rr, jr, nxr, ter) = (&fronts, &rears, &jobs, &nx, &tested);

    // Phase 1: Geometric scan placing m1 close behind lk (0..3 blocks offset), trying all 5 `drop_lk` +
    // seeding the 1 extra pull piston on `lk` OR 1 extra push piston on `m1`!
    let mut hits: Vec<TransCand> = std::thread::scope(|scope| {
        let hs: Vec<_> = (0..threads).map(|_| scope.spawn(move || {
            let mut sim = Sim::new();
            let mut out = Vec::new();
            loop {
                let ji = nxr.fetch_add(1, Relaxed);
                if ji >= jr.len() { break; }
                let (fi, ri, lk, m1, mx, par_r, strip_m1, strip_lk) = jr[ji];
                let f = &fr[fi]; let r = &rr[ri];
                let f_sel: Vec<usize> = (0..f.ps.len()).filter(|&i| f.ps[i].tag == 2 && f.ps[i].l >= lk - 2 && f.ps[i].l <= lk).collect();
                let r_sel: Vec<usize> = (0..r.ps.len()).filter(|&i| r.ps[i].tag == 2 && r.ps[i].l >= m1 && r.ps[i].l <= m1 + 2).collect();
                let tf0 = |p: Pos| if mx { [-p[0], p[1], p[2]] } else { p };
                let fp: Vec<HashSet<Pos>> = (0..5).map(|q| f_sel.iter().map(|&i| f.pos5[i][q]).collect()).collect();
                let rp: Vec<Vec<Pos>> = (0..5).map(|q| r_sel.iter().map(|&i| tf0(r.pos5[i][q])).collect()).collect();
                // Anchor lk centroid & m1 centroid at q=0!
                let lk_g: Vec<Pos> = (0..f.ps.len()).filter(|&i| f.ps[i].tag == 2 && f.ps[i].l == lk && is_glue(f.ps[i].block)).map(|i| f.pos5[i][0]).collect();
                let m1_g: Vec<Pos> = (0..r.ps.len()).filter(|&i| r.ps[i].tag == 2 && r.ps[i].l == m1 && is_glue(r.ps[i].block)).map(|i| tf0(r.pos5[i][0])).collect();
                if lk_g.is_empty() || m1_g.is_empty() { continue; }
                let lk_c = [0, 1, 2].map(|a| lk_g.iter().map(|p| p[a]).sum::<i32>() / lk_g.len() as i32);
                let m1_c = [0, 1, 2].map(|a| m1_g.iter().map(|p| p[a]).sum::<i32>() / m1_g.len() as i32);

                // Search tight bounding box around lk_c <-> m1_c (1 block gap in x or y or z)
                let base_off = sub(lk_c, m1_c);
                let dx_side = if mx { -1 } else { 1 };
                let mut best_local: Vec<TransCand> = Vec::new();
                for dx in (dx_side - 1)..=(dx_side + 1) {
                    for dy in -2..=2 {
                        for dz in -2..=2 {
                            let off = add(base_off, [dx, dy, dz]);
                            if (0..5).any(|q| rp[q].iter().any(|&p| fp[q].contains(&add(p, off)))) {
                                continue;
                            }
                            // Require at least 2 face-adjacent contacts between lk and m1 at q=0!
                            let mut lk_set = HashSet::new();
                            for &p in &lk_g { lk_set.insert(p); }
                            let m1_all0: Vec<Pos> = (0..r.ps.len()).filter(|&i| r.ps[i].tag == 2 && r.ps[i].l == m1).map(|i| add(tf0(r.pos5[i][0]), off)).collect();
                            let contacts = m1_all0.iter().filter(|&&p| near6(&lk_set, p)).count();
                            if contacts < 2 { continue; }

                            for &dm in &[0u8, 1, 14, 15] {
                                let cand = TransCand {
                                    score: 0, mv: 0, bad: 999, mst: 0,
                                    fi, ri, lk, m1, off, mx, par_r, strip_m1, strip_lk,
                                    add_lk: vec![], add_m1: vec![], drop_lk: dm, ko: 0, mix: 0,
                                };
                                let Some((ps, ks)) = assemble(f, r, &cand) else { continue };
                                ter.fetch_add(1, Relaxed);
                                let (sc, mv, bad, mst) = check_trans(&mut sim, codes, &ps, &ks, until_scan, limit, f_open, r_open, f.l_min, r.l_max);
                                if sc >= 14 && bad <= 20 {
                                    let mut c2 = cand;
                                    c2.score = sc; c2.mv = mv; c2.bad = bad; c2.mst = mst;
                                    best_local.push(c2);
                                }
                            }
                        }
                    }
                }
                best_local.sort_by_key(|c| (std::cmp::Reverse(c.score), c.bad, std::cmp::Reverse(c.mv)));
                best_local.truncate(4);
                out.extend(best_local);
            }
            out
        })).collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });

    hits.sort_by_key(|c| (std::cmp::Reverse(c.score), c.bad, std::cmp::Reverse(c.mv)));
    println!(
        "SCAN done: jobs {}/{}, tested {}, {:?}, hits={}, best={:?}",
        nx.load(Relaxed).min(jobs.len()), jobs.len(), tested.load(Relaxed), t0.elapsed(), hits.len(),
        hits.first().map(|h| (h.score, h.bad, h.mst, &fronts[h.fi].name, &rears[h.ri].name, h.strip_m1, h.mx, h.par_r))
    );

    // Phase 2: Deep EVO repair (Mode 1 + Mode 2: freely adds/mutates pistons, glue, redstone, terracotta, glass on BOTH lk and m1!)
    let mut seeds: Vec<TransCand> = Vec::new();
    let mut cnt: HashMap<(usize, usize, bool, bool), usize> = HashMap::new();
    for h in &hits {
        let c = cnt.entry((h.fi, h.ri, h.mx, h.strip_m1)).or_insert(0);
        *c += 1;
        if *c <= 8 && seeds.len() < 240 { seeds.push(h.clone()); }
    }
    println!("EVO starting on {} seeds ({}s, until={until_evo}, LIMIT={limit})", seeds.len(), evo_secs);

    let t1 = std::time::Instant::now();
    let sx = AtomicUsize::new(0);
    let best_bad = AtomicUsize::new(999);
    let (sxr, sr, bbr) = (&sx, &seeds, &best_bad);

    let mut won: Vec<TransCand> = std::thread::scope(|scope| {
        let hs: Vec<_> = (0..threads).map(|th| scope.spawn(move || {
            let mut sim = Sim::new();
            let mut rng = Rng(88883 * (th as u64 + 5) + 17);
            let mut out = Vec::new();
            if sr.is_empty() { return out; }
            loop {
                if t1.elapsed().as_secs() > evo_secs { break; }
                let si = sxr.fetch_add(1, Relaxed);
                if si >= sr.len() * 4 { break; }
                let mut cur = sr[si % sr.len()].clone();
                let f = &fr[cur.fi]; let r = &rr[cur.ri];
                let mut top = cur.clone();
                let mut calm = 0usize;
                let lk_g: Vec<(Pos, Block)> = f.ps.iter().filter(|p| p.tag == 2 && p.l == cur.lk && is_glue(p.block)).map(|p| (p.at, p.block)).collect();
                let m1_g: Vec<(Pos, Block)> = r.ps.iter().filter(|p| p.tag == 2 && p.l == cur.m1 && is_glue(p.block)).map(|p| (p.at, p.block)).collect();
                if lk_g.is_empty() || m1_g.is_empty() { continue; }

                for k in 0..3000 {
                    if k % 64 == 0 && t1.elapsed().as_secs() > evo_secs { break; }
                    let mut h = cur.clone();
                    for _ in 0..1 + rng.n(3) {
                        let on_m1 = rng.n(2) == 0;
                        match rng.n(14) {
                            0..=5 => {
                                let gl: Vec<(Pos, Block)> = if on_m1 {
                                    m1_g.iter().map(|&(p, b)| (p, if h.par_r { flip_glue(b) } else { b })).chain(h.add_m1.iter().filter(|a| is_glue(a.1)).copied()).collect()
                                } else {
                                    lk_g.iter().copied().chain(h.add_lk.iter().filter(|a| is_glue(a.1)).copied()).collect()
                                };
                                let g = gl[rng.n(gl.len())];
                                let np = jsim::step(g.0, rng.n(6) as u8);
                                let bl = match rng.n(16) {
                                    0..=4 => g.1,
                                    5..=7 => Block::Glass,
                                    8..=10 => Block::Redstone,
                                    11..=12 => Block::Terracotta(2),
                                    // Mode 1/2: bias pistons to sticky=1 facing=north (pull) or facing=south (push)!
                                    _ => Block::Piston { sticky: rng.n(2) == 0, face: if rng.n(2) == 0 { 2 } else { 3 }, extended: false },
                                };
                                let v = if on_m1 { &mut h.add_m1 } else { &mut h.add_lk };
                                if v.len() < max_add_evo && !v.iter().any(|a| a.0 == np) { v.push((np, bl)); }
                            }
                            6..=7 => {
                                let v = if on_m1 { &mut h.add_m1 } else { &mut h.add_lk };
                                if !v.is_empty() { let i = rng.n(v.len()); v.swap_remove(i); }
                            }
                            8..=9 => {
                                let v = if on_m1 { &mut h.add_m1 } else { &mut h.add_lk };
                                if !v.is_empty() {
                                    let i = rng.n(v.len());
                                    v[i].1 = match rng.n(6) {
                                        0 => Block::Slime,
                                        1 => Block::Honey,
                                        2 => Block::Glass,
                                        3 => Block::Redstone,
                                        4 => Block::Terracotta(2),
                                        _ => Block::Piston { sticky: rng.n(2) == 0, face: if rng.n(2) == 0 { 2 } else { 3 }, extended: false },
                                    };
                                }
                            }
                            10 => match rng.n(5) {
                                0 => h.drop_lk ^= 1 << rng.n(4),
                                1 => h.par_r = !h.par_r,
                                2 => h.strip_m1 = !h.strip_m1,
                                3 => { h.ko ^= 1; h.mix = 0; }
                                _ => h.mix = 1 + rng.n(30000) as u64,
                            },
                            11 => {
                                if rng.n(3) == 0 {
                                    let ax = rng.n(3);
                                    let d = if rng.n(2) == 0 { 1 } else { -1 };
                                    h.off[ax] += d;
                                }
                            }
                            _ => {}
                        }
                    }
                    let Some((ps, ks)) = assemble(f, r, &h) else { continue };
                    let (sc, mv, bad, mst) = check_trans(&mut sim, codes, &ps, &ks, until_evo, limit, f_open, r_open, f.l_min, r.l_max);
                    h.score = sc; h.mv = mv; h.bad = bad; h.mst = mst;
                    calm += 1;
                    let key = |x: &TransCand| (x.score, -(x.bad as i32), x.mv, -((x.add_lk.len() + x.add_m1.len()) as i32));
                    if key(&h) >= key(&cur) || (h.score == cur.score && rng.n(5) == 0) || (h.bad <= cur.bad + 2 && rng.n(40) == 0) {
                        cur = h.clone();
                    }
                    if key(&h) > key(&top) {
                        if h.score > top.score || h.bad < top.bad { calm = 0; }
                        if h.score >= 29 && h.bad < bbr.load(Relaxed) {
                            bbr.store(h.bad, Relaxed);
                            println!(
                                "  [th{th} {}s] NEW t={} bad={} mst={} {}+{} mx={} par={} sm1={} add={}+{} dm={}",
                                t1.elapsed().as_secs(), h.score, h.bad, h.mst, f.name, r.name, h.mx, h.par_r, h.strip_m1, h.add_lk.len(), h.add_m1.len(), h.drop_lk
                            );
                        }
                        top = h;
                    }
                    if calm > 1000 && top.score < until_evo { break; }
                }
                out.push(top);
            }
            out
        })).collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });

    won.sort_by_key(|h| (std::cmp::Reverse(h.score), h.bad, std::cmp::Reverse(h.mv), h.add_lk.len() + h.add_m1.len()));
    let mut hist: BTreeMap<(i32, usize), usize> = BTreeMap::new();
    for h in &won { *hist.entry((h.score, h.bad)).or_insert(0) += 1; }
    println!("EVO done ({} results, {:?}): {:?}", won.len(), t1.elapsed(), hist);

    std::fs::create_dir_all(&out_dir).unwrap();
    for (i, h) in won.iter().take(12).enumerate() {
        let f = &fronts[h.fi]; let r = &rears[h.ri];
        println!(
            "TR {i}: t={} bad={} mv={} mst={} {}+{} lk={} m1={} mx={} par={} sm1={} off={:?} add_lk={:?} add_m1={:?} dm={} ko={}",
            h.score, h.bad, h.mv, h.mst, f.name, r.name, h.lk, h.m1, h.mx, h.par_r, h.strip_m1, h.off, h.add_lk, h.add_m1, h.drop_lk, h.ko
        );
        if h.score == until_evo && h.bad == 0 {
            if let Some((ps, ks)) = assemble(f, r, h) {
                let mut pls = Vec::new();
                for pl in 14..=26 {
                    let q = check_trans(&mut Sim::new(), codes, &ps, &ks, if f_open || r_open { 150 } else { 900 }, pl, f_open, r_open, f.l_min, r.l_max);
                    if q.2 == 0 { pls.push(pl); }
                }
                println!("   VERIFY PLs: {:?}", pls);
                save_machine(&format!("{out_dir}/tr{i}_{}_{}_PL{}", f.name, r.name, pls.first().copied().unwrap_or(0)), &ps, &ks);
            }
        }
    }
}
