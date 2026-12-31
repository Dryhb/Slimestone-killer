mod specs;

use jsim::{Block, Event, Machine, Pos, Sim, EAST, NORTH, SOUTH};
use specs::{Bk, ChainSpec, SPECS};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::Instant;

type AddItem = (i32, i32, i32, Bk); // relative to body anchor (glue normalized to Slime)

#[derive(Clone, Debug)]
struct Rng(u64);
impl Rng {
    #[inline]
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    #[inline]
    fn n(&mut self, m: usize) -> usize {
        (self.next() as usize) % m
    }
}

fn to_jsim(b: Bk) -> Block {
    match b {
        Bk::Slime => Block::Slime,
        Bk::Honey => Block::Honey,
        Bk::Redstone => Block::Redstone,
        Bk::Glass => Block::Glass,
        Bk::Terracotta => Block::Terracotta(NORTH),
        Bk::Piston(sticky, face) => Block::Piston { sticky, face, extended: false },
    }
}

fn flip_bk(b: Bk) -> Bk {
    match b {
        Bk::Slime => Bk::Honey,
        Bk::Honey => Bk::Slime,
        x => x,
    }
}

fn bk_name(b: Bk) -> String {
    match b {
        Bk::Slime => "slime_block".into(),
        Bk::Honey => "honey_block".into(),
        Bk::Redstone => "redstone_block".into(),
        Bk::Glass => "glass".into(),
        Bk::Terracotta => "cyan_glazed_terracotta facing=north".into(),
        Bk::Piston(sticky, face) => {
            let d = ["down", "up", "north", "south", "west", "east"][face as usize];
            format!("piston sticky={} facing={} extended=0", sticky as u8, d)
        }
    }
}

fn bk_short(b: Bk) -> String {
    match b {
        Bk::Slime => "S".into(),
        Bk::Honey => "H".into(),
        Bk::Redstone => "R".into(),
        Bk::Glass => "G".into(),
        Bk::Terracotta => "T".into(),
        Bk::Piston(st, f) => format!("{}{}", if st { "Q" } else { "P" }, f),
    }
}

fn kick_codes() -> [u8; 2] {
    let mut out = [0u8; 2];
    for sticky in [false, true] {
        let mut s = Sim::new();
        let m = Machine {
            blocks: vec![
                ([0, 0, 0], Block::Piston { sticky, face: EAST, extended: false }),
                ([-1, 0, 0], Block::Redstone),
            ],
            ..Machine::default()
        };
        s.start(&m, 12).unwrap();
        s.update([0, 0, 0]).unwrap();
        out[sticky as usize] = s.events()[0].block;
    }
    out
}

/// Build an N-layer chain (reps = N/5) with optional per-layer added blocks and optional per-layer body swaps.
/// Returns (blocks, kicks, layer_of_block, min_y_shift, min_z_shift).
/// Returns None if any added block collides with an existing block or another added block!
fn build_chain(
    spec: &ChainSpec,
    reps: usize,
    adds: &[AddItem],
    swaps: &[(i32, i32, i32, Bk)],
) -> Option<(Vec<(Pos, Block)>, Vec<Pos>, Vec<usize>)> {
    let mut occ: HashMap<Pos, Bk> = HashMap::with_capacity(reps * (60 + 5 * adds.len()));
    let mut layer_of: HashMap<Pos, usize> = HashMap::with_capacity(reps * (60 + 5 * adds.len()));
    let mut kick_set: Vec<Pos> = Vec::with_capacity(reps * spec.kicks.len());

    // Place base tile first
    for rep in 0..reps {
        let dx = 5 * rep as i32;
        let dy = 5 * spec.dy * rep as i32;
        let dz = -9 * rep as i32;
        let odd = rep % 2 == 1;
        for &(x, y, z, bk) in spec.tile {
            let p = [x + dx, y + dy, z + dz];
            let mut b = if odd { flip_bk(bk) } else { bk };
            // apply swaps?
            if !swaps.is_empty() {
                for phase in 0..5 {
                    let (is_slime, ax, ay, az) = spec.anchors5[phase];
                    let sx = ax + dx;
                    let sy = ay + dy;
                    let sz = az + dz;
                    let layer_slime = if odd { !is_slime } else { is_slime };
                    for &(rx, ry, rz, nb) in swaps {
                        if p == [sx + rx, sy + ry, sz + rz] {
                            b = if layer_slime { nb } else { flip_bk(nb) };
                        }
                    }
                }
            }
            if occ.insert(p, b).is_some() {
                return None;
            }
        }
    }

    // Tag base layer indices strictly by matching (x - anchor_x_min) / 5 to avoid edge drift on chain_7/chain_9!
    let base_min_x = spec.anchors5.iter().map(|a| a.1).min().unwrap_or(0);
    for (&p, _) in &occ {
        let est = ((p[0] - base_min_x).max(0) as usize) / 5;
        layer_of.insert(p, est.min(reps - 1));
    }

    // Place added blocks on EVERY layer (all 5 phases * all reps)
    if !adds.is_empty() {
        for rep in 0..reps {
            let dx = 5 * rep as i32;
            let dy = 5 * spec.dy * rep as i32;
            let dz = -9 * rep as i32;
            let odd = rep % 2 == 1;
            for phase in 0..5 {
                let (is_slime, ax, ay, az) = spec.anchors5[phase];
                let layer_slime = if odd { !is_slime } else { is_slime };
                for &(rx, ry, rz, abk) in adds {
                    let p = [ax + dx + rx, ay + dy + ry, az + dz + rz];
                    let b = if layer_slime { abk } else { flip_bk(abk) };
                    if occ.contains_key(&p) {
                        return None;
                    }
                    occ.insert(p, b);
                    layer_of.insert(p, rep);
                }
            }
        }
    }

    // Shift y and z so min is >= 0 (just cleaner for saved files)
    let miny = occ.keys().map(|p| p[1]).min().unwrap_or(0);
    let minz = occ.keys().map(|p| p[2]).min().unwrap_or(0);
    let sy = if miny < 0 { -miny } else { 0 };
    let sz = if minz < 0 { -minz } else { 0 };

    let mut blocks: Vec<(Pos, Block)> = Vec::with_capacity(occ.len());
    let mut blk_rep: Vec<usize> = Vec::with_capacity(occ.len());
    let mut keys: Vec<Pos> = occ.keys().copied().collect();
    keys.sort_unstable();
    for p in keys {
        let bk = occ[&p];
        blocks.push(([p[0], p[1] + sy, p[2] + sz], to_jsim(bk)));
        blk_rep.push(layer_of[&p]);
    }

    let mut kicks_with_rep: Vec<(usize, Pos)> = Vec::with_capacity(reps * spec.kicks.len());
    // By-orbit kicks! (chain_2 uses reverse-rep order!)
    for &(kx, ky, kz) in spec.kicks {
        if spec.name == "chain_2" {
            for rep in (0..reps).rev() {
                kicks_with_rep.push((rep, [
                    kx + 5 * rep as i32,
                    ky + 5 * spec.dy * rep as i32 + sy,
                    kz - 9 * rep as i32 + sz,
                ]));
            }
        } else {
            for rep in 0..reps {
                kicks_with_rep.push((rep, [
                    kx + 5 * rep as i32,
                    ky + 5 * spec.dy * rep as i32 + sy,
                    kz - 9 * rep as i32 + sz,
                ]));
            }
        }
    }
    for (_, p) in kicks_with_rep {
        kick_set.push(p);
    }

    Some((blocks, kick_set, blk_rep))
}

