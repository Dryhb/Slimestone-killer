//! Fast startup census: check D4 symmetries around +z and 1-update / 2-update triggers
//! for all 4-in-15 engines at rest (0 kicks).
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

fn sym_z(m: &Machine, rot: usize, mirror_x: bool) -> Machine {
    let mut cur = if mirror_x {
        m.mapped(
            |p| [-p[0], p[1], p[2]],
            |d| match d {
                WEST => EAST,
                EAST => WEST,
                d => d,
            },
        )
    } else {
        m.clone()
    };
    for _ in 0..(rot % 4) {
        cur = cur.mapped(
            |p| [-p[1], p[0], p[2]],
            |d| match d {
                EAST => UP,
                UP => WEST,
                WEST => DOWN,
                DOWN => EAST,
                d => d,
            },
        );
    }
    let mx = cur.blocks.iter().map(|b| b.0[0]).min().unwrap_or(0);
    let my = cur.blocks.iter().map(|b| b.0[1]).min().unwrap_or(0);
    let mz = cur.blocks.iter().map(|b| b.0[2]).min().unwrap_or(0);
    cur.moved([-mx, -my, -mz])
}

fn sym_pos_z(p: Pos, rot: usize, mirror_x: bool, orig: &Machine) -> Pos {
    let mut q = if mirror_x { [-p[0], p[1], p[2]] } else { p };
    for _ in 0..(rot % 4) {
        q = [-q[1], q[0], q[2]];
    }
    let mut minx = i32::MAX;
    let mut miny = i32::MAX;
    let mut minz = i32::MAX;
    for &(b, _) in &orig.blocks {
        let mut r = if mirror_x { [-b[0], b[1], b[2]] } else { b };
        for _ in 0..(rot % 4) {
            r = [-r[1], r[0], r[2]];
        }
        minx = minx.min(r[0]);
        miny = miny.min(r[1]);
        minz = minz.min(r[2]);
    }
    [q[0] - minx, q[1] - miny, q[2] - minz]
}

/// Fast screen + strict steady-state check for 4-in-15 (+z) on ALL blocks.
/// Returns Some((steady_from_tick, final_cell_count)).
fn verify_flying_fast(sim: &mut Sim, _expected_blocks: usize, max_ticks: i32) -> Option<(i32, i32)> {
    // Phase 1: fast 45-tick liveness check without cell snapshots.
    let screen = 45.min(max_ticks);
    let mut strokes = 0usize;
    for _ in 1..=screen {
        if sim.tick().is_err() {
            return None;
        }
        if sim.quiet() {
            return None;
        }
        strokes += sim.strokes().iter().filter(|s| !s.blocks.is_empty()).count();
    }
    if strokes < 12 {
        return None;
    }

    // Phase 2: check exact period 15 with shift (0,0,4) over ticks screen..max_ticks.
    type State = (Vec<(Pos, Block, Option<Going>)>, Vec<(Pos, i32)>, Pos);
    let snap = |sim: &mut Sim| -> Option<State> {
        if !sim.events().is_empty() {
            return None;
        }
        let mut cells = sim.cells();
        let low = [0, 1, 2].map(|a| cells.iter().map(|c| c.at[a]).min().unwrap_or(0));
        cells.sort_unstable();
        let norm_cells = cells
            .iter()
            .map(|c| ([c.at[0] - low[0], c.at[1] - low[1], c.at[2] - low[2]], c.block, c.moving))
            .collect();
        let norm_ticks = sim
            .ticks()
            .into_iter()
            .map(|(p, d)| ([p[0] - low[0], p[1] - low[1], p[2] - low[2]], d))
            .collect();
        Some((norm_cells, norm_ticks, low))
    };

    // Quick movement check: cell count and z should keep growing
    let mut ring: Vec<Option<State>> = vec![None; 15];
    let mut cur_t = screen;
    if let Some(s) = snap(sim) {
        ring[(cur_t % 15) as usize] = Some(s);
    }
    while cur_t < max_ticks {
        cur_t += 1;
        if sim.tick().is_err() || sim.quiet() {
            return None;
        }
        let cur = snap(sim);
        if let (Some(ref c), Some(ref prev)) = (&cur, &ring[(cur_t % 15) as usize]) {
            if c.2[2] - prev.2[2] == 4
                && c.2[0] == prev.2[0]
                && c.2[1] == prev.2[1]
                && c.0 == prev.0
                && c.1 == prev.1
            {
                // Verify 2 more cycles of 15 gt
                let mut ok = true;
                for k in 1..=2 {
                    for _ in 0..15 {
                        if sim.tick().is_err() {
                            ok = false;
                            break;
                        }
                    }
                    if !ok { break; }
                    match snap(sim) {
                        Some(ref nxt) if nxt.0 == c.0 && nxt.1 == c.1 && nxt.2 == [c.2[0], c.2[1], c.2[2] + 4 * k] => {}
                        _ => { ok = false; break; }
                    }
                }
                if ok {
                    return Some((cur_t - 15, sim.cells().len() as i32));
                }
            }
        }
        ring[(cur_t % 15) as usize] = cur;
    }
    None
}

