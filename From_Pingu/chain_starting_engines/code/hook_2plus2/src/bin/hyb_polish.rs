use hook_2plus2::*;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

const WEAK_DIR: &str = "/home/dryhb/Documents/MC/AI/Slimestone-killer/From_Pingu/Chains_work_code/chains_joined_restart/join/A/hook/weak";
const HOOK_DIR: &str = "/home/dryhb/Documents/MC/AI/Slimestone-killer/From_Pingu/chain_starting_engines/hook_2plus2";

fn load_p(prefix: &str) -> (Vec<Piece>, Vec<Pos>) {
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
    let ks = ktxt.lines().filter(|l| !l.trim().is_empty()).map(|l| {
        let v: Vec<i32> = l.split(',').map(|x| x.parse().unwrap()).collect(); [v[0], v[1], v[2]]
    }).collect();
    (ps, ks)
}

fn flip_glue(b: Block) -> Block {
    match b { Block::Slime => Block::Honey, Block::Honey => Block::Slime, x => x }
}

/// Remove the single +1-block widener on boundary layer `target_l` (so m1 is a clean 12 b/l PL12# layer!).
fn widener_index(rr: &[Piece], target_l: i32, variant: &str) -> Option<usize> {
    if variant == "new11" {
        rr.iter().position(|p| p.tag == 2 && p.l == target_l && matches!(p.block, Block::Glass))
            .or_else(|| {
                let gs: Vec<(usize, &Piece)> = rr.iter().enumerate().filter(|(_, p)| p.tag == 2 && p.l == target_l && is_glue(p.block)).collect();
                let max_y = gs.iter().map(|(_, p)| p.at[1]).max()?;
                gs.iter().filter(|(_, p)| p.at[1] == max_y).min_by_key(|(_, p)| p.at[2]).map(|&(i, _)| i)
            })
    } else {
        // new13: `(0,4,-1):S` -> max_y, min_z glue block on layer `target_l`
        let gs: Vec<(usize, &Piece)> = rr.iter().enumerate().filter(|(_, p)| p.tag == 2 && p.l == target_l && is_glue(p.block)).collect();
        let max_y = gs.iter().map(|(_, p)| p.at[1]).max()?;
        gs.iter().filter(|(_, p)| p.at[1] == max_y).min_by_key(|(_, p)| p.at[2]).map(|&(i, _)| i)
    }
}

/// Evaluate for `until` ticks.
/// Returns (score_tick, bad_count, total_mv, max_st, fail_coords).
/// Notice: `fail_coords` are the ACTUAL world coordinates at t=0 of the failing blocks so EVO can target them directly!
fn eval(
    sim: &mut Sim,
    codes: [u8; 2],
    ps: &[Piece],
    ks: &[Pos],
    until: i32,
    limit: usize,
) -> (i32, usize, i32, usize, Vec<Pos>) {
    let m = Machine { blocks: ps.iter().map(|p| (p.at, p.block)).collect(), ..Machine::default() };
    if sim.start(&m, limit).is_err() {
        return (-1, ps.len(), 0, 0, vec![]);
    }
    let mut at: HashMap<Pos, usize> = m.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    if at.len() != ps.len() {
        return (-1, ps.len(), 0, 0, vec![]);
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
    let mut max_st = 0usize;
    let mut total_mv = 0i32;

    for t in 0..until {
        if sim.tick().is_err() {
            return (t, ps.len(), total_mv, max_st, vec![]);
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
                    let fpos = ps[i].at;
                    return (t, 40 + (if moved[i] { 1 } else { 0 }), total_mv, max_st, vec![fpos]);
                }
                moved[i] = true;
                z_cur[i] = p[2];
                total_mv += 1;
            }
        }
        if (t + 1) % 15 == 0 {
            let c = t / 15;
            let mut bad = 0usize;
            let mut fcoords = Vec::new();
            for i in 0..ps.len() {
                let dz = z_cur[i] - z0[i];
                if dz != 4 {
                    if c == 0 && dz == 3 && matches!(ps[i].block, Block::Terracotta(_)) { continue; }
                    bad += 1;
                    if fcoords.len() < 8 {
                        fcoords.push(ps[i].at);
                    }
                }
            }
            if bad > 0 {
                return (t, bad, total_mv - (bad as i32) * 1000, max_st, fcoords);
            }
            z0.copy_from_slice(&z_cur);
        }
    }
    (until, 0, total_mv, max_st, vec![])
}