#[derive(Clone, Debug)]
struct RunRes {
    ok: bool,
    max_stroke: usize,
    good_blocks: usize,
    total_int: usize,
    first_bad_t: i32,
}

/// Check that ALL interior blocks in reps `rep_lo..=rep_hi` move EXACTLY 4 times in +Z (south)
/// per 15-gt cycle, with ZERO wrong-way moves, for `until` ticks!
fn run_check(
    sim: &mut Sim,
    codes: [u8; 2],
    blocks: &[(Pos, Block)],
    kicks: &[Pos],
    blk_rep: &[usize],
    rep_lo: usize,
    rep_hi: usize,
    limit: usize,
    until: i32,
    check_end_clean: bool,
) -> RunRes {
    let n = blocks.len();
    let total_int = blk_rep.iter().filter(|&&r| r >= rep_lo && r <= rep_hi).count();
    let mut out = RunRes {
        ok: false,
        max_stroke: 0,
        good_blocks: 0,
        total_int,
        first_bad_t: -1,
    };

    let m = Machine { blocks: blocks.to_vec(), ..Machine::default() };
    if sim.start(&m, limit).is_err() {
        out.first_bad_t = 0;
        return out;
    }
    let mut at: HashMap<Pos, usize> = HashMap::with_capacity(n * 2);
    let mut zpos: Vec<i32> = Vec::with_capacity(n);
    for (i, &(p, _)) in blocks.iter().enumerate() {
        at.insert(p, i);
        zpos.push(p[2]);
    }
    for &kp in kicks {
        let Some(&i) = at.get(&kp) else {
            out.first_bad_t = 0;
            return out;
        };
        if let Block::Piston { sticky, face, .. } = blocks[i].1 {
            if sim.push_event(Event { at: kp, block: codes[sticky as usize], data: [0, face] }).is_err() {
                out.first_bad_t = 0;
                return out;
            }
        } else {
            out.first_bad_t = 0;
            return out;
        }
    }

    let z_start = zpos.clone();
    let mut cyc_mv = vec![0u8; n];
    let mut cyc_z = zpos.clone();
    let mut int_bad = vec![false; n];
    let mut slot_mv = vec![false; n];
    let mut first_cyc_sig: Vec<u8> = vec![0u8; n]; // 5-bit mask of which slots moved in cycle 0

    let n_cycles = until / 15;
    for t in 0..until {
        if sim.tick().is_err() {
            out.first_bad_t = t;
            return out;
        }
        let q = ((t / 3) % 5) as usize;
        let cyc = t / 15;
        let strokes = sim.strokes();
        if t % 3 == 0 {
            slot_mv.fill(false);
        }
        for s in strokes {
            if s.blocks.is_empty() {
                continue;
            }
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let mut moved_ids: Vec<(Pos, usize)> = Vec::with_capacity(s.blocks.len());
            for &p in &s.blocks {
                if let Some(id) = at.remove(&p) {
                    moved_ids.push((jsim::step(p, way), id));
                }
            }
            let sz = moved_ids.len();
            let mut touches_int = false;
            for &(np, id) in &moved_ids {
                at.insert(np, id);
                let r = blk_rep[id];
                let in_int = r >= rep_lo && r <= rep_hi;
                if in_int {
                    touches_int = true;
                }
                if way != SOUTH {
                    if in_int {
                        if out.first_bad_t < 0 { out.first_bad_t = t; }
                        if std::env::var("DBG").is_ok() {
                            eprintln!("BAD_WAY t={t} blk={id} pos={:?} {:?} way={way} sz={sz}", blocks[id].0, blocks[id].1);
                        }
                        return out;
                    }
                    int_bad[id] = true;
                } else {
                    zpos[id] = np[2];
                    if in_int {
                        if t % 3 != 0 || slot_mv[id] {
                            if out.first_bad_t < 0 { out.first_bad_t = t; }
                            return out;
                        }
                        slot_mv[id] = true;
                        cyc_mv[id] += 1;
                    } else {
                        cyc_mv[id] = cyc_mv[id].saturating_add(1);
                    }
                }
            }
            if touches_int && sz > out.max_stroke {
                out.max_stroke = sz;
            }
        }
        // Check end of slot for interior blocks (allow cycle 0 startup transient like chain_9's Q3)
        if t % 3 == 2 {
            if cyc == 1 || (n_cycles < 2 && cyc == 0) {
                for i in 0..n {
                    if blk_rep[i] >= rep_lo && blk_rep[i] <= rep_hi {
                        if slot_mv[i] { first_cyc_sig[i] |= 1 << q; }
                    }
                }
            } else if cyc >= 2 {
                for i in 0..n {
                    if blk_rep[i] >= rep_lo && blk_rep[i] <= rep_hi {
                        let expect = (first_cyc_sig[i] & (1 << q)) != 0;
                        if slot_mv[i] != expect {
                            if out.first_bad_t < 0 { out.first_bad_t = t; }
                            if std::env::var("DBG").is_ok() {
                                eprintln!("SLOT_MISMATCH t={t} q={q} blk={i} pos={:?} {:?} rep={} got={} exp={}", blocks[i].0, blocks[i].1, blk_rep[i], slot_mv[i], expect);
                            }
                            return out;
                        }
                    }
                }
            }
        }
        // Check end of 15-gt cycle for interior blocks!
        if t % 15 == 14 {
            for i in 0..n {
                if blk_rep[i] >= rep_lo && blk_rep[i] <= rep_hi {
                    if cyc >= 1 && (cyc_mv[i] != 4 || zpos[i] - cyc_z[i] != 4) {
                        if out.first_bad_t < 0 { out.first_bad_t = t; }
                        return out;
                    }
                    cyc_mv[i] = 0;
                    cyc_z[i] = zpos[i];
                } else {
                    cyc_mv[i] = 0;
                    cyc_z[i] = zpos[i];
                }
            }
        }
    }

    let mut good = 0usize;
    let target_dz = 4 * n_cycles;
    for i in 0..n {
        if blk_rep[i] >= rep_lo && blk_rep[i] <= rep_hi {
            if !int_bad[i] && zpos[i] - z_start[i] >= target_dz - 1 && zpos[i] - z_start[i] <= target_dz {
                good += 1;
            }
        }
    }
    let _ = check_end_clean;
    out.good_blocks = good;
    out.ok = good == total_int && total_int > 0;
    out
}