fn check_kicked(m: &Machine, kicks: &[Pos], lim: usize, ev_s: u8, ev_n: u8) -> Option<i32> {
    let mut sim = Sim::new();
    if sim.start(m, lim).is_err() {
        return None;
    }
    let map: HashMap<Pos, Block> = m.blocks.iter().copied().collect();
    for &p in kicks {
        if let Some(Block::Piston { sticky, face, .. }) = map.get(&p) {
            let code = if *sticky { ev_s } else { ev_n };
            if sim.push_event(Event { at: p, block: code, data: [0, *face] }).is_err() {
                return None;
            }
        } else {
            return None;
        }
    }
    verify_flying_fast(&mut sim, m.blocks.len(), 120).map(|(from, _)| from)
}

fn try_trigger(m: &Machine, start: Vec<Trigger>, later: Vec<(i32, Trigger)>, lim: usize) -> Option<(i32, i32)> {
    let mut m2 = m.clone();
    m2.start = start;
    m2.later = later;
    let mut sim = Sim::new();
    if sim.start(&m2, lim).is_err() {
        return None;
    }
    verify_flying_fast(&mut sim, m.blocks.len(), 120)
}

fn test_1update(m: &Machine, lim: usize) -> (bool, Vec<String>) {
    let n = m.blocks.len();
    let mut sim0 = Sim::new();
    let mut quiet0 = false;
    if sim0.start(m, lim).is_ok() {
        let mut strokes0 = 0;
        for _ in 0..60 {
            if sim0.tick().is_err() { break; }
            strokes0 += sim0.strokes().len();
        }
        quiet0 = strokes0 == 0;
    }

    let occupied: HashSet<Pos> = m.blocks.iter().map(|b| b.0).collect();
    let pistons: Vec<Pos> = m
        .blocks
        .iter()
        .filter_map(|&(p, b)| matches!(b, Block::Piston { .. }).then_some(p))
        .collect();

    let mut hits = Vec::new();
    // Single Update(p)
    for &p in &pistons {
        if let Some((from, cc)) = try_trigger(m, vec![Trigger::Update(p)], vec![], lim) {
            if cc == n as i32 {
                hits.push(format!("update {} {} {} (steady@{})", p[0], p[1], p[2], from));
            }
        }
    }
    // Single empty neighbor adjacent to any piston
    let mut neigh: HashSet<Pos> = HashSet::new();
    for &p in &pistons {
        for d in 0..6u8 {
            let q = step(p, d);
            if !occupied.contains(&q) {
                neigh.insert(q);
            }
        }
    }
    let mut neigh_v: Vec<Pos> = neigh.into_iter().collect();
    neigh_v.sort();
    for &q in &neigh_v {
        if let Some((from, cc)) = try_trigger(m, vec![Trigger::Pulse(q)], vec![], lim) {
            if cc == n as i32 {
                hits.push(format!("pulse {} {} {} (steady@{})", q[0], q[1], q[2], from));
            }
        }
        for &(bname, blk) in &[
            ("terra", Block::Terracotta(SOUTH)),
            ("redstone", Block::Redstone),
            ("glass", Block::Glass),
            ("slime", Block::Slime),
            ("honey", Block::Honey),
        ] {
            if let Some((from, cc)) = try_trigger(m, vec![Trigger::Poke(q, Some(blk))], vec![], lim) {
                if cc == n as i32 {
                    hits.push(format!("poke {} {} {} {} (steady@{})", q[0], q[1], q[2], bname, from));
                } else if cc == (n + 1) as i32 {
                    hits.push(format!("poke {} {} {} {} [+1b] (steady@{})", q[0], q[1], q[2], bname, from));
                }
            }
        }
        for &(bname, blk) in &[("terra", Block::Terracotta(SOUTH)), ("redstone", Block::Redstone)] {
            for &rm_t in &[1i32, 3, 6] {
                if let Some((from, cc)) = try_trigger(
                    m,
                    vec![Trigger::Poke(q, Some(blk))],
                    vec![(rm_t, Trigger::Poke(q, None))],
                    lim,
                ) {
                    if cc == n as i32 {
                        hits.push(format!("temp_poke {} {} {} {} rm@{} (steady@{})", q[0], q[1], q[2], bname, rm_t, from));
                    }
                }
            }
        }
    }
    (quiet0, hits)
}

