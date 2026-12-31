//! Fast 6-threaded Rust search: moving chain starts a stationary 4-in-15 engine (0 kicks)
//! with strict mutual viability verification.
use jsim::*;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::thread;

fn piston_event_code(sticky: bool) -> u8 {
    let mut s = Sim::new();
    s.start(
        &Machine {
            blocks: vec![
                ([0, 0, 0], Block::Piston { sticky, face: EAST, extended: false }),
                ([-1, 0, 0], Block::Redstone),
            ],
            ..Machine::default()
        },
        12,
    )
    .unwrap();
    s.update([0, 0, 0]).unwrap();
    s.events()[0].block
}

fn load_kicks(path: &str) -> Vec<Pos> {
    let Ok(text) = std::fs::read_to_string(path) else { return vec![] };
    text.split_whitespace()
        .map(|l| {
            let v: Vec<i32> = l.split(',').map(|x| x.parse().unwrap()).collect();
            [v[0], v[1], v[2]]
        })
        .collect()
}

fn mirror_x_machine(m: &Machine) -> Machine {
    let cur = m.mapped(
        |p| [-p[0], p[1], p[2]],
        |d| match d {
            WEST => EAST,
            EAST => WEST,
            d => d,
        },
    );
    let mx = cur.blocks.iter().map(|b| b.0[0]).min().unwrap_or(0);
    let my = cur.blocks.iter().map(|b| b.0[1]).min().unwrap_or(0);
    let mz = cur.blocks.iter().map(|b| b.0[2]).min().unwrap_or(0);
    cur.moved([-mx, -my, -mz])
}

/// Trace a machine with block identity across ticks 0..=ticks.
/// Returns (ok_to_end, positions_at_tick[t][i] for resting blocks — or tracked via strokes).
fn run_reference(
    host: &Machine,
    kicks: &[Pos],
    lim: usize,
    ticks: i32,
    ev_s: u8,
    ev_n: u8,
) -> (i32, Vec<Vec<Pos>>) {
    let _n = host.blocks.len();
    let mut sim = Sim::new();
    sim.start(host, lim).unwrap();
    let map: HashMap<Pos, Block> = host.blocks.iter().copied().collect();
    for &p in kicks {
        if let Some(Block::Piston { sticky, face, .. }) = map.get(&p) {
            let code = if *sticky { ev_s } else { ev_n };
            sim.push_event(Event { at: p, block: code, data: [0, *face] }).unwrap();
        } else {
            panic!("kick not on piston: {p:?}");
        }
    }
    let mut at: HashMap<Pos, usize> = host.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    let mut cur_pos: Vec<Pos> = host.blocks.iter().map(|b| b.0).collect();
    let mut hist: Vec<Vec<Pos>> = Vec::with_capacity((ticks + 1) as usize);
    hist.push(cur_pos.clone());
    let mut end_t = ticks;
    for t in 1..=ticks {
        if sim.tick().is_err() {
            end_t = t - 1;
            break;
        }
        for s in sim.strokes() {
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let moved: Vec<(Pos, usize)> = s
                .blocks
                .iter()
                .filter_map(|p| at.remove(p).map(|i| (step(*p, way), i)))
                .collect();
            for &(p, i) in &moved {
                at.insert(p, i);
                cur_pos[i] = p;
            }
        }
        hist.push(cur_pos.clone());
    }
    (end_t, hist)
}

/// Fast control check: engine alone with 0 kicks makes 0 strokes in 60 gt.
fn engine_quiet_control(eng: &Machine, lim: usize) -> bool {
    let mut sim = Sim::new();
    if sim.start(eng, lim).is_err() {
        return false;
    }
    for _ in 0..60 {
        if sim.tick().is_err() {
            return false;
        }
        if !sim.strokes().is_empty() {
            return false;
        }
    }
    true
}

#[derive(Clone, Debug)]
struct Hit {
    eng_name: String,
    mirror_x: bool,
    offset: Pos,
    first_eng_move: i32,
    eng_disp_last30: [i32; 3],
    eng_bad_blocks: usize,
    host_bad_blocks: usize,
    host_window_bad: usize,
    total_blocks: usize,
    ticks_run: i32,
    pl: usize,
}