/// Fast sweep on 25L (reps=5, check reps 2..=3 for 30 gt).
/// Actually wait: at t=30 (10 slots), front eats 10 layers (reps 0..=1), back eats 3 layers (layers 22..24),
/// so rep 3 (layers 15..19) is ALWAYS 100% untouched for 30 gt! Let's check reps 3..=3 (or 2..=3? rep 2 starts at layer 10, front reaches 10 at t=30!).
/// To be ultra safe, use reps=6 (30 layers), check reps 3..=4 (layers 15..24) for 30 gt -> front eats 0..9, back eats 27..29, 100% safe with 5-layer margin!
/// Wait: for 120 gt (40 slots), front eats 40 layers (reps 0..=7), back eats 10 layers (top 2 reps).
/// So on reps=14 (70 layers), reps 9..=10 (layers 45..54) are 100% untouched with 5-layer margin on BOTH ends!
/// Wait: check if 70 layers (840+ blocks) fits big/jsim safely! We test that in baseline.
fn pl_sweep(
    sim: &mut Sim,
    codes: [u8; 2],
    spec: &ChainSpec,
    adds: &[AddItem],
    swaps: &[(i32, i32, i32, Bk)],
    reps: usize,
    rep_lo: usize,
    rep_hi: usize,
    until: i32,
    pls: &[usize],
) -> Option<(Vec<usize>, usize)> {
    let (blocks, kicks, blk_rep) = build_chain(spec, reps, adds, swaps)?;
    let mut ok_pls = Vec::new();
    let mut max_st = 0usize;
    for &pl in pls {
        let r = run_check(sim, codes, &blocks, &kicks, &blk_rep, rep_lo, rep_hi, pl, until, false);
        if r.ok {
            ok_pls.push(pl);
            max_st = max_st.max(r.max_stroke);
        }
    }
    Some((ok_pls, max_st))
}

/// Format a set of PL integers like `PL15-16`, `PL15#`, `PL14-18.20`
fn fmt_pls(pls: &[usize], probed_max: usize) -> String {
    if pls.is_empty() {
        return "NONE".into();
    }
    if pls.len() == 1 {
        return format!("PL{}#", pls[0]);
    }
    let mut parts = Vec::new();
    let mut i = 0;
    while i < pls.len() {
        let start = pls[i];
        let mut end = start;
        while i + 1 < pls.len() && pls[i + 1] == end + 1 {
            i += 1;
            end = pls[i];
        }
        if start == end {
            parts.push(format!("{}", start));
        } else if end >= probed_max {
            parts.push(format!("{}-{}+", start, end));
        } else {
            parts.push(format!("{}-{}", start, end));
        }
        i += 1;
    }
    format!("PL{}", parts.join("."))
}

/// Compute contiguous range containing target `t` (length, lo, hi)
fn cont_range_around(pls: &[usize], t: usize) -> (usize, usize, usize) {
    if !pls.contains(&t) {
        return (0, 0, 0);
    }
    let set: BTreeSet<usize> = pls.iter().copied().collect();
    let mut lo = t;
    while lo > 0 && set.contains(&(lo - 1)) {
        lo -= 1;
    }
    let mut hi = t;
    while set.contains(&(hi + 1)) {
        hi += 1;
    }
    (hi - lo + 1, lo, hi)
}

/// Compute all candidate 1-hop empty offsets adjacent to glue blocks of `spec.body_rel`
/// that don't collide with the base chain across 5 phases!
fn candidate_sites(spec: &ChainSpec) -> Vec<(i32, i32, i32)> {
    let mut adj_set: BTreeSet<(i32, i32, i32)> = BTreeSet::new();
    let dirs = [
        (1, 0, 0), (-1, 0, 0),
        (0, 1, 0), (0, -1, 0),
        (0, 0, 1), (0, 0, -1),
    ];
    let body_set: HashSet<(i32, i32, i32)> = spec.body_rel.iter().map(|&(x, y, z, _)| (x, y, z)).collect();
    for &(x, y, z, bk) in spec.body_rel {
        if matches!(bk, Bk::Slime | Bk::Honey) {
            for (dx, dy, dz) in dirs {
                let p = (x + dx, y + dy, z + dz);
                if !body_set.contains(&p) {
                    adj_set.insert(p);
                }
            }
        }
    }
    // Filter out any site that collides with base tile blocks in ANY phase across 3 reps
    let mut good = Vec::new();
    for p in adj_set {
        let test = [(p.0, p.1, p.2, Bk::Glass)];
        if build_chain(spec, 4, &test, &[]).is_some() {
            good.push(p);
        }
    }
    good
}

fn save_chain(
    dir: &str,
    fname: &str,
    spec: &ChainSpec,
    adds: &[AddItem],
    swaps: &[(i32, i32, i32, Bk)],
    reps: usize,
) -> usize {
    let (blocks, kicks, _) = build_chain(spec, reps, adds, swaps).expect("build failed on save");
    let mut txt = String::new();
    for (p, b) in &blocks {
        let bstr = match *b {
            Block::Slime => "slime_block".into(),
            Block::Honey => "honey_block".into(),
            Block::Redstone => "redstone_block".into(),
            Block::Glass => "glass".into(),
            Block::Terracotta(_) => "cyan_glazed_terracotta facing=north".into(),
            Block::Piston { sticky, face, .. } => {
                let d = ["down", "up", "north", "south", "west", "east"][face as usize];
                format!("piston sticky={} facing={} extended=0", sticky as u8, d)
            }
            _ => "glass".into(),
        };
        txt.push_str(&format!("{} {} {} {}\n", p[0], p[1], p[2], bstr));
    }
    let mut kt = String::new();
    for p in &kicks {
        kt.push_str(&format!("{},{},{}\n", p[0], p[1], p[2]));
    }
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(format!("{dir}/{fname}.txt"), txt).unwrap();
    std::fs::write(format!("{dir}/{fname}.kicks"), kt).unwrap();
    blocks.len()
}

