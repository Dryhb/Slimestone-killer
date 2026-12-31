//! Strict verifier & exporter for host + started engine(s) (0 kicks on new engines).
//! Supports 900-gt verification, PL sweeps, multi-engine cascades, and control tests.
use jsim::*;
use std::collections::HashMap;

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

fn run_ref(host: &Machine, kicks: &[Pos], lim: usize, ticks: i32, ev_s: u8, ev_n: u8) -> (i32, Vec<Vec<Pos>>) {
    let mut sim = Sim::new();
    sim.start(host, lim).unwrap();
    let map: HashMap<Pos, Block> = host.blocks.iter().copied().collect();
    for &p in kicks {
        let Block::Piston { sticky, face, .. } = map[&p] else { panic!("bad kick {p:?}") };
        sim.push_event(Event { at: p, block: if sticky { ev_s } else { ev_n }, data: [0, face] }).unwrap();
    }
    let mut at: HashMap<Pos, usize> = host.blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
    let mut cur: Vec<Pos> = host.blocks.iter().map(|b| b.0).collect();
    let mut hist = vec![cur.clone()];
    let mut end_t = ticks;
    for t in 1..=ticks {
        if sim.tick().is_err() {
            end_t = t - 1;
            break;
        }
        for s in sim.strokes() {
            let way = if s.extends { s.face } else { s.face ^ 1 };
            let moved: Vec<(Pos, usize)> = s.blocks.iter().filter_map(|p| at.remove(p).map(|i| (step(*p, way), i))).collect();
            for &(p, i) in &moved {
                at.insert(p, i);
                cur[i] = p;
            }
        }
        hist.push(cur.clone());
    }
    (end_t, hist)
}