/// Simulate host + stationary engine (0 kicks on engine).
/// Tracks exact identity of every block via stroke updates.
/// For `host_closed == true`, requires ALL host blocks to match ref at end.
/// For open chains, checks host blocks within `clean_y_range`.
fn eval_candidate(
    host: &Machine,
    host_kicks: &[Pos],
    ref_hist: &[Vec<Pos>],
    eng: &Machine,
    offset: Pos,
    lim: usize,
    ticks: i32,
    ev_s: u8,
    ev_n: u8,
    clean_y_range: Option<(i32, i32)>,
    host_is_closed: bool,
) -> Option<(i32, [i32; 3], usize, usize, usize, i32)> {
    let nh = host.blocks.len();
    let ne = eng.blocks.len();
    let nt = nh + ne;

    // Combine blocks
    let mut blocks: Vec<(Pos, Block)> = Vec::with_capacity(nt);
    blocks.extend_from_slice(&host.blocks);
    for &(p, b) in &eng.blocks {
        blocks.push(([p[0] + offset[0], p[1] + offset[1], p[2] + offset[2]], b));
    }

    let mut sim = Sim::new();
    let m = Machine { blocks: blocks.clone(), start: vec![], later: vec![] };
    if sim.start(&m, lim).is_err() {
        return None;
    }
    // Kick ONLY host pistons in exact original order
    for &p in host_kicks {
        let Some(&(_, b)) = host.blocks.iter().find(|&&(hp, _)| hp == p) else { return None };
        let Block::Piston { sticky, face, .. } = b else { return None };
        let code = if sticky { ev_s } else { ev_n };
        if sim.push_event(Event { at: p, block: code, data: [0, face] }).is_err() {
            return None;
        }
    }

    let mut at: HashMap<Pos, usize> = blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    let mut cur_pos: Vec<Pos> = blocks.iter().map(|b| b.0).collect();

    let mut first_eng_move: i32 = -1;
    let mut eng_pos_t_minus_30: Option<Vec<Pos>> = None;
    let mut eng_pos_t_minus_15: Option<Vec<Pos>> = None;
    let _ = &mut eng_pos_t_minus_15;

    let check_host_t = |t: usize, cur_pos: &[Pos]| -> usize {
        if t >= ref_hist.len() { return 0; }
        let rp = &ref_hist[t];
        let mut bad = 0;
        for i in 0..nh {
            if cur_pos[i] != rp[i] {
                bad += 1;
            }
        }
        bad
    };
    let check_host_win = |t: usize, cur_pos: &[Pos]| -> usize {
        if t >= ref_hist.len() { return 0; }
        let rp = &ref_hist[t];
        let (ylo, yhi) = clean_y_range.unwrap_or((i32::MIN, i32::MAX));
        let mut bad = 0;
        for i in 0..nh {
            let y0 = host.blocks[i].0[1];
            if y0 >= ylo && y0 <= yhi && cur_pos[i] != rp[i] {
                bad += 1;
            }
        }
        bad
    };

    let mut end_t = ticks;
    for t in 1..=ticks {
        if sim.tick().is_err() {
            return None;
        }
        for s in sim.strokes() {
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let moved: Vec<(Pos, usize)> = s
                .blocks
                .iter()
                .filter_map(|p| at.remove(p).map(|i| (step(*p, way), i)))
                .collect();
            for &(p, i) in &moved {
                at.insert(p, i);
                cur_pos[i] = p;
                if i >= nh && first_eng_move < 0 {
                    first_eng_move = t;
                }
            }
        }

        // Fast early bailouts
        if t == 30 && first_eng_move < 0 && ticks <= 120 {
            // allow up to t=60 for sweep-by starts
        }
        if t == 60 && first_eng_move < 0 {
            return None;
        }
        if t == 45 && host_is_closed {
            // If host already diverged significantly at t=45, skip quickly
            if check_host_t(45, &cur_pos) > 0 {
                return None;
            }
        }
        if t == 60 && !host_is_closed && clean_y_range.is_some() {
            if check_host_win(60, &cur_pos) > 0 {
                return None;
            }
        }
        if t == 90 && host_is_closed {
            if check_host_t(90, &cur_pos) > 0 {
                return None;
            }
        }
        if t == ticks - 30 {
            eng_pos_t_minus_30 = Some(cur_pos[nh..].to_vec());
        }
        if t == ticks {
            end_t = t;
        }
    }

    if first_eng_move < 0 {
        return None;
    }
    let Some(ref p30) = eng_pos_t_minus_30 else { return None };

    // Check every engine block moved +8 in z (and 0 in x,y) over last 30 gt
    let mut eng_bad = 0usize;
    let mut disp_sum = [0i64; 3];
    for j in 0..ne {
        let d = [
            cur_pos[nh + j][0] - p30[j][0],
            cur_pos[nh + j][1] - p30[j][1],
            cur_pos[nh + j][2] - p30[j][2],
        ];
        disp_sum[0] += d[0] as i64;
        disp_sum[1] += d[1] as i64;
        disp_sum[2] += d[2] as i64;
        if d != [0, 0, 8] {
            eng_bad += 1;
        }
    }
    let avg_d = [
        (disp_sum[0] / ne as i64) as i32,
        (disp_sum[1] / ne as i64) as i32,
        (disp_sum[2] / ne as i64) as i32,
    ];
    let host_bad = check_host_t(end_t as usize, &cur_pos);
    let host_win_bad = check_host_win(end_t as usize, &cur_pos);

    if eng_bad > 0 {
        return None;
    }
    if host_is_closed && host_bad > 0 {
        return None;
    }
    if !host_is_closed && host_win_bad > 0 {
        return None;
    }
    Some((first_eng_move, avg_d, eng_bad, host_bad, host_win_bad, end_t))
}