fn adds_desc(adds: &[AddItem]) -> String {
    let mut v: Vec<String> = adds.iter().map(|&(x, y, z, b)| format!("({x},{y},{z}):{}", bk_short(b))).collect();
    v.sort();
    v.join(" ")
}

#[derive(Clone, Debug)]
struct Hit {
    spec_idx: usize,
    adds: Vec<AddItem>,
    swaps: Vec<(i32, i32, i32, Bk)>,
    ok_fast: Vec<usize>,
    ok_strict: Vec<usize>,
    max_stroke: usize,
    blocks_per_layer: usize,
    tag: String,
}

fn run_check_dbg(sim: &mut Sim, codes: [u8; 2], sp: &ChainSpec, reps: usize, lo: usize, hi: usize, pl: usize, until: i32) -> Option<()> {
    let (blocks, kicks, blk_rep) = build_chain(sp, reps, &[], &[])?;
    let r = run_check(sim, codes, &blocks, &kicks, &blk_rep, lo, hi, pl, until, false);
    if !r.ok {
        println!("    DBG {} pl={} reps={} first_bad_t={} good={}/{} max_st={}", sp.name, pl, reps, r.first_bad_t, r.good_blocks, r.total_int, r.max_stroke);
    }
    Some(())
}

fn cmd_baseline() {
    let codes = kick_codes();
    let mut sim = Sim::new();
    let pls_all: Vec<usize> = (11..=30).collect();
    println!("=== BASELINE VERIFICATION ===");
    // Test reps=18 (90 layers) for 120 gt, checking reps 9..=10 (layers 45..54) — huge margin from BOTH ends!
    for (idx, sp) in SPECS.iter().enumerate() {
        let Some((ok90, ms90)) = pl_sweep(&mut sim, codes, sp, &[], &[], 18, 9, 10, 120, &pls_all) else {
            println!("[{idx}] {} BUILD FAILED at 90L", sp.name);
            continue;
        };
        if let Some(r) = run_check_dbg(&mut sim, codes, sp, 18, 9, 10, 12, 120) {
            let _ = r;
        }
        // Also test 25L (reps=5, check rep 3 at 30 gt)
        let (ok25, _) = pl_sweep(&mut sim, codes, sp, &[], &[], 5, 3, 3, 30, &pls_all).unwrap();
        let cands = candidate_sites(sp);
        println!(
            "[{idx}] {:22} ({:9} {}) 90L/120gt: {:10} (max_st={:2}) | 25L/30gt: {:10} | 1-hop sites={}",
            sp.name,
            sp.geom,
            sp.kind,
            fmt_pls(&ok90, 30),
            ms90,
            fmt_pls(&ok25, 30),
            cands.len()
        );
    }
}