fn control_quiet(eng: &Machine, lim: usize) -> (bool, usize) {
    let mut sim = Sim::new();
    if sim.start(eng, lim).is_err() {
        return (false, 999);
    }
    let mut st = 0;
    for _ in 0..60 {
        if sim.tick().is_err() { return (false, 999); }
        st += sim.strokes().len();
    }
    (st == 0, st)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let get = |flag: &str| -> Option<String> {
        args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1).cloned())
    };
    let has = |flag: &str| args.iter().any(|a| a == flag);

    let host_path = get("--host").expect("--host required");
    let kicks_path = get("--kicks").expect("--kicks required");
    let ticks: i32 = get("--ticks").and_then(|s| s.parse().ok()).unwrap_or(900);
    let pl_range = get("--pl").unwrap_or_else(|| "18..18".into());
    let (pl_lo, pl_hi): (usize, usize) = if let Some((a, b)) = pl_range.split_once("..") {
        (a.parse().unwrap(), b.parse().unwrap())
    } else {
        let p: usize = pl_range.parse().unwrap();
        (p, p)
    };
    let clean_y = get("--clean-y").map(|s| {
        let v: Vec<i32> = s.split(',').map(|x| x.parse().unwrap()).collect();
        (v[0], v[1])
    });
    let eng_dir = "/home/dryhb/Documents/MC/AI/Slimestone-killer/From_Pingu/chain_starting_engines/engines";

    // Parse one or more --eng NAME:mx:dx,dy,dz specs
    let mut eng_specs: Vec<(String, bool, Pos, Machine)> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--eng" {
            let spec = &args[i + 1];
            let parts: Vec<&str> = spec.split(':').collect();
            let name = parts[0].to_string();
            let mx = parts[1] == "true" || parts[1] == "1";
            let off_v: Vec<i32> = parts[2].split(',').map(|x| x.parse().unwrap()).collect();
            let off = [off_v[0], off_v[1], off_v[2]];
            let p = if name.ends_with(".txt") { name.clone() } else { format!("{eng_dir}/{name}.txt") };
            let m0 = Machine::load(&p).unwrap();
            let m = if mx { mirror_x_machine(&m0) } else { m0 };
            eng_specs.push((name, mx, off, m));
            i += 2;
        } else {
            i += 1;
        }
    }

    // Optional extra single block adapters: --add x,y,z,block_spec
    let mut extra_blocks: Vec<(Pos, Block)> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--add" {
            let spec = &args[i + 1];
            let parts: Vec<&str> = spec.split(',').collect();
            let pos = [parts[0].parse().unwrap(), parts[1].parse().unwrap(), parts[2].parse().unwrap()];
            let b = match parts[3] {
                "redstone" => Block::Redstone,
                "slime" => Block::Slime,
                "honey" => Block::Honey,
                "terra" => Block::Terracotta(NORTH),
                "glass" => Block::Glass,
                _ => panic!("unknown add block"),
            };
            extra_blocks.push((pos, b));
            i += 2;
        } else {
            i += 1;
        }
    }

    let ev_s = piston_event_code(true);
    let ev_n = piston_event_code(false);
    let host = Machine::load(&host_path).unwrap();
    let kicks = load_kicks(&kicks_path);
    let nh = host.blocks.len();

    // Check control (engine alone quiet 60 gt)
    for (name, mx, off, eng) in &eng_specs {
        let (ok, st) = control_quiet(eng, pl_lo.max(16));
        println!("CONTROL {name} mx={mx} off={off:?} ({}b): quiet_60gt={ok} (strokes={st})", eng.blocks.len());
    }

    // Combined blocks
    let mut blocks = host.blocks.clone();
    let mut ranges: Vec<(String, usize, usize)> = Vec::new();
    for (name, mx, off, eng) in &eng_specs {
        let start = blocks.len();
        for &(p, b) in &eng.blocks {
            blocks.push(([p[0] + off[0], p[1] + off[1], p[2] + off[2]], b));
        }
        ranges.push((format!("{name}(mx={mx},off={off:?})"), start, blocks.len()));
    }
    let extra_start = blocks.len();
    for &b in &extra_blocks {
        blocks.push(b);
    }
    if !extra_blocks.is_empty() {
        ranges.push(("extra".into(), extra_start, blocks.len()));
    }

    // Check overlaps at t=0
    let mut occ: HashMap<Pos, usize> = HashMap::new();
    for (idx, &(p, _)) in blocks.iter().enumerate() {
        if let Some(prev) = occ.insert(p, idx) {
            panic!("OVERLAP at {p:?} between block {prev} and {idx}!");
        }
    }
    println!("Combined machine: {}b ({} host + {} extra/eng), {} host kicks (0 engine kicks)", blocks.len(), nh, blocks.len() - nh, kicks.len());

    // Save if requested
    if let Some(prefix) = get("--save") {
        let mx = blocks.iter().map(|b| b.0[0]).min().unwrap_or(0);
        let my = blocks.iter().map(|b| b.0[1]).min().unwrap_or(0);
        let mz = blocks.iter().map(|b| b.0[2]).min().unwrap_or(0);
        let shift = [-mx, -my, -mz];
        let mut norm_m = Machine {
            blocks: blocks.iter().map(|&(p, b)| ([p[0] + shift[0], p[1] + shift[1], p[2] + shift[2]], b)).collect(),
            start: vec![],
            later: vec![],
        };
        norm_m.blocks.sort_by_key(|&(p, _)| (p[1], p[2], p[0]));
        std::fs::write(format!("{prefix}.txt"), norm_m.write()).unwrap();
        let kicks_txt: String = kicks
            .iter()
            .map(|p| format!("{},{},{}\n", p[0] + shift[0], p[1] + shift[1], p[2] + shift[2]))
            .collect();
        std::fs::write(format!("{prefix}.kicks"), kicks_txt).unwrap();
        println!("Saved {prefix}.txt and {prefix}.kicks (shift={shift:?})");
    }

    // Cache ref host per PL if needed (or compute host ref for each PL)
    let mut ok_pls = Vec::new();
    let mut bad_pls = Vec::new();
    let verbose = has("--verbose");

    for pl in pl_lo..=pl_hi {
        let (ref_end, ref_hist) = run_ref(&host, &kicks, pl, ticks, ev_s, ev_n);
        let mut sim = Sim::new();
        let m = Machine { blocks: blocks.clone(), start: vec![], later: vec![] };
        if sim.start(&m, pl).is_err() {
            println!("PL{pl:2}: FAIL start");
            bad_pls.push(pl);
            continue;
        }
        let host_map: HashMap<Pos, Block> = host.blocks.iter().copied().collect();
        for &p in &kicks {
            let Block::Piston { sticky, face, .. } = host_map[&p] else { panic!() };
            sim.push_event(Event { at: p, block: if sticky { ev_s } else { ev_n }, data: [0, face] }).unwrap();
        }
        let mut at: HashMap<Pos, usize> = blocks.iter().enumerate().map(|(i, b)| (b.0, i)).collect();
        let mut cur: Vec<Pos> = blocks.iter().map(|b| b.0).collect();
        let mut hist: Vec<Vec<Pos>> = Vec::with_capacity((ticks + 1) as usize);
        hist.push(cur.clone());
        let mut first_mv: Vec<i32> = vec![-1; ranges.len()];
        let mut end_t = ticks;
        for t in 1..=ticks {
            if sim.tick().is_err() {
                end_t = t - 1;
                break;
            }
            for s in sim.strokes() {
                let way = if s.extends { s.face } else { s.face ^ 1 };
                let moved: Vec<(Pos, usize)> = s.blocks.iter().filter_map(|p| at.remove(p).map(|i| (step(*p, way), i))).collect();
                for &(p, i) in &moved {
                    at.insert(p, i);
                    cur[i] = p;
                    for (ri, &(_, lo, hi)) in ranges.iter().enumerate() {
                        if i >= lo && i < hi && first_mv[ri] < 0 {
                            first_mv[ri] = t;
                        }
                    }
                }
            }
            hist.push(cur.clone());
        }

        if end_t < ticks {
            println!("PL{pl:2}: FAIL sim error at t={end_t} (ref_end={ref_end})");
            bad_pls.push(pl);
            continue;
        }

        // Check host vs ref
        let (ylo, yhi) = clean_y.unwrap_or((i32::MIN, i32::MAX));
        let mut host_bad_end = 0usize;
        let mut host_bad_any = 0usize;
        let mut host_win_bad = 0usize;
        for t in (0..=ticks as usize).step_by(15) {
            if t >= ref_hist.len() || t >= hist.len() { break; }
            let mut bad_t = 0;
            for j in 0..nh {
                if hist[t][j] != ref_hist[t][j] {
                    bad_t += 1;
                    if host.blocks[j].0[1] >= ylo && host.blocks[j].0[1] <= yhi && t == ticks as usize {
                        host_win_bad += 1;
                    }
                }
            }
            if bad_t > 0 && host_bad_any == 0 {
                host_bad_any = t;
            }
            if t == ticks as usize {
                host_bad_end = bad_t;
            }
        }
        // Check if host itself flew 4-in-15 over all ticks for closed machines
        let mut host_4in15_bad = 0usize;
        if clean_y.is_none() {
            for j in 0..nh {
                for t in 15..=ticks as usize {
                    let d = [
                        hist[t][j][0] - hist[t - 15][j][0],
                        hist[t][j][1] - hist[t - 15][j][1],
                        hist[t][j][2] - hist[t - 15][j][2],
                    ];
                    if d != [0, 0, 4] {
                        host_4in15_bad += 1;
                        break;
                    }
                }
            }
        }

        // Check each started engine for exact 4-in-15 steady state
        let mut all_eng_ok = true;
        let mut eng_reports = Vec::new();
        for (ri, (label, lo, hi)) in ranges.iter().enumerate() {
            if label == "extra" { continue; }
            // Find earliest steady tick t0 where for ALL t in t0+15..=ticks, every block moves [0,0,4] per 15 gt
            let mut steady_from: Option<i32> = None;
            for t0 in 0..=(ticks - 30) {
                let mut ok = true;
                for t in (t0 + 15) as usize..=ticks as usize {
                    for j in *lo..*hi {
                        let d = [
                            hist[t][j][0] - hist[t - 15][j][0],
                            hist[t][j][1] - hist[t - 15][j][1],
                            hist[t][j][2] - hist[t - 15][j][2],
                        ];
                        if d != [0, 0, 4] {
                            ok = false;
                            break;
                        }
                    }
                    if !ok { break; }
                }
                if ok {
                    steady_from = Some(t0);
                    break;
                }
            }
            let total_z_min = (*lo..*hi).map(|j| hist[ticks as usize][j][2] - hist[0][j][2]).min().unwrap_or(0);
            let total_z_max = (*lo..*hi).map(|j| hist[ticks as usize][j][2] - hist[0][j][2]).max().unwrap_or(0);
            if steady_from.is_none() {
                all_eng_ok = false;
            }
            eng_reports.push(format!(
                "eng{ri}: first_mv={}, steady={:?}, dz=[{total_z_min},{total_z_max}]",
                first_mv[ri], steady_from
            ));
        }

        let host_ok = if clean_y.is_some() { host_win_bad == 0 } else { host_bad_end == 0 && host_4in15_bad == 0 };
        let overall = host_ok && all_eng_ok && ref_end == ticks;
        if overall {
            ok_pls.push(pl);
            println!("PL{pl:2}: PASS | host_bad={host_bad_end} (win={host_win_bad}, 4in15={host_4in15_bad}, first_diff={host_bad_any}) | {}", eng_reports.join(" | "));
        } else {
            bad_pls.push(pl);
            if verbose || pl_lo == pl_hi || (pl >= pl_lo && pl <= pl_hi) {
                println!("PL{pl:2}: FAIL | ref_end={ref_end} host_bad={host_bad_end} (win={host_win_bad}, 4in15={host_4in15_bad}, first_diff={host_bad_any}) | {}", eng_reports.join(" | "));
            }
        }
    }
    println!("SUMMARY PL ok: {:?}", ok_pls);
    println!("SUMMARY PL fail: {:?}", bad_pls);
}