fn usage() {
    eprintln!("Usage: search --host H.txt --kicks H.kicks --pl PL --ticks T [--closed] [--clean-y LO,HI] [--eng-y LO,HI] [--dz-ahead MAX] [--max-dist D] [--engines e1,e2,...] [--out-dir DIR] [--max-hits N]");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let get = |flag: &str| -> Option<String> {
        args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1).cloned())
    };
    let has = |flag: &str| args.iter().any(|a| a == flag);

    let Some(host_path) = get("--host") else { usage(); return; };
    let Some(kicks_path) = get("--kicks") else { usage(); return; };
    let pl: usize = get("--pl").and_then(|s| s.parse().ok()).unwrap_or(18);
    let ticks: i32 = get("--ticks").and_then(|s| s.parse().ok()).unwrap_or(150);
    let closed = has("--closed");
    let clean_y_range = get("--clean-y").map(|s| {
        let v: Vec<i32> = s.split(',').map(|x| x.parse().unwrap()).collect();
        (v[0], v[1])
    });
    let host_y_focus = get("--focus-y").map(|s| {
        let v: Vec<i32> = s.split(',').map(|x| x.parse().unwrap()).collect();
        (v[0], v[1])
    });
    let dz_ahead: i32 = get("--dz-ahead").and_then(|s| s.parse().ok()).unwrap_or(12);
    let max_hits: usize = get("--max-hits").and_then(|s| s.parse().ok()).unwrap_or(20);
    let eng_dir = "/home/dryhb/Documents/MC/AI/Slimestone-killer/From_Pingu/chain_starting_engines/engines";
    let eng_names: Vec<String> = get("--engines")
        .map(|s| s.split(',').map(|x| x.to_string()).collect())
        .unwrap_or_else(|| vec!["fm987_q4".into(), "v2_q4".into(), "pat7_q0".into(), "pat7_q2".into(), "pingu987".into(), "pingu46".into(), "fm987_os46".into()]);

    let ev_s = piston_event_code(true);
    let ev_n = piston_event_code(false);

    let host = Machine::load(&host_path).unwrap();
    let kicks = load_kicks(&kicks_path);
    eprintln!("Host: {} ({}b, {}k), PL={pl}, ticks={ticks}, closed={closed}", host_path, host.blocks.len(), kicks.len());
    let (ref_end, ref_hist) = run_reference(&host, &kicks, pl, ticks, ev_s, ev_n);
    eprintln!("Reference ran to tick {ref_end}");
    if ref_end < ticks {
        eprintln!("WARNING: host reference stopped early at {ref_end}!");
    }

    // Build swept set of host positions over ticks 0..=45 (for candidate contact filtering)
    let (fy_lo, fy_hi) = host_y_focus.unwrap_or_else(|| {
        let miny = host.blocks.iter().map(|b| b.0[1]).min().unwrap_or(0);
        let maxy = host.blocks.iter().map(|b| b.0[1]).max().unwrap_or(0);
        let mid = (miny + maxy) / 2;
        (mid - 3, mid + 3)
    });
    let host_occ0: HashSet<Pos> = host.blocks.iter().map(|b| b.0).collect();
    // Target cells: neighbors of host blocks in focus-y at t=0..=45
    let max_sweep_t = (45usize).min(ref_hist.len() - 1);
    let mut swept_adj: HashSet<Pos> = HashSet::new();
    let mut swept_occ: HashSet<Pos> = HashSet::new();
    let mut focus_indices: Vec<usize> = Vec::new();
    for (i, &(p, _)) in host.blocks.iter().enumerate() {
        if p[1] >= fy_lo && p[1] <= fy_hi {
            focus_indices.push(i);
        }
    }
    for t in 0..=max_sweep_t {
        let rp = &ref_hist[t];
        for &i in &focus_indices {
            let p = rp[i];
            swept_occ.insert(p);
            for d in 0..6u8 {
                swept_adj.insert(step(p, d));
            }
        }
    }

    // Bounding box of focus host blocks at t=0
    let fx_min = focus_indices.iter().map(|&i| host.blocks[i].0[0]).min().unwrap_or(0);
    let fx_max = focus_indices.iter().map(|&i| host.blocks[i].0[0]).max().unwrap_or(0);
    let fz_min = focus_indices.iter().map(|&i| host.blocks[i].0[2]).min().unwrap_or(0);
    let fz_max = focus_indices.iter().map(|&i| host.blocks[i].0[2]).max().unwrap_or(0);

    let all_hits: Arc<Mutex<Vec<Hit>>> = Arc::new(Mutex::new(Vec::new()));

    for ename in &eng_names {
        let epath = format!("{eng_dir}/{ename}.txt");
        let base_eng = Machine::load(&epath).unwrap();
        let mut syms = vec![(false, base_eng.clone())];
        let mx_eng = mirror_x_machine(&base_eng);
        if mx_eng.blocks != base_eng.blocks {
            syms.push((true, mx_eng));
        }

        for (mirror_x, eng) in syms {
            if !engine_quiet_control(&eng, pl) {
                eprintln!("SKIP {ename} (mx={mirror_x}): failed quiet control at PL{pl}");
                continue;
            }
            let ex_max = eng.blocks.iter().map(|b| b.0[0]).max().unwrap_or(0);
            let ey_max = eng.blocks.iter().map(|b| b.0[1]).max().unwrap_or(0);
            let ez_max = eng.blocks.iter().map(|b| b.0[2]).max().unwrap_or(0);
            let eng_pistons: Vec<Pos> = eng
                .blocks
                .iter()
                .filter_map(|&(p, b)| matches!(b, Block::Piston { .. }).then_some(p))
                .collect();

            // Enumerate offsets where:
            // 1. Zero overlap with host at t=0.
            // 2. At least one engine piston is adjacent to a swept focus host block in t=0..=45
            //    (covers both immediate contact and sweep-by starts!).
            // 3. Engine starts mostly outside the host at t=0 (also checked by non-overlap).
            let mut offsets: Vec<Pos> = Vec::new();
            let mut seen_off: HashSet<Pos> = HashSet::new();
            let x_lo = fx_min - ex_max - 2;
            let x_hi = fx_max + 2;
            let y_lo = fy_lo - ey_max - 1;
            let y_hi = fy_hi + 1;
            let z_lo = fz_min - ez_max - 1;
            let z_hi = fz_max + dz_ahead;

            for dx in x_lo..=x_hi {
                for dy in y_lo..=y_hi {
                    for dz in z_lo..=z_hi {
                        let off = [dx, dy, dz];
                        // Must have at least one engine piston adjacent to swept host block
                        let mut touches_piston = false;
                        for &p in &eng_pistons {
                            let wp = [p[0] + dx, p[1] + dy, p[2] + dz];
                            if swept_adj.contains(&wp) && !swept_occ.contains(&wp) {
                                // OK, also ensure no collision at t=0 below
                                touches_piston = true;
                                break;
                            }
                        }
                        if !touches_piston {
                            continue;
                        }
                        // No overlap at t=0
                        let mut overlap = false;
                        for &(p, _) in &eng.blocks {
                            let wp = [p[0] + dx, p[1] + dy, p[2] + dz];
                            if host_occ0.contains(&wp) {
                                overlap = true;
                                break;
                            }
                        }
                        if overlap {
                            continue;
                        }
                        if seen_off.insert(off) {
                            offsets.push(off);
                        }
                    }
                }
            }
            // Prefer closer dz offsets first (immediate contact, then small sweep-by)
            offsets.sort_by_key(|o| (o[2].abs(), o[0].abs(), o[1].abs()));
            eprintln!("Engine {ename} (mx={mirror_x}, {}b): {} candidate offsets", eng.blocks.len(), offsets.len());
            if offsets.is_empty() {
                continue;
            }

            let queue = Arc::new(Mutex::new((0usize, offsets)));
            let hits_local: Arc<Mutex<Vec<Hit>>> = Arc::new(Mutex::new(Vec::new()));
            let stop_flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let tested = Arc::new(std::sync::atomic::AtomicUsize::new(0));

            let mut handles = Vec::new();
            for _ in 0..6 {
                let q = Arc::clone(&queue);
                let hl = Arc::clone(&hits_local);
                let sf = Arc::clone(&stop_flag);
                let tested = Arc::clone(&tested);
                let host = host.clone();
                let kicks = kicks.clone();
                let ref_hist = ref_hist.clone();
                let eng = eng.clone();
                let ename = ename.clone();
                handles.push(thread::spawn(move || {
                    loop {
                        if sf.load(std::sync::atomic::Ordering::Relaxed) {
                            break;
                        }
                        let off = {
                            let mut g = q.lock().unwrap();
                            if g.0 >= g.1.len() { break; }
                            let idx = g.0;
                            g.0 += 1;
                            g.1[idx]
                        };
                        let c = tested.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                        if c % 5000 == 0 {
                            eprintln!("  ...tested {c} offsets for {ename} (mx={mirror_x})");
                        }
                        if let Some((first_mv, disp, ebad, hbad, hwbad, et)) = eval_candidate(
                            &host, &kicks, &ref_hist, &eng, off, pl, ticks, ev_s, ev_n,
                            clean_y_range, closed,
                        ) {
                            let hit = Hit {
                                eng_name: ename.clone(),
                                mirror_x,
                                offset: off,
                                first_eng_move: first_mv,
                                eng_disp_last30: disp,
                                eng_bad_blocks: ebad,
                                host_bad_blocks: hbad,
                                host_window_bad: hwbad,
                                total_blocks: host.blocks.len() + eng.blocks.len(),
                                ticks_run: et,
                                pl,
                            };
                            println!(
                                "HIT {} mx={} off=({},{},{}) first_mv={} disp={:?} hbad={} hwbad={} tot={}b T={} PL={}",
                                hit.eng_name, hit.mirror_x, off[0], off[1], off[2],
                                hit.first_eng_move, hit.eng_disp_last30, hit.host_bad_blocks,
                                hit.host_window_bad, hit.total_blocks, hit.ticks_run, hit.pl
                            );
                            let mut lg = hl.lock().unwrap();
                            lg.push(hit);
                            if lg.len() >= max_hits {
                                sf.store(true, std::sync::atomic::Ordering::Relaxed);
                            }
                        }
                    }
                }));
            }
            for h in handles {
                h.join().unwrap();
            }
            let lg = hits_local.lock().unwrap();
            eprintln!("  Done {ename} (mx={mirror_x}): {} hits", lg.len());
            all_hits.lock().unwrap().extend(lg.iter().cloned());
        }
    }
    eprintln!("TOTAL HITS: {}", all_hits.lock().unwrap().len());
}