fn cmd_search(secs_per_chain: f64, out_dir: &str) {
    let codes = kick_codes();
    let pls_fast: Vec<usize> = (11..=30).collect();
    let pls_strict: Vec<usize> = (11..=60).chain([75, 100, 150, 200, 500]).collect();
    let n_threads = 6usize;

    let mut summary_lines = Vec::new();
    let mut saved_entries = Vec::new();

    // Target subset: all 10 chains!
    let targets: Vec<usize> = match std::env::var("CHAINS") {
        Ok(s) => s.split(',').map(|x| x.trim().parse().unwrap()).collect(),
        Err(_) => (0..SPECS.len()).collect(),
    };

    for &spec_idx in &targets {
        let sp = &SPECS[spec_idx];
        let t0 = Instant::now();
        let sites = candidate_sites(sp);
        println!("\n================================================================");
        println!("SEARCH [{spec_idx}] {} ({}, {}), {} 1-hop sites, {:.0}s on {} threads", sp.name, sp.geom, sp.kind, sites.len(), secs_per_chain, n_threads);

        // Stage 1: Evaluate all 1-block additions (SameGlue, Glass, Redstone) on 40L/30gt (reps=8, check 4..=4)!
        let mut sim0 = Sim::new();
        let mut safe1: Vec<(AddItem, Vec<usize>, usize)> = Vec::new(); // (item, ok_pls, max_stroke)
        let mut widening1: Vec<(AddItem, Vec<usize>, usize)> = Vec::new();
        for &p in &sites {
            for bk in [Bk::Slime, Bk::Glass, Bk::Redstone] {
                let item = (p.0, p.1, p.2, bk);
                let Some((ok, ms)) = pl_sweep(&mut sim0, codes, sp, &[item], &[], 8, 4, 4, 30, &(12..=22).collect::<Vec<_>>()) else {
                    continue;
                };
                if !ok.is_empty() {
                    if ok.iter().any(|&x| x >= 14) {
                        widening1.push((item, ok.clone(), ms));
                    }
                    safe1.push((item, ok, ms));
                }
            }
        }
        println!("  Stage 1 (1-block safe): {} items ({} widen upper PL >= 14!)", safe1.len(), widening1.len());
        for (it, ok, ms) in widening1.iter().take(12) {
            println!("    WIDEN1 ({},{},{}) {}: {} (max_st={})", it.0, it.1, it.2, bk_short(it.3), fmt_pls(ok, 20), ms);
        }

        // Pool of preferred 1-hop items (prioritize widening items first, then Slime, then Glass)
        let mut pool: Vec<AddItem> = safe1.iter().map(|x| x.0).collect();
        // If pool is small, add remaining non-colliding sites with Slime/Glass
        if pool.len() < 12 {
            for &p in &sites {
                for bk in [Bk::Slime, Bk::Glass] {
                    let it = (p.0, p.1, p.2, bk);
                    if !pool.contains(&it) {
                        pool.push(it);
                    }
                }
            }
        }
        let widen_only: Vec<AddItem> = widening1.iter().map(|x| x.0).collect();

        // Keep top hits across categories (protected by Mutex)
        let best_map: Mutex<BTreeMap<String, Hit>> = Mutex::new(BTreeMap::new());
        let seen_sets: Mutex<HashSet<Vec<AddItem>>> = Mutex::new(HashSet::new());
        let evals = AtomicUsize::new(0);

        let record = |adds: &[AddItem], ok: &[usize], ms: usize| {
            let mut key = adds.to_vec();
            key.sort();
            let bpl = 12 + adds.len();
            let r15 = cont_range_around(ok, 15);
            let r16 = cont_range_around(ok, 16);
            let has15 = r15.0 > 0;
            let has16 = r16.0 > 0;
            let both = has15 && has16 && r15.1 == r16.1 && r15.2 == r16.2; // same contiguous range!
            let both_any = has15 && has16;
            if !has15 && !has16 {
                return;
            }

            let mut bm = best_map.lock().unwrap();
            let mut update = |slot: &str, new_score: (usize, usize, isize, isize), better_fn: fn((usize, usize, isize, isize), (usize, usize, isize, isize)) -> bool| {
                let prev = bm.get(slot).map(|h| {
                    let pr = if slot.contains("16") && !slot.contains("15") {
                        cont_range_around(&h.ok_fast, 16)
                    } else {
                        cont_range_around(&h.ok_fast, 15)
                    };
                    (pr.0, h.ok_fast.len(), -(h.blocks_per_layer as isize), -(pr.1 as isize))
                });
                if prev.map_or(true, |ps| better_fn(new_score, ps)) {
                    bm.insert(
                        slot.into(),
                        Hit {
                            spec_idx,
                            adds: key.clone(),
                            swaps: vec![],
                            ok_fast: ok.to_vec(),
                            ok_strict: vec![],
                            max_stroke: ms,
                            blocks_per_layer: bpl,
                            tag: slot.into(),
                        },
                    );
                }
            };
            fn higher_first(a: (usize, usize, isize, isize), b: (usize, usize, isize, isize)) -> bool { a > b }
            fn lighter_first(a: (usize, usize, isize, isize), b: (usize, usize, isize, isize)) -> bool {
                (a.2, a.0, a.1, a.3) > (b.2, b.0, b.1, b.3)
            }
            if both {
                let sc = (r15.0, ok.len(), -(bpl as isize), -(r15.1 as isize));
                update("wide_15_16", sc, higher_first);
                update("min_15_16", sc, lighter_first);
            }
            if both_any && !both {
                let sc = (r15.0 + r16.0, ok.len(), -(bpl as isize), -(r15.1 as isize));
                update("dual_15_16", sc, higher_first);
            }
            if has15 {
                let sc = (r15.0, ok.len(), -(bpl as isize), -(r15.1 as isize));
                update("wide_15", sc, higher_first);
                update("min_15", sc, lighter_first);
                if ok.len() == 1 && ok[0] == 15 {
                    update("exact_15", sc, lighter_first);
                }
            }
            if has16 {
                let sc = (r16.0, ok.len(), -(bpl as isize), -(r16.1 as isize));
                update("wide_16", sc, higher_first);
                update("min_16", sc, lighter_first);
                if ok.len() == 1 && ok[0] == 16 {
                    update("exact_16", sc, lighter_first);
                }
            }
        };

        // Also record any 1-block hits immediately!
        for (it, ok, ms) in &safe1 {
            record(&[*it], ok, *ms);
        }

        // Helper: expand 2-hop candidate sites adjacent to a set of Slime blocks in `adds`
        let expand_2hop = |cur: &[AddItem], rng: &mut Rng, base_sites: &[(i32, i32, i32)]| -> Option<AddItem> {
            let dirs = [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)];
            let mut cands: Vec<(i32, i32, i32)> = Vec::new();
            for &(x, y, z, bk) in cur {
                if bk == Bk::Slime {
                    for (dx, dy, dz) in dirs {
                        let np = (x + dx, y + dy, z + dz);
                        if !cur.iter().any(|&(ax, ay, az, _)| (ax, ay, az) == np)
                            && !sp.body_rel.iter().any(|&(bx, by, bz, _)| (bx, by, bz) == np)
                        {
                            cands.push(np);
                        }
                    }
                }
            }
            if cands.is_empty() {
                let p = base_sites[rng.n(base_sites.len())];
                cands.push(p);
            }
            let p = cands[rng.n(cands.len())];
            let bk = match rng.n(10) {
                0..=5 => Bk::Slime,
                6..=8 => Bk::Glass,
                _ => Bk::Redstone,
            };
            Some((p.0, p.1, p.2, bk))
        };

        // Stage 2: 6-threaded search mixing:
        // - systematic k=2,3,4 combos from safe1/widening1
        // - 2-hop slime/glass/redstone growth from best hits (discovers huge gate-widening!)
        // - hill-climbing / mutation on best wide hits
        let sites_ref = &sites;
        let pool_ref = &pool;
        let widen_ref = &widen_only;
        let best_ref = &best_map;
        let seen_ref = &seen_sets;
        let evals_ref = &evals;
        let pls_fast_ref = &pls_fast;

        std::thread::scope(|scope| {
            for th in 0..n_threads {
                scope.spawn(move || {
                    let mut rng = Rng(0x9E3779B97F4A7C15u64 ^ ((th as u64 + 1) * 0xBF58476D1CE4E5B9u64) ^ ((spec_idx as u64 + 7) * 1337));
                    let mut sim = Sim::new();
                    let mut local_k: Vec<AddItem> = Vec::with_capacity(8);

                    while t0.elapsed().as_secs_f64() < secs_per_chain {
                        local_k.clear();
                        let mode = rng.n(100);
                        if mode < 25 && !pool_ref.is_empty() {
                            // Pure sample of k=1..4 from safe1 pool (preferring distinct positions)
                            let k = match rng.n(10) {
                                0 => 1,
                                1..=2 => 2,
                                3..=6 => 3,
                                _ => 4,
                            };
                            for _ in 0..k * 3 {
                                if local_k.len() >= k { break; }
                                let it = if !widen_ref.is_empty() && rng.n(2) == 0 {
                                    widen_ref[rng.n(widen_ref.len())]
                                } else {
                                    pool_ref[rng.n(pool_ref.len())]
                                };
                                if !local_k.iter().any(|&(x, y, z, _)| (x, y, z) == (it.0, it.1, it.2)) {
                                    local_k.push(it);
                                }
                            }
                        } else if mode < 65 {
                            // Mutate / grow one of the current best hits (great for widening PL range!)
                            let seed_opt = {
                                let bm = best_ref.lock().unwrap();
                                if bm.is_empty() {
                                    None
                                } else {
                                    let keys: Vec<&String> = bm.keys().collect();
                                    let k = keys[rng.n(keys.len())];
                                    Some(bm[k].adds.clone())
                                }
                            };
                            if let Some(mut s) = seed_opt {
                                let nmut = 1 + rng.n(2);
                                for _ in 0..nmut {
                                    match rng.n(6) {
                                        0..=1 if s.len() < 7 => {
                                            if rng.n(2) == 0 && !pool_ref.is_empty() {
                                                let it = pool_ref[rng.n(pool_ref.len())];
                                                if !s.iter().any(|&(x, y, z, _)| (x, y, z) == (it.0, it.1, it.2)) {
                                                    s.push(it);
                                                }
                                            } else if let Some(it) = expand_2hop(&s, &mut rng, sites_ref) {
                                                if !s.iter().any(|&(x, y, z, _)| (x, y, z) == (it.0, it.1, it.2)) {
                                                    s.push(it);
                                                }
                                            }
                                        }
                                        2 if s.len() > 1 => {
                                            let i = rng.n(s.len());
                                            s.swap_remove(i);
                                        }
                                        3..=4 if !s.is_empty() => {
                                            // Change block type (Slime <-> Glass <-> Redstone)
                                            let i = rng.n(s.len());
                                            s[i].3 = [Bk::Slime, Bk::Glass, Bk::Redstone][rng.n(3)];
                                        }
                                        _ => {
                                            if !s.is_empty() {
                                                // Move one block to a new 1-hop or 2-hop site
                                                let i = rng.n(s.len());
                                                let bk = s[i].3;
                                                let old = s.swap_remove(i);
                                                let cand = if rng.n(2) == 0 && !sites_ref.is_empty() {
                                                    let p = sites_ref[rng.n(sites_ref.len())];
                                                    (p.0, p.1, p.2, bk)
                                                } else {
                                                    expand_2hop(&s, &mut rng, sites_ref).unwrap_or(old)
                                                };
                                                if !s.iter().any(|&(x, y, z, _)| (x, y, z) == (cand.0, cand.1, cand.2)) {
                                                    s.push(cand);
                                                } else {
                                                    s.push(old);
                                                }
                                            }
                                        }
                                    }
                                }
                                local_k = s;
                            } else {
                                // fallback random k=3
                                let k = 3;
                                for _ in 0..8 {
                                    if local_k.len() >= k { break; }
                                    let p = sites_ref[rng.n(sites_ref.len())];
                                    let bk = if rng.n(3) < 2 { Bk::Slime } else { Bk::Glass };
                                    if !local_k.iter().any(|&(x, y, z, _)| (x, y, z) == p) {
                                        local_k.push((p.0, p.1, p.2, bk));
                                    }
                                }
                            }
                        } else {
                            // Fresh random 1-hop + 2-hop chain of k=1..5 blocks (discovers brand-new gate mechanisms!)
                            let k = 1 + rng.n(5);
                            for step in 0..k * 2 {
                                if local_k.len() >= k { break; }
                                let it = if step == 0 || rng.n(2) == 0 {
                                    let p = sites_ref[rng.n(sites_ref.len())];
                                    let bk = match rng.n(10) {
                                        0..=5 => Bk::Slime,
                                        6..=8 => Bk::Glass,
                                        _ => Bk::Redstone,
                                    };
                                    (p.0, p.1, p.2, bk)
                                } else {
                                    expand_2hop(&local_k, &mut rng, sites_ref).unwrap()
                                };
                                if !local_k.iter().any(|&(x, y, z, _)| (x, y, z) == (it.0, it.1, it.2)) {
                                    local_k.push(it);
                                }
                            }
                        }

                        if local_k.is_empty() || local_k.len() > 7 {
                            continue;
                        }
                        let mut key = local_k.clone();
                        key.sort();
                        {
                            let mut seen = seen_ref.lock().unwrap();
                            if !seen.insert(key.clone()) {
                                continue;
                            }
                        }

                        // Fast pre-screen: build 40L (reps=8, check 4..=4, 30 gt), test PL15 AND PL16 first!
                        let Some((blocks, kicks, blk_rep)) = build_chain(sp, 8, &key, &[]) else {
                            continue;
                        };
                        evals_ref.fetch_add(1, Relaxed);
                        let r15 = run_check(&mut sim, codes, &blocks, &kicks, &blk_rep, 4, 4, 15, 30, false);
                        let r16 = if !r15.ok || rng.n(1) == 0 {
                            run_check(&mut sim, codes, &blocks, &kicks, &blk_rep, 4, 4, 16, 30, false)
                        } else {
                            r15.clone()
                        };
                        if !r15.ok && !r16.ok {
                            continue;
                        }
                        // Full fast sweep 11..=30!
                        let mut ok = Vec::new();
                        let mut ms = 0usize;
                        for &pl in pls_fast_ref {
                            let r = if pl == 15 {
                                r15.clone()
                            } else if pl == 16 {
                                r16.clone()
                            } else {
                                run_check(&mut sim, codes, &blocks, &kicks, &blk_rep, 4, 4, pl, 30, false)
                            };
                            if r.ok {
                                ok.push(pl);
                                ms = ms.max(r.max_stroke);
                            }
                        }
                        if !ok.is_empty() {
                            record(&key, &ok, ms);
                        }
                    }
                });
            }
        });

        let total_evals = evals.load(Relaxed);
        println!("  Evaluated {total_evals} candidates in {:.1}s", t0.elapsed().as_secs_f64());

        // Deduplicate & STRICTLY VERIFY every winning hit on 70L / 120 gt across PL11..=30,35,40,50,100!
        let mut unique_hits: Vec<Hit> = Vec::new();
        let mut seen_h: HashSet<Vec<AddItem>> = HashSet::new();
        for (_slot, h) in best_map.into_inner().unwrap() {
            if seen_h.insert(h.adds.clone()) {
                unique_hits.push(h);
            }
        }
        let mut sim_v = Sim::new();
        let mut verified: Vec<Hit> = Vec::new();
        for mut h in unique_hits {
            if let Some((ok_st, ms_st)) = pl_sweep(&mut sim_v, codes, sp, &h.adds, &h.swaps, 18, 9, 10, 120, &pls_strict) {
                if ok_st.contains(&15) || ok_st.contains(&16) {
                    h.ok_strict = ok_st;
                    h.max_stroke = ms_st;
                    // Also double-check 25L (reps=5, check 3..=3 for 30gt)
                    let ok25 = pl_sweep(&mut sim_v, codes, sp, &h.adds, &h.swaps, 5, 3, 3, 30, &pls_strict).map(|x| x.0).unwrap_or_default();
                    println!(
                        "  VERIFIED {:12} | bpl={:2} | 90L/120gt: {:22} (max_st={:2}) | 25L/30gt: {:18} | adds: {}",
                        h.tag, h.blocks_per_layer, fmt_pls(&h.ok_strict, 100), h.max_stroke, fmt_pls(&ok25, 100), adds_desc(&h.adds)
                    );
                    verified.push(h);
                } else {
                    println!(
                        "  REJECTED at 90L/120gt ({:12}): fast={} strict={}",
                        h.tag, fmt_pls(&h.ok_fast, 26), fmt_pls(&ok_st, 100)
                    );
                }
            }
        }

        // Save best verified hits for this chain (up to 4 distinct champions: wide_15_16, min_15, min_16, wide_15/wide_16)
        verified.sort_by_key(|h| {
            let r15 = cont_range_around(&h.ok_strict, 15);
            let r16 = cont_range_around(&h.ok_strict, 16);
            let both = r15.0 > 0 && r16.0 > 0 && r15.1 == r16.1;
            (if both { 0 } else { 1 }, -(r15.0.max(r16.0) as isize), h.blocks_per_layer)
        });
        let mut saved_for_chain = 0;
        for h in &verified {
            if saved_for_chain >= 4 && !h.tag.contains("15_16") && !h.tag.contains("exact") {
                continue;
            }
            let pl_tag = fmt_pls(&h.ok_strict, 100).replace('+', "p").replace('.', "_");
            let fname = format!("{}_{}_{}_b{}", sp.name, h.tag, pl_tag, h.blocks_per_layer);
            let nblocks = save_chain(out_dir, &fname, sp, &h.adds, &h.swaps, 5); // 25 layers (5 reps)
            saved_entries.push(format!(
                "{}|{}|{}|{}|{}|{}|{}|{}|{}",
                fname, sp.name, sp.geom, sp.kind, h.blocks_per_layer, nblocks, fmt_pls(&h.ok_strict, 100), h.max_stroke, adds_desc(&h.adds)
            ));
            saved_for_chain += 1;
        }
        if let Some(best) = verified.first() {
            summary_lines.push(format!(
                "{:22} ({:9} {}): BEST={} bpl={} adds=[{}]",
                sp.name, sp.geom, sp.kind, fmt_pls(&best.ok_strict, 100), best.blocks_per_layer, adds_desc(&best.adds)
            ));
        } else {
            summary_lines.push(format!("{:22} ({:9} {}): NONE FOUND", sp.name, sp.geom, sp.kind));
        }
    }

    println!("\n=== SUMMARY ===");
    for l in &summary_lines {
        println!("  {l}");
    }
    let meta_path = format!("{out_dir}/manifest.txt");
    let mut prev = String::new(); // overwrite manifest cleanly per search run if CLEAN_MANIFEST set
    if std::env::var("CLEAN_MANIFEST").is_err() {
        prev = std::fs::read_to_string(&meta_path).unwrap_or_default();
    }
    for e in saved_entries {
        prev.push_str(&e);
        prev.push('\n');
    }
    std::fs::create_dir_all(out_dir).unwrap();
    std::fs::write(&meta_path, prev).unwrap();
}