#[derive(Clone)]
struct St {
    t: i32,
    bad: usize,
    mv: i32,
    mst: usize,
    fcoords: Vec<Pos>,
    add_lk: Vec<(Pos, Block)>,
    add_m1: Vec<(Pos, Block)>,
    drop_lk: u8,    // bits of lk's pistons (0..4)
    drop_m1: u16,   // bits of m1's blocks (0..13)
    strip_m1: bool, // clean 12 b/l boundary on m1 (keeps widener on repeating layers!)
    par_r: bool,
    ko: u8,
    mix: u64,
    extra_kicks: Vec<Pos>, // optional extra kick positions for added seam pistons!
}

fn main() {
    let variant = env_str("VAR", "new11"); // "new11" or "new13"
    let front_name = env_str("FRONT", "w2"); // "w0", "w1", or "w2"
    let limit = env_usize("LIMIT", 16);
    let secs = env_usize("SECS", 90) as u64;
    let until = env_i32("UNTIL", 150);
    let threads = env_usize("THREADS", 6).min(6);
    let max_add = env_usize("MAX_ADD", 9);
    let start_sm1 = env_usize("STRIP_M1", 1) != 0;
    let seed_mode = env_str("SEED", "all"); // "all", "b4", "top0"
    let out_dir = format!("{HOOK_DIR}/hybrid_3to2");
    std::fs::create_dir_all(&out_dir).unwrap();
    let codes = piston_codes();

    let (w2, w2k) = load_p(&format!("{WEAK_DIR}/{front_name}"));
    let (mut lk, mut m1, mut off, r_file, init_lk, init_m1, init_dm, init_par) = if variant == "new13" {
        (
            3i32, 17i32, [-13, -2, -23],
            format!("{HOOK_DIR}/rear_new13_fm987_c0_PL16"),
            vec![
                ([3, -1, -7], Block::Slime),
                ([3, 0, -7], Block::Slime),
                ([3, 1, -7], Block::Slime),
                ([3, -1, -8], Block::Slime),
            ],
            vec![],
            3u8,
            false,
        )
    } else {
        (
            3i32, 22i32, [-18, -4, -14],
            format!("{HOOK_DIR}/rear_new11_fm987_c1_PL16"),
            vec![
                ([3, -1, -7], Block::Slime),
                ([3, 0, -7], Block::Slime),
                ([3, 1, -7], Block::Slime),
                ([3, 1, -8], Block::Slime),
            ],
            vec![],
            3u8,
            false,
        )
    };
    if let Ok(v) = std::env::var("LK") { lk = v.parse().unwrap(); }
    if let Ok(v) = std::env::var("M1") { m1 = v.parse().unwrap(); }
    if let Ok(v) = std::env::var("OFF") {
        let xs: Vec<i32> = v.split(',').map(|s| s.parse().unwrap()).collect();
        off = [xs[0], xs[1], xs[2]];
    }
    let (rr, rrk) = load_p(&r_file);
    let wid_idx = widener_index(&rr, m1, &variant);
    // Auto-compute exact missing b5lo cells whenever using custom FRONT / LK / M1 / OFF!
    let custom_geom = front_name != "w2" || lk != 3
        || (variant == "new13" && (m1 != 17 || off != [-13, -2, -23]))
        || (variant == "new11" && (m1 != 22 || off != [-18, -4, -14]));
    let init_lk: Vec<(Pos, Block)> = if custom_geom {
        let f_set: HashSet<Pos> = w2.iter().filter(|p| p.tag <= 1 || p.l <= lk).map(|p| p.at).collect();
        let q2s: Vec<Pos> = rr.iter().filter(|p| p.tag == 2 && p.l == m1 && matches!(p.block, Block::Piston { sticky: true, face: 2, .. })).map(|p| add(p.at, off)).collect();
        let mut miss = Vec::new();
        if q2s.len() == 2 {
            let y_lo = q2s[0][1].min(q2s[1][1]);
            let y_hi = q2s[0][1].max(q2s[1][1]);
            let bx = q2s[0][0] - 1;
            let bz = q2s[0][2].max(q2s[1][2]);
            for y in y_lo..=y_hi {
                let p = [bx, y, bz];
                if !f_set.contains(&p) { miss.push((p, Block::Slime)); }
            }
            let p2 = [bx, y_lo, bz - 1];
            if !f_set.contains(&p2) { miss.push((p2, Block::Slime)); }
        }
        println!("AUTO b5lo missing cells ({}): {:?}", miss.len(), miss);
        miss
    } else {
        init_lk
    };
    println!("FRONT={front_name} VAR={variant} SEED={seed_mode} LIMIT={limit} SECS={secs} lk={lk} m1={m1} off={off:?} strip_m1_init={start_sm1} wid_idx={wid_idx:?} ({:?})", wid_idx.map(|i| rr[i].at));

    let lk_g: Vec<(Pos, Block)> = w2.iter().filter(|p| p.tag == 2 && p.l == lk && is_glue(p.block)).map(|p| (p.at, p.block)).collect();
    let m1_g: Vec<(Pos, Block)> = rr.iter().filter(|p| p.tag == 2 && p.l == m1 && is_glue(p.block)).map(|p| (add(p.at, off), p.block)).collect();
    let lk_p_idx: Vec<usize> = (0..w2.len()).filter(|&i| w2[i].tag == 2 && w2[i].l == lk && matches!(w2[i].block, Block::Piston { .. })).collect();
    let m1_b_idx: Vec<usize> = (0..rr.len()).filter(|&i| rr[i].tag == 2 && rr[i].l == m1).collect();
    // Explicitly record lk's seam piston positions for targeted mutations!
    let lk_seam_pts: Vec<Pos> = lk_p_idx.iter().map(|&i| w2[i].at).collect();
    println!("lk={lk} seam pistons: {:?}", lk_seam_pts);

    let build = |st: &St| -> Option<(Vec<Piece>, Vec<Pos>)> {
        let mut ps = Vec::with_capacity(w2.len() + rr.len());
        let mut fk_keep = HashSet::new();
        for (i, p) in w2.iter().enumerate() {
            if p.tag <= 1 || p.l < lk {
                ps.push(p.clone()); fk_keep.insert(p.at);
            } else if p.l == lk {
                if let Some(pos) = lk_p_idx.iter().position(|&x| x == i) {
                    if pos < 8 && (st.drop_lk >> pos) & 1 == 1 { continue; }
                }
                ps.push(p.clone()); fk_keep.insert(p.at);
            }
        }
        for &(p, b) in &st.add_lk {
            ps.push(Piece { at: p, block: b, l: lk, item: 250, anchor: false, mv: None, tag: 2 });
            fk_keep.insert(p);
        }
        let mut rk_keep = HashSet::new();
        for (i, p) in rr.iter().enumerate() {
            if p.tag >= 3 || p.l >= m1 {
                if st.strip_m1 && wid_idx == Some(i) { continue; }
                if let Some(pos) = m1_b_idx.iter().position(|&x| x == i) {
                    if pos < 16 && (st.drop_m1 >> pos) & 1 == 1 { continue; }
                }
                let mut q = p.clone();
                q.at = add(p.at, off);
                if q.tag == 2 {
                    if st.par_r { q.block = flip_glue(q.block); }
                    q.l += 100;
                }
                ps.push(q.clone()); rk_keep.insert(q.at);
            }
        }
        for &(p, b) in &st.add_m1 {
            ps.push(Piece { at: p, block: b, l: m1 + 100, item: 251, anchor: false, mv: None, tag: 2 });
            rk_keep.insert(p);
        }
        let mut seen = HashSet::with_capacity(ps.len());
        if !ps.iter().all(|p| seen.insert(p.at)) { return None; }
        let fk: Vec<Pos> = w2k.iter().copied().filter(|k| fk_keep.contains(k)).collect();
        let rk: Vec<Pos> = rrk.iter().map(|&k| add(k, off)).filter(|k| rk_keep.contains(k)).collect();
        let mut all_k: Vec<Pos> = Vec::with_capacity(fk.len() + rk.len() + st.extra_kicks.len());
        if st.ko == 0 {
            all_k.extend(fk); all_k.extend(rk);
        } else {
            all_k.extend(rk); all_k.extend(fk);
        }
        // Only keep extra_kicks that actually point to a piston!
        let pset: HashSet<Pos> = ps.iter().filter(|p| matches!(p.block, Block::Piston { .. })).map(|p| p.at).collect();
        for &ek in &st.extra_kicks {
            if pset.contains(&ek) { all_k.push(ek); }
        }
        let mut sk = HashSet::new();
        all_k.retain(|k| sk.insert(*k));
        let ks = if st.mix > 0 {
            let mut rng = Rng(st.mix.wrapping_mul(0x9E3779B97F4A7C15) | 1);
            let mut v = all_k;
            for i in (1..v.len()).rev() { v.swap(i, rng.n(i + 1)); }
            v
        } else {
            all_k
        };
        Some((ps, ks))
    };

    // Seed with b4 clean bases AND exact best TOP0 states discovered earlier!
    let mut seeds: Vec<St> = Vec::new();
    let push_seed = |seeds: &mut Vec<St>, st: St| {
        if let Some((ps, ks)) = build(&st) {
            let q = eval(&mut Sim::new(), codes, &ps, &ks, until, limit);
            if q.0 >= 0 {
                let mut s2 = st;
                s2.t = q.0; s2.bad = q.1; s2.mv = q.2; s2.mst = q.3; s2.fcoords = q.4;
                seeds.push(s2);
            }
        }
    };
    if seed_mode == "best16" || seed_mode == "all" {
        if variant == "new13" && front_name == "w2" && lk == 3 && off == [-13, 1, -23] {
            // AMAZING PL16 bad=1 winner (137b, max_st=16, lk+=1, m1+=3)!
            push_seed(&mut seeds, St {
                t: 0, bad: 999, mv: 0, mst: 0, fcoords: vec![[4, 1, -10], [4, 5, -8], [2, 4, -8]],
                add_lk: vec![([3, 4, -6], Block::Redstone)],
                add_m1: vec![([3, 3, -7], Block::Redstone), ([2, 4, -9], Block::Slime), ([3, 4, -9], Block::Slime)],
                drop_lk: 1, drop_m1: 512, strip_m1: false, par_r: true, ko: 1, mix: 21857, extra_kicks: vec![],
            });
            // Variant with dm1=0 (keeps [4,4,-7]R!) and strip_m1=true!
            push_seed(&mut seeds, St {
                t: 0, bad: 999, mv: 0, mst: 0, fcoords: vec![[4, 1, -10], [4, 5, -8], [2, 4, -8]],
                add_lk: vec![([3, 4, -6], Block::Redstone)],
                add_m1: vec![([3, 3, -7], Block::Redstone), ([2, 4, -9], Block::Slime), ([3, 4, -9], Block::Slime)],
                drop_lk: 1, drop_m1: 0, strip_m1: true, par_r: true, ko: 1, mix: 21857, extra_kicks: vec![],
            });
            // Variant with [3,4,-6] removed / [3,4,-7]S
            push_seed(&mut seeds, St {
                t: 0, bad: 999, mv: 0, mst: 0, fcoords: vec![[4, 1, -10], [4, 5, -8], [2, 4, -8]],
                add_lk: vec![([3, 4, -6], Block::Redstone)],
                add_m1: vec![([3, 3, -7], Block::Redstone), ([2, 4, -9], Block::Slime), ([3, 4, -9], Block::Slime)],
                drop_lk: 1, drop_m1: 512, strip_m1: true, par_r: true, ko: 1, mix: 21857, extra_kicks: vec![],
            });
            // Variant with mix=0
            push_seed(&mut seeds, St {
                t: 0, bad: 999, mv: 0, mst: 0, fcoords: vec![[4, 1, -10], [4, 5, -8], [2, 4, -8]],
                add_lk: vec![([3, 4, -6], Block::Redstone)],
                add_m1: vec![([3, 3, -7], Block::Redstone), ([2, 4, -9], Block::Slime), ([3, 4, -9], Block::Slime)],
                drop_lk: 1, drop_m1: 512, strip_m1: false, par_r: true, ko: 1, mix: 0, extra_kicks: vec![],
            });
        } else if variant == "new11" && front_name == "w2" && lk == 3 && off == [-18, -1, -14] {
            // PL16 bad=2 sm1=true winner!
            push_seed(&mut seeds, St {
                t: 0, bad: 999, mv: 0, mst: 0, fcoords: vec![[4, 1, -10], [4, 2, -11]],
                add_lk: vec![([2, 4, -9], Block::Piston { sticky: true, face: 2, extended: false })],
                add_m1: vec![([4, 2, -11], Block::Piston { sticky: false, face: 3, extended: false }), ([3, 4, -8], Block::Honey), ([3, 3, -9], Block::Honey), ([3, 4, -9], Block::Honey), ([4, 3, -7], Block::Piston { sticky: false, face: 3, extended: false }), ([3, 3, -8], Block::Terracotta(2)), ([5, 2, -10], Block::Slime)],
                drop_lk: 1, drop_m1: 13584, strip_m1: true, par_r: false, ko: 1, mix: 0, extra_kicks: vec![[4, 2, -11], [4, 3, -7]],
            });
            push_seed(&mut seeds, St {
                t: 0, bad: 999, mv: 0, mst: 0, fcoords: vec![[4, 1, -10], [4, 2, -11]],
                add_lk: vec![([3, 3, -7], Block::Redstone), ([3, 3, -6], Block::Glass)],
                add_m1: vec![([3, 5, -8], Block::Piston { sticky: true, face: 2, extended: false }), ([3, 4, -8], Block::Slime), ([2, 4, -8], Block::Piston { sticky: false, face: 3, extended: false }), ([4, 4, -8], Block::Slime), ([3, 4, -9], Block::Glass)],
                drop_lk: 3, drop_m1: 3328, strip_m1: false, par_r: false, ko: 1, mix: 16066, extra_kicks: vec![[2, 4, -8]],
            });
        }
    }
    if seed_mode == "all" || seed_mode == "top0" || seed_mode == "t29" {
        if variant == "new13" && front_name == "w2" && lk == 3 {
            // t=29 FULL CYC0 WINNER (PL17, sm1=true, clean 12 b/l m1!)
            push_seed(&mut seeds, St {
                t: 0, bad: 999, mv: 0, mst: 0, fcoords: vec![[2, 4, -8], [3, 4, -8], [3, 3, -9]],
                add_lk: vec![([3,-1,-7],Block::Slime),([3,0,-7],Block::Slime),([3,1,-7],Block::Slime),([3,4,-8],Block::Honey),([3,3,-9],Block::Honey),([3,3,-8],Block::Honey),([2,3,-4],Block::Glass)],
                add_m1: vec![([4,3,-9],Block::Honey),([5,-2,-8],Block::Terracotta(2))],
                drop_lk: 1, drop_m1: 4, strip_m1: true, par_r: false, ko: 1, mix: 28650, extra_kicks: vec![],
            });
            // Slimmed version (without stray [2,3,-4]G and [5,-2,-8]T)
            push_seed(&mut seeds, St {
                t: 0, bad: 999, mv: 0, mst: 0, fcoords: vec![[2, 4, -8], [3, 4, -8], [3, 3, -9]],
                add_lk: vec![([3,-1,-7],Block::Slime),([3,0,-7],Block::Slime),([3,1,-7],Block::Slime),([3,4,-8],Block::Honey),([3,3,-9],Block::Honey),([3,3,-8],Block::Honey)],
                add_m1: vec![([4,3,-9],Block::Honey)],
                drop_lk: 1, drop_m1: 4, strip_m1: true, par_r: false, ko: 1, mix: 28650, extra_kicks: vec![],
            });
            // Earlier PL16 sm1=true bad=2 winner
            push_seed(&mut seeds, St {
                t: 0, bad: 999, mv: 0, mst: 0, fcoords: vec![[3, 2, -8], [2, 3, -8]],
                add_lk: vec![([3,-1,-7],Block::Slime),([3,0,-7],Block::Slime),([3,1,-7],Block::Slime),([4,3,-8],Block::Honey),([3,3,-8],Block::Honey),([3,4,-8],Block::Honey)],
                add_m1: vec![([4,3,-9],Block::Piston{sticky:false,face:3,extended:false})],
                drop_lk: 3, drop_m1: 0, strip_m1: true, par_r: false, ko: 1, mix: 4274, extra_kicks: vec![],
            });
            // Same as t=29 but with mix=0 and par_r=true
            push_seed(&mut seeds, St {
                t: 0, bad: 999, mv: 0, mst: 0, fcoords: vec![[2, 4, -8], [3, 4, -8], [3, 3, -9]],
                add_lk: vec![([3,-1,-7],Block::Slime),([3,0,-7],Block::Slime),([3,1,-7],Block::Slime),([3,4,-8],Block::Honey),([3,3,-9],Block::Honey),([3,3,-8],Block::Honey)],
                add_m1: vec![([4,3,-9],Block::Honey)],
                drop_lk: 1, drop_m1: 4, strip_m1: true, par_r: true, ko: 1, mix: 28650, extra_kicks: vec![],
            });
        } else if variant == "new11" && front_name == "w2" && lk == 3 {
            // t=29 FULL CYC0 WINNER (PL17!)
            push_seed(&mut seeds, St {
                t: 0, bad: 999, mv: 0, mst: 0, fcoords: vec![[2, 4, -8], [3, 4, -8], [3, 3, -9]],
                add_lk: vec![([3,-1,-7],Block::Slime),([3,0,-7],Block::Slime),([3,1,-7],Block::Slime),([3,3,-8],Block::Honey),([2,2,-4],Block::Honey),([2,1,-4],Block::Terracotta(2))],
                add_m1: vec![([3,4,-8],Block::Honey),([4,3,-9],Block::Slime),([3,3,-9],Block::Slime)],
                drop_lk: 1, drop_m1: 384, strip_m1: false, par_r: true, ko: 1, mix: 28650, extra_kicks: vec![],
            });
            // Slimmed version (without stray [2,2,-4]H and [2,1,-4]T)
            push_seed(&mut seeds, St {
                t: 0, bad: 999, mv: 0, mst: 0, fcoords: vec![[2, 4, -8], [3, 4, -8], [3, 3, -9]],
                add_lk: vec![([3,-1,-7],Block::Slime),([3,0,-7],Block::Slime),([3,1,-7],Block::Slime),([3,3,-8],Block::Honey)],
                add_m1: vec![([3,4,-8],Block::Honey),([4,3,-9],Block::Slime),([3,3,-9],Block::Slime)],
                drop_lk: 1, drop_m1: 384, strip_m1: false, par_r: true, ko: 1, mix: 28650, extra_kicks: vec![],
            });
            // Same with strip_m1=true!
            push_seed(&mut seeds, St {
                t: 0, bad: 999, mv: 0, mst: 0, fcoords: vec![[2, 4, -8], [3, 4, -8], [3, 3, -9]],
                add_lk: vec![([3,-1,-7],Block::Slime),([3,0,-7],Block::Slime),([3,1,-7],Block::Slime),([3,3,-8],Block::Honey)],
                add_m1: vec![([3,4,-8],Block::Honey),([4,3,-9],Block::Slime),([3,3,-9],Block::Slime)],
                drop_lk: 1, drop_m1: 384, strip_m1: true, par_r: true, ko: 1, mix: 28650, extra_kicks: vec![],
            });
            // Earlier PL17 sm1=false bad=1 winner!
            push_seed(&mut seeds, St {
                t: 0, bad: 999, mv: 0, mst: 0, fcoords: vec![[4,-1,-7], [2,1,-7], [2,4,-8]],
                add_lk: vec![([3,-1,-7],Block::Redstone),([3,0,-7],Block::Slime),([3,1,-7],Block::Slime),([3,3,-8],Block::Honey),([3,2,-6],Block::Piston{sticky:false,face:3,extended:false}),([6,1,-10],Block::Slime)],
                add_m1: vec![([3,4,-8],Block::Honey),([4,3,-9],Block::Slime),([3,3,-9],Block::Slime),([4,-2,-8],Block::Terracotta(2)),([6,-1,-8],Block::Slime)],
                drop_lk: 1, drop_m1: 384, strip_m1: false, par_r: true, ko: 1, mix: 25005, extra_kicks: vec![],
            });
        }
    }
    if seed_mode == "all" || seed_mode == "b4" || seeds.is_empty() {
        for &sm1 in &[start_sm1, !start_sm1] {
            for &dlk in &[0u8, 1, 2, init_dm, 4, 8] {
                for &pr in &[init_par, !init_par] {
                    push_seed(&mut seeds, St {
                        t: 0, bad: 999, mv: 0, mst: 0, fcoords: lk_seam_pts.clone(),
                        add_lk: init_lk.clone(), add_m1: init_m1.clone(),
                        drop_lk: dlk, drop_m1: 0, strip_m1: sm1,
                        par_r: pr, ko: 1, mix: 0, extra_kicks: vec![],
                    });
                }
            }
        }
    }
    if seeds.is_empty() {
        println!("NO VALID SEEDS!");
        return;
    }
    // Print best initial seed
    seeds.sort_by_key(|x| (std::cmp::Reverse(x.t), x.bad, std::cmp::Reverse(x.mv)));
    if let Some(b0) = seeds.first() {
        println!("BEST INIT: t={} bad={} mv={} mst={} dlk={} sm1={} fcoords={:?}", b0.t, b0.bad, b0.mv, b0.mst, b0.drop_lk, b0.strip_m1, b0.fcoords);
    }

    let t0 = std::time::Instant::now();
    let best_enc = AtomicUsize::new(0);
    let saved_cnt = AtomicUsize::new(0);
    let seeds_r = &seeds;
    let br = &build;
    let bs_r = &best_enc;
    let sc_r = &saved_cnt;
    let (lkg_r, m1g_r, lkp_r) = (&lk_g, &m1_g, &lk_seam_pts);
    let out_r = &out_dir;
    let var_r = &variant;

    let m1_len = m1_b_idx.len().min(16);
    let wins: Vec<St> = std::thread::scope(|scope| {
        let hs: Vec<_> = (0..threads).map(|th| scope.spawn(move || {
            let mut sim = Sim::new();
            let mut rng = Rng(15485863 * (th as u64 + 1) + 991);
            let mut cur = seeds_r[th % seeds_r.len()].clone();
            let mut top = cur.clone();
            let mut calm = 0usize;
            let mut out = Vec::new();

            while t0.elapsed().as_secs() < secs {
                let mut h = cur.clone();
                let nmut = if rng.n(3) == 0 { 2 + rng.n(2) } else { 1 };
                for _ in 0..nmut {
                    let mode = rng.n(16);
                    match mode {
                        // TARGETED MUTATION: place/push/power directly adjacent to failing blocks (or lk's seam pistons)!
                        0..=6 => {
                            let target = if !h.fcoords.is_empty() && rng.n(4) > 0 {
                                h.fcoords[rng.n(h.fcoords.len())]
                            } else {
                                lkp_r[rng.n(lkp_r.len())]
                            };
                            // Strongly bias toward north (-z, pushes south!) and adjacent x/y!
                            let dir = match rng.n(10) {
                                0..=4 => 2u8, // north (-z)
                                5 => 3u8,     // south (+z)
                                6 => 4u8,     // west (-x)
                                7 => 5u8,     // east (+x)
                                8 => 1u8,     // up
                                _ => 0u8,     // down
                            };
                            let mut np = jsim::step(target, dir);
                            // Occasionally step 2 blocks north (piston behind air gap)
                            if rng.n(4) == 0 { np = jsim::step(np, 2); }
                            let bl = match rng.n(16) {
                                0..=3 => Block::Slime,
                                4..=6 => Block::Honey,
                                7..=9 => Block::Redstone,
                                10..=11 => Block::Glass,
                                12 => Block::Terracotta(2),
                                13..=14 => Block::Piston { sticky: rng.n(2) == 0, face: 3, extended: false },
                                _ => Block::Piston { sticky: true, face: 2, extended: false },
                            };
                            let v = if rng.n(2) == 0 { &mut h.add_m1 } else { &mut h.add_lk };
                            if v.len() < max_add && !v.iter().any(|a| a.0 == np) {
                                v.push((np, bl));
                                if matches!(bl, Block::Piston { .. }) && rng.n(2) == 0 && h.extra_kicks.len() < 4 {
                                    h.extra_kicks.push(np);
                                }
                            }
                        }
                        // Standard glue-attached add on lk or m1
                        7..=8 => {
                            let on_m1 = rng.n(2) == 0;
                            let gl: Vec<(Pos, Block)> = if on_m1 {
                                m1g_r.iter().map(|&(p, b)| (p, if h.par_r { flip_glue(b) } else { b })).chain(h.add_m1.iter().filter(|a| is_glue(a.1)).copied()).collect()
                            } else {
                                lkg_r.iter().copied().chain(h.add_lk.iter().filter(|a| is_glue(a.1)).copied()).collect()
                            };
                            if !gl.is_empty() {
                                let g = gl[rng.n(gl.len())];
                                let np = jsim::step(g.0, rng.n(6) as u8);
                                let bl = [g.1, Block::Glass, Block::Redstone, Block::Terracotta(2), Block::Piston { sticky: false, face: 3, extended: false }, Block::Piston { sticky: true, face: 2, extended: false }][rng.n(6)];
                                let v = if on_m1 { &mut h.add_m1 } else { &mut h.add_lk };
                                if v.len() < max_add && !v.iter().any(|a| a.0 == np) { v.push((np, bl)); }
                            }
                        }
                        // Remove added block
                        9..=10 => {
                            let v = if rng.n(2) == 0 { &mut h.add_m1 } else { &mut h.add_lk };
                            if !v.is_empty() { let i = rng.n(v.len()); v.swap_remove(i); }
                        }
                        // Change block type (incl. fast S <-> H flip)
                        11..=12 => {
                            let v = if rng.n(2) == 0 { &mut h.add_m1 } else { &mut h.add_lk };
                            if !v.is_empty() {
                                let i = rng.n(v.len());
                                if rng.n(2) == 0 && is_glue(v[i].1) {
                                    v[i].1 = flip_glue(v[i].1);
                                } else {
                                    v[i].1 = match rng.n(8) {
                                        0 => Block::Slime, 1 => Block::Honey, 2 => Block::Glass, 3 => Block::Redstone, 4 => Block::Terracotta(2),
                                        5 => Block::Piston { sticky: true, face: 2, extended: false },
                                        6 => Block::Piston { sticky: false, face: 3, extended: false },
                                        _ => Block::Piston { sticky: false, face: 2, extended: false },
                                    };
                                }
                                if matches!(v[i].1, Block::Piston { .. }) && rng.n(2) == 0 && h.extra_kicks.len() < 4 {
                                    h.extra_kicks.push(v[i].0);
                                }
                            }
                        }
                        // Shift an existing added block by 1 step in any direction
                        15 => {
                            let v = if rng.n(2) == 0 { &mut h.add_m1 } else { &mut h.add_lk };
                            if !v.is_empty() {
                                let i = rng.n(v.len());
                                let np = jsim::step(v[i].0, rng.n(6) as u8);
                                if !v.iter().any(|a| a.0 == np) {
                                    v[i].0 = np;
                                }
                            }
                        }
                        // Structural toggles: strip_m1, drop_lk, drop_m1, par_r, kick order, extra_kicks
                        13 => match rng.n(6) {
                            0 => h.drop_lk ^= 1 << rng.n(4),
                            1 => h.strip_m1 = !h.strip_m1,
                            2 => if m1_len > 0 { h.drop_m1 ^= 1 << rng.n(m1_len); },
                            3 => h.par_r = !h.par_r,
                            4 => { h.ko ^= 1; h.mix = 0; }
                            _ => h.mix = 1 + rng.n(50000) as u64,
                        },
                        14 => {
                            if !h.extra_kicks.is_empty() && rng.n(2) == 0 {
                                let i = rng.n(h.extra_kicks.len());
                                h.extra_kicks.swap_remove(i);
                            } else {
                                // Toggle kick on a random added piston
                                let pists: Vec<Pos> = h.add_lk.iter().chain(&h.add_m1).filter(|a| matches!(a.1, Block::Piston { .. })).map(|a| a.0).collect();
                                if !pists.is_empty() && h.extra_kicks.len() < 4 {
                                    h.extra_kicks.push(pists[rng.n(pists.len())]);
                                }
                            }
                        }
                        _ => {}
                    }
                }

                let Some((ps, ks)) = br(&h) else { continue };
                let (sc, bd, mv, mst, fcs) = eval(&mut sim, codes, &ps, &ks, until, limit);
                h.t = sc; h.bad = bd; h.mv = mv; h.mst = mst; h.fcoords = fcs;
                calm += 1;
                let sz = |x: &St| (x.add_lk.len() + x.add_m1.len()) as i32;
                let key = |x: &St| (x.t, -(x.bad as i32), x.mv, -sz(x));
                if key(&h) >= key(&cur)
                    || (h.t == cur.t && h.bad <= cur.bad + 1 && rng.n(4) == 0)
                    || (h.t + 5 >= cur.t && h.bad <= cur.bad + 3 && rng.n(40) == 0)
                {
                    cur = h.clone();
                }
                if key(&h) > key(&top) {
                    calm = 0;
                    let enc = (h.t.max(0) as usize) * 10000 + (9999usize.saturating_sub(h.bad * 10));
                    if enc > bs_r.load(Relaxed) {
                        bs_r.store(enc, Relaxed);
                        println!(
                            "  [th{th} {}s] NEW t={} bad={} mv={} mst={} sm1={} dlk={} dm1={} lk+={} m1+={} par={} ek={} fc={:?}",
                            t0.elapsed().as_secs(), h.t, h.bad, h.mv, h.mst, h.strip_m1, h.drop_lk, h.drop_m1,
                            h.add_lk.len(), h.add_m1.len(), h.par_r, h.extra_kicks.len(), h.fcoords
                        );
                    }
                    top = h;
                    if top.t == until && top.bad == 0 {
                        let id = sc_r.fetch_add(1, Relaxed);
                        if id < 8 {
                            save_machine(&format!("{out_r}/win_{var_r}_PL{limit}_{id}"), &ps, &ks);
                            println!("  *** SAVED WIN {out_r}/win_{var_r}_PL{limit}_{id} ({}b, mst={}) ***", ps.len(), top.mst);
                        }
                        out.push(top.clone());
                    }
                }
                if calm > 4000 && top.t < until {
                    calm = 0;
                    cur = if rng.n(3) == 0 { top.clone() } else { seeds_r[rng.n(seeds_r.len())].clone() };
                }
            }
            out.push(top);
            out
        })).collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });

    let mut wins = wins;
    wins.sort_by_key(|h| (std::cmp::Reverse(h.t), h.bad, h.add_lk.len() + h.add_m1.len(), h.mst));
    for (i, h) in wins.iter().take(4).enumerate() {
        println!(
            "TOP {i}: t={} bad={} mv={} mst={} sm1={} dlk={} dm1={} par={} ko={} mix={} ek={:?} lk={:?} m1={:?}",
            h.t, h.bad, h.mv, h.mst, h.strip_m1, h.drop_lk, h.drop_m1, h.par_r, h.ko, h.mix, h.extra_kicks, h.add_lk, h.add_m1
        );
        if h.t == until && h.bad == 0 {
            if let Some((ps, ks)) = build(h) {
                let mut pls = Vec::new();
                for pl in 14..=26 {
                    let q = eval(&mut Sim::new(), codes, &ps, &ks, 900, pl);
                    if q.0 == 900 && q.1 == 0 { pls.push(pl); }
                }
                println!("   900gt VERIFIED PLs: {:?}", pls);
                if let Some(&mn) = pls.first() {
                    save_machine(&format!("{out_dir}/verified_{variant}_PL{mn}_{i}"), &ps, &ks);
                }
            }
        }
    }
}