fn test_2update(m: &Machine, lim: usize) -> Vec<String> {
    let n = m.blocks.len();
    let pistons: Vec<Pos> = m
        .blocks
        .iter()
        .filter_map(|&(p, b)| matches!(b, Block::Piston { .. }).then_some(p))
        .collect();
    let mut hits = Vec::new();
    // Simultaneous pairs (p1, p2)
    for i in 0..pistons.len() {
        for j in (i + 1)..pistons.len() {
            let (p1, p2) = (pistons[i], pistons[j]);
            if let Some((from, cc)) = try_trigger(m, vec![Trigger::Update(p1), Trigger::Update(p2)], vec![], lim) {
                if cc == n as i32 {
                    hits.push(format!("upd2 ({},{},{})+({},{},{})@0 (steady@{})", p1[0], p1[1], p1[2], p2[0], p2[1], p2[2], from));
                    if hits.len() >= 10 { return hits; }
                }
            }
        }
    }
    // Staggered pairs (p1@0, p2@dt) for dt=1..=6
    for i in 0..pistons.len() {
        for j in 0..pistons.len() {
            if i == j { continue; }
            let (p1, p2) = (pistons[i], pistons[j]);
            for dt in 1..=6 {
                if let Some((from, cc)) = try_trigger(m, vec![Trigger::Update(p1)], vec![(dt, Trigger::Update(p2))], lim) {
                    if cc == n as i32 {
                        hits.push(format!("upd2 ({},{},{})@0+({},{},{})@{} (steady@{})", p1[0], p1[1], p1[2], p2[0], p2[1], p2[2], dt, from));
                        if hits.len() >= 10 { return hits; }
                        break;
                    }
                }
            }
        }
    }
    hits
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let do_pairs = args.iter().any(|a| a == "--pairs");
    let filter: Option<&str> = args.iter().find(|a| !a.starts_with("--")).map(|s| s.as_str());
    let dir = "/home/dryhb/Documents/MC/AI/Slimestone-killer/From_Pingu/chain_starting_engines/engines";
    let ev_s = piston_event_code(true);
    let ev_n = piston_event_code(false);

    let all_specs: Vec<(&str, usize)> = vec![
        ("e48_q0", 15), ("e48_q1", 15), ("e48_q2", 15), ("e48_q3", 15), ("e48_q4", 15),
        ("e48m_q0", 15), ("e48_bundle", 15),
        ("pingu987", 16), ("pingu46", 16),
        ("fm987_q0", 16), ("fm987_q1", 16), ("fm987_q2", 16), ("fm987_q3", 16), ("fm987_q4", 16),
        ("fm987m_q0", 16), ("fm987_os46", 16),
        ("v2_q0", 16), ("v2_q1", 16), ("v2_q2", 16), ("v2_q3", 16), ("v2_q4", 16),
        ("v2m_q0", 16),
        ("pat7_q0", 16), ("pat7_q1", 16), ("pat7_q2", 16), ("pat7_q3", 16), ("pat7_q4", 16),
        ("pat7m_q0", 16),
    ];
    let specs: Vec<(&str, usize)> = all_specs
        .into_iter()
        .filter(|(n, _)| filter.map_or(true, |f| n.contains(f)))
        .collect();

    let queue = Arc::new(Mutex::new(specs));
    let mut handles = Vec::new();
    for _ in 0..6 {
        let q = Arc::clone(&queue);
        let dir = dir.to_string();
        handles.push(thread::spawn(move || {
            loop {
                let item = q.lock().unwrap().pop();
                let Some((name, lim)) = item else { break };
                let txt = format!("{dir}/{name}.txt");
                let kicks_path = format!("{dir}/{name}.kicks");
                let m = Machine::load(&txt).unwrap();
                let kicks = load_kicks(&kicks_path);
                let mut info = format!("=== {name} ({}b, PL{lim}, {}k) ===\n", m.blocks.len(), kicks.len());
                if !kicks.is_empty() {
                    let mut flying_syms = Vec::new();
                    for mirror_x in [false, true] {
                        for rot in 0..4usize {
                            let sm = sym_z(&m, rot, mirror_x);
                            let sk: Vec<Pos> = kicks.iter().map(|&p| sym_pos_z(p, rot, mirror_x, &m)).collect();
                            if check_kicked(&sm, &sk, lim, ev_s, ev_n).is_some() {
                                flying_syms.push((rot, mirror_x));
                            }
                        }
                    }
                    info.push_str(&format!("  D4 kicked ok @PL{lim}: {:?}\n", flying_syms));
                    let mut ok_pls = Vec::new();
                    for pl in (lim.saturating_sub(2))..=32 {
                        if check_kicked(&m, &kicks, pl, ev_s, ev_n).is_some() {
                            ok_pls.push(pl);
                        }
                    }
                    info.push_str(&format!("  kicked PL ok: {:?}\n", ok_pls));
                    let (q0, s1) = test_1update(&m, lim);
                    info.push_str(&format!("  id(0,false): quiet0={q0}, 1-upd={}\n", s1.len()));
                    for h in s1.iter().take(6) {
                        info.push_str(&format!("    1u: {h}\n"));
                    }
                    if do_pairs && s1.is_empty() {
                        let s2 = test_2update(&m, lim);
                        info.push_str(&format!("  id(0,false): 2-upd={}\n", s2.len()));
                        for h in s2.iter().take(6) {
                            info.push_str(&format!("    2u: {h}\n"));
                        }
                    }
                } else {
                    let mut flying_syms = Vec::new();
                    for mirror_x in [false, true] {
                        for rot in 0..4usize {
                            let sm = sym_z(&m, rot, mirror_x);
                            let (q0, s1) = test_1update(&sm, lim);
                            if !s1.is_empty() {
                                flying_syms.push((rot, mirror_x));
                                if rot == 0 && !mirror_x {
                                    info.push_str(&format!("  id(0,false): quiet0={q0}, 1-upd={}\n", s1.len()));
                                    for h in s1.iter().take(6) {
                                        info.push_str(&format!("    1u: {h}\n"));
                                    }
                                }
                            }
                        }
                    }
                    info.push_str(&format!("  D4 1-upd ok @PL{lim}: {:?}\n", flying_syms));
                }
                print!("{info}");
            }
        }));
    }
    for h in handles { h.join().unwrap(); }
}