fn cmd_verify_file(txt: &str, kicks: &str) {
    let codes = kick_codes();
    let m = Machine::load(txt).unwrap();
    let ks: Vec<Pos> = std::fs::read_to_string(kicks)
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let v: Vec<i32> = l.split(',').map(|x| x.trim().parse().unwrap()).collect();
            [v[0], v[1], v[2]]
        })
        .collect();
    let blk_rep: Vec<usize> = m.blocks.iter().map(|&(p, _)| (p[0].max(0) as usize) / 5).collect();
    let max_rep = *blk_rep.iter().max().unwrap_or(&0);
    let mut sim = Sim::new();
    let pls: Vec<usize> = (11..=30).chain([35, 40, 50, 100]).collect();
    let mut ok = Vec::new();
    for &pl in &pls {
        let r = run_check(&mut sim, codes, &m.blocks, &ks, &blk_rep, 2, max_rep.saturating_sub(1), pl, 30, false);
        if r.ok {
            ok.push(pl);
        }
    }
    println!("{txt}: {} blocks, reps=0..={}, 30gt ok={}", m.blocks.len(), max_rep, fmt_pls(&ok, 100));
}

fn cmd_widen_all(out_dir: &str) {
    let codes = kick_codes();
    let pls_fast: Vec<usize> = (11..=35).chain([40, 50, 60, 100]).collect();
    let pls_strict: Vec<usize> = (11..=60).chain([65, 70, 75, 80, 90, 100, 150, 200, 500]).collect();
    let dirs = [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)];

    // For EVERY chain, try ALL empty cells adjacent to ANY block in the canonical layer's glue OR within [-1..2, -1..5, -2..2]
    // AND ALSO try 2-hop extensions off any widening 1-block hit (specifically testing k=1,2,3!).
    for (idx, sp) in SPECS.iter().enumerate() {
        let mut sim = Sim::new();
        let mut cand_pos: BTreeSet<(i32, i32, i32)> = BTreeSet::new();
        for &(x, y, z, _) in sp.body_rel {
            for (dx, dy, dz) in dirs {
                cand_pos.insert((x + dx, y + dy, z + dz));
            }
        }
        // Also add all cells around the anchor within small box (catches adjacent piston-side cells!)
        let (is_s, ax, ay, az) = sp.anchors5[0];
        let _ = is_s;
        for &(tx, ty, tz, bk) in sp.tile {
            if matches!(bk, Bk::Piston(_, _)) {
                let rx = tx - ax;
                let ry = ty - ay;
                let rz = tz - az;
                if rx.abs() <= 2 && ry >= -2 && ry <= 6 && rz.abs() <= 3 {
                    for (dx, dy, dz) in dirs {
                        cand_pos.insert((rx + dx, ry + dy, rz + dz));
                    }
                }
            }
        }
        let valid_pos: Vec<(i32, i32, i32)> = cand_pos
            .into_iter()
            .filter(|&p| build_chain(sp, 4, &[(p.0, p.1, p.2, Bk::Glass)], &[]).is_some())
            .collect();

        let mut wide1: Vec<(AddItem, Vec<usize>, usize)> = Vec::new();
        for &p in &valid_pos {
            for bk in [Bk::Slime, Bk::Glass, Bk::Redstone] {
                let it = (p.0, p.1, p.2, bk);
                let Some((ok, ms)) = pl_sweep(&mut sim, codes, sp, &[it], &[], 8, 4, 4, 30, &pls_fast) else {
                    continue;
                };
                if !ok.is_empty() && ok.iter().any(|&v| v >= 15) {
                    wide1.push((it, ok, ms));
                }
            }
        }
        println!("\n[WIDEN {idx}] {:22} ({:9} {}) valid_pos={} -> {} 1-block hits covering PL15+!", sp.name, sp.geom, sp.kind, valid_pos.len(), wide1.len());
        wide1.sort_by_key(|(_, ok, _)| (if ok.contains(&15) && ok.contains(&16) { 0 } else { 1 }, -(ok.len() as isize)));
        // Strictly verify top 5 on 90L/120gt across pls_strict!
        let mut verified = 0;
        for (it, _okf, _msf) in wide1.iter().take(6) {
            if let Some((ok_st, ms_st)) = pl_sweep(&mut sim, codes, sp, &[*it], &[], 18, 9, 10, 120, &pls_strict) {
                if ok_st.contains(&15) || ok_st.contains(&16) {
                    println!("  1-BLK VERIFIED ({},{},{}) {}: {} (bpl=13, max_st={})", it.0, it.1, it.2, bk_short(it.3), fmt_pls(&ok_st, 500), ms_st);
                    if verified < 2 {
                        let pl_tag = fmt_pls(&ok_st, 500).replace('+', "p").replace('.', "_");
                        let fname = format!("{}_w1_{}_b13", sp.name, pl_tag);
                        save_chain(out_dir, &fname, sp, &[*it], &[], 5);
                    }
                    verified += 1;
                }
            }
        }
        // Also try adding 1 extra block (S/G/R) to the top 1-block hit to see if we get an even wider PL15-50+ or PL16-50+!
        if let Some((top1, _, _)) = wide1.first() {
            let mut best2: Option<(Vec<AddItem>, Vec<usize>, usize)> = None;
            for &p in &valid_pos {
                if p == (top1.0, top1.1, top1.2) { continue; }
                for bk in [Bk::Slime, Bk::Glass, Bk::Redstone] {
                    let pair = [*top1, (p.0, p.1, p.2, bk)];
                    let Some((ok, ms)) = pl_sweep(&mut sim, codes, sp, &pair, &[], 8, 4, 4, 30, &pls_fast) else { continue };
                    let r15 = cont_range_around(&ok, 15);
                    let r16 = cont_range_around(&ok, 16);
                    let both = r15.0 > 0 && r16.0 > 0 && r15.1 == r16.1;
                    let span = if both { r15.0 } else { 0 };
                    if span > 0 && best2.as_ref().map_or(true, |b| {
                        let br = cont_range_around(&b.1, 15);
                        (span, ok.len(), -(r15.1 as isize)) > (br.0, b.1.len(), -(br.1 as isize))
                    }) {
                        best2 = Some((pair.to_vec(), ok, ms));
                    }
                }
            }
            if let Some((pair, _okf, _)) = best2 {
                if let Some((ok_st, ms_st)) = pl_sweep(&mut sim, codes, sp, &pair, &[], 18, 9, 10, 120, &pls_strict) {
                    if ok_st.contains(&15) || ok_st.contains(&16) {
                        println!("  2-BLK VERIFIED {}: {} (bpl=14, max_st={})", adds_desc(&pair), fmt_pls(&ok_st, 500), ms_st);
                        let pl_tag = fmt_pls(&ok_st, 500).replace('+', "p").replace('.', "_");
                        let fname = format!("{}_w2_{}_b14", sp.name, pl_tag);
                        save_chain(out_dir, &fname, sp, &pair, &[], 5);
                    }
                }
            }
        }
    }
}

fn cmd_sweep_all(out_dir: &str) {
    let codes = kick_codes();
    let pls_strict: Vec<usize> = (11..=60).chain([65, 70, 75, 80, 90, 100, 150, 200, 500]).collect();
    let mut sim = Sim::new();
    let manifest = std::fs::read_to_string(format!("{out_dir}/manifest.txt")).unwrap_or_default();
    println!("=== EXACT 90L/120gt PL SWEEP (11..60,65,70,75,80,90,100,150,200,500) ===");
    for line in manifest.lines() {
        let line = line.trim();
        if line.is_empty() { continue; }
        let parts: Vec<&str> = line.split('|').collect();
        let fname = parts[0];
        let sp_name = parts[1];
        let adds_s = parts[8];
        let sp = SPECS.iter().find(|s| s.name == sp_name).unwrap();
        let adds: Vec<AddItem> = adds_s.split_whitespace().map(|tok| {
            let (coords, bks) = tok.split_once(':').unwrap();
            let coords = coords.trim_matches(|c| c == '(' || c == ')');
            let v: Vec<i32> = coords.split(',').map(|x| x.parse().unwrap()).collect();
            let bk = match bks { "S" => Bk::Slime, "H" => Bk::Honey, "G" => Bk::Glass, "R" => Bk::Redstone, _ => Bk::Glass };
            (v[0], v[1], v[2], bk)
        }).collect();
        if let Some((ok, ms)) = pl_sweep(&mut sim, codes, sp, &adds, &[], 18, 9, 10, 120, &pls_strict) {
            println!("  {:52} | bpl={:2} | {} (max_st={})", fname, 12 + adds.len(), fmt_pls(&ok, 500), ms);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("baseline");
    if matches!(cmd, "sweep_all") {
        cmd_sweep_all(&args[1]);
        return;
    }
    if matches!(cmd, "widen_all") {
        cmd_widen_all(&args[1]);
        return;
    }
    match cmd {
        "baseline" => cmd_baseline(),
        "search" => {
            let secs: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(20.0);
            let out = args.get(2).map(|s| s.as_str()).unwrap_or("/home/dryhb/Documents/MC/AI/Slimestone-killer/From_Pingu/chain_starting_engines/adapted_chains");
            cmd_search(secs, out);
        }
        "verify" => {
            cmd_verify_file(&args[1], &args[2]);
        }
        _ => panic!("unknown cmd {cmd}"),
    }
}
