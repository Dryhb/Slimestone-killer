use jsim::{fate, Block, Fate, Machine, Pos, Sim, Trigger, DOWN, EAST, NORTH, SOUTH, UP, WEST};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

fn rot_block(b: Block) -> Block {
    let dir = |d: u8| match d {
        NORTH => WEST,
        SOUTH => EAST,
        EAST => SOUTH,
        WEST => NORTH,
        other => other,
    };
    match b {
        Block::Terracotta(d) => Block::Terracotta(dir(d)),
        Block::Observer { looks, powered } => Block::Observer { looks: dir(looks), powered },
        Block::Piston { sticky, face, extended } => Block::Piston { sticky, face: dir(face), extended },
        Block::Head { sticky, face } => Block::Head { sticky, face: dir(face) },
        other => other,
    }
}

fn load_fm1756_rotated_base() -> (Vec<(Pos, Block)>, Vec<(Pos, Block)>) {
    // Returns (west_module, core_middle) after (x,y,z) -> (z,y,x)
    let m = Machine::load("catalog/machines/FM-1756.1.txt").unwrap();
    let drop: HashSet<Pos> = [
        [0, 0, 7], [0, 0, 6], [0, 0, 5], [0, 1, 7], [0, 1, 6], [0, 2, 7],
        [1, 0, 6], [2, 1, 4], [0, 2, 5], [0, 2, 4],
        [1, 1, 5], [1, 0, 5], [2, 1, 5], // we'll build East module cleanly from scratch
    ]
    .into_iter()
    .collect();

    let mut west = vec![];
    let mut mid = vec![];
    for (p, b) in m.blocks {
        if drop.contains(&p) {
            continue;
        }
        let rp = [p[2], p[1], p[0]];
        let rb = rot_block(b);
        if rp[0] <= 2 && !(rp == [2, 1, 0]) {
            west.push((rp, rb));
        } else {
            mid.push((rp, rb));
        }
    }
    (west, mid)
}

fn neighbors(p: Pos) -> [Pos; 6] {
    [
        [p[0] - 1, p[1], p[2]],
        [p[0] + 1, p[1], p[2]],
        [p[0], p[1] - 1, p[2]],
        [p[0], p[1] + 1, p[2]],
        [p[0], p[1], p[2] - 1],
        [p[0], p[1], p[2] + 1],
    ]
}

fn manhattan(a: Pos, b: Pos) -> i32 {
    (a[0] - b[0]).abs() + (a[1] - b[1]).abs() + (a[2] - b[2]).abs()
}

/// Enumerate connected slime trees of size <= max_slime that contain `must_slime` and touch every `terminal` (each terminal is non-slime).
/// Avoids `forbidden` positions.
fn find_slime_trees(
    must_slime: &[Pos],
    terminals: &[Pos],
    forbidden: &HashSet<Pos>,
    bounds: ([i32; 2], [i32; 2], [i32; 2]),
    max_slime: usize,
    max_results: usize,
) -> Vec<Vec<Pos>> {
    let mut results = Vec::new();
    let mut seen: HashSet<Vec<Pos>> = HashSet::new();

    // Check which terminals are already touched by a set of slime cells
    let in_bounds = |p: Pos| {
        p[0] >= bounds.0[0] && p[0] <= bounds.0[1]
            && p[1] >= bounds.1[0] && p[1] <= bounds.1[1]
            && p[2] >= bounds.2[0] && p[2] <= bounds.2[1]
    };

    let mut start: Vec<Pos> = must_slime.to_vec();
    start.sort_unstable();
    let start_set: HashSet<Pos> = start.iter().copied().collect();

    // BFS / DFS with pruning by min distance to uncovered terminals
    let mut stack: Vec<Vec<Pos>> = vec![start];
    seen.insert(stack[0].clone());

    let mut q: VecDeque<Vec<Pos>> = VecDeque::new();
    q.push_back(must_slime.to_vec());

    while let Some(cur) = q.pop_front() {
        if results.len() >= max_results {
            break;
        }
        let cur_set: HashSet<Pos> = cur.iter().copied().collect();
        // Check if cur is connected (we grow from must_slime[0], assume must_slime is connected or length 1)
        let mut uncovered: Vec<Pos> = Vec::new();
        for &t in terminals {
            if !neighbors(t).iter().any(|n| cur_set.contains(n)) {
                uncovered.push(t);
            }
        }
        if uncovered.is_empty() {
            // Check all must_slime are connected
            let mut vis = HashSet::new();
            let mut bfs = VecDeque::new();
            bfs.push_back(cur[0]);
            vis.insert(cur[0]);
            while let Some(u) = bfs.pop_front() {
                for v in neighbors(u) {
                    if cur_set.contains(&v) && vis.insert(v) {
                        bfs.push_back(v);
                    }
                }
            }
            if vis.len() == cur.len() {
                results.push(cur.clone());
            }
            continue;
        }
        let rem = max_slime - cur.len();
        if rem == 0 {
            continue;
        }
        // Lower bound: max over uncovered terminals of (min dist to cur - 1)
        let mut lb = 0usize;
        for &t in &uncovered {
            let md = cur.iter().map(|&c| manhattan(c, t)).min().unwrap_or(99);
            if md > 1 {
                lb = lb.max((md - 1) as usize);
            }
        }
        if lb > rem {
            continue;
        }

        // Pick the farthest uncovered terminal to branch toward (reduces branching factor dramatically!)
        let target = *uncovered
            .iter()
            .max_by_key(|&&t| cur.iter().map(|&c| manhattan(c, t)).min().unwrap_or(99))
            .unwrap();
        let cur_dist = cur.iter().map(|&c| manhattan(c, target)).min().unwrap_or(99);

        // Candidate extensions: any empty in-bounds neighbor of cur that gets closer to target (or within slack)
        let mut cands: HashSet<Pos> = HashSet::new();
        for &c in &cur {
            for n in neighbors(c) {
                if !cur_set.contains(&n) && !forbidden.contains(&n) && in_bounds(n) {
                    let nd = manhattan(n, target);
                    // Allow detour only if we have spare budget
                    if nd < cur_dist || (rem > lb && nd <= cur_dist + 1) {
                        cands.insert(n);
                    }
                }
            }
        }
        for n in cands {
            let mut nxt = cur.clone();
            nxt.push(n);
            nxt.sort_unstable();
            if seen.insert(nxt.clone()) {
                q.push_back(nxt);
            }
        }
    }
    let _ = start_set;
    results
}

#[derive(Clone)]
struct Candidate {
    desc: String,
    blocks: Vec<(Pos, Block)>,
}

fn check_machine(sim: &mut Sim, blocks: &[(Pos, Block)], limit: usize) -> Option<(Fate, Fate)> {
    let m_west = Machine {
        blocks: blocks.to_vec(),
        start: vec![Trigger::Extend([3, 1, 1])],
        later: vec![],
    };
    let fw = fate(sim, &m_west, limit, 140, 2);
    let ok_w = matches!(fw, Fate::Flies { period: 7, by: [-1, 0, 0], .. });
    if !ok_w {
        return None;
    }
    let m_east = Machine {
        blocks: blocks.to_vec(),
        start: vec![Trigger::Extend([3, 0, 1])],
        later: vec![],
    };
    let fe = fate(sim, &m_east, limit, 140, 2);
    let ok_e = matches!(fe, Fate::Flies { period: 6, by: [1, 0, 0], .. });
    if !ok_e {
        return None;
    }
    // Verify no blocks were lost in either direction (run 40 ticks and count blocks)
    for m in [&m_west, &m_east] {
        sim.start(m, limit).ok()?;
        for _ in 0..42 {
            sim.tick().ok()?;
        }
        let cells = sim.cells();
        if cells.len() != blocks.len() {
            return None;
        }
    }
    Some((fw, fe))
}

fn main() {
    let (west_mod, mid_core) = load_fm1756_rotated_base();
    println!("West module: {} blocks, Mid core: {} blocks", west_mod.len(), mid_core.len());

    let trapdoor = Block::Other(13 | (WEST as u32) << 5); // iron_trapdoor facing=west half=bottom open=0 powered=0
    let noteblock = Block::Other(8); // note_block

    let mut candidates: Vec<Candidate> = Vec::new();

    // Generate clean architectural variants of (Middle extras, East functional blocks)
    // Variant family 1:
    // Middle has (4,1,0)=sandstone, (4,2,0)=OU, (4,3,0)=trapdoor, (3,3,0)=S
    // Plus 6gt trigger glass block for East's observer!
    // Try DIFFERENT East 6gt observer positions:
    //   ObsA: (4,1,2)=sandstone + (4,2,2)=OU watching (4,3,2) -> Middle glass at (3,3,2) via (3,3,1)S
    //   ObsB: (4,1,2)=observer facing=south watching (4,1,3) -> Middle glass at (3,1,3) via various 2-block bridges? (Wait: mid_core=6 + 4 = 10 -> +2 blocks left!)
    //   ObsC: (4,1,2)=sandstone + (4,0,2)=OD watching (4,-1,2) -> Middle glass at (3,-1,2) via (3,-1,0)S,(3,-1,1)S? (mid_core=6+4=10, +3=13 too big unless trapdoor uses fewer blocks)
    //   ObsD: (4,1,2)=observer facing=south watching (4,1,3), and Middle shifts trapdoor down to y=2 (9 blocks!) so Middle has 3 free blocks to reach (3,1,3)!
    //   ObsE: (4,2,1)=observer facing=up watching (4,3,1) -> Middle glass at (3,3,1) (ONLY 11 blocks on Middle, and ONLY 1 block on East!)

    // Wait: let's also try ALL valid R positions around (4,3,0) trapdoor (shifted +1 in x for rest):
    // Trapdoor at (4,3,0) -> neighbors at t=4 are (5,3,0), (4,4,0), (4,3,-1), (4,3,1)
    // So at rest (shifted +1 in x), R can be at:
    //   (6,3,0), (5,4,0), (5,3,-1), (5,3,1)
    // AND ALSO try trapdoor at (4,2,0) (with (4,1,0)=OU, (4,0,0)=sandstone, pusher at (5,-1,0)PW, updater at (6,0,0)PD)!
    //   Then Middle has ONLY 9 blocks before the trigger glass!!
    //   Trapdoor at (4,2,0) -> at rest R can be at: (6,2,0), (5,3,0), (5,2,-1), (5,2,1)!

    struct Arch {
        name: String,
        mid_extra: Vec<(Pos, Block)>,
        east_fixed: Vec<(Pos, Block)>, // non-slime fixed blocks on East
        east_must_slime: Vec<Pos>,
        east_max_total: usize, // 11 or 12
    }

    let mut archs: Vec<Arch> = Vec::new();

    // --- Family A: Middle (4,1,0)=# (or nb), (4,2,0)=OU, (4,3,0)=trapdoor, (3,3,0)=S, (3,3,1)=S, (3,3,2)=G (12 blocks) ---
    // East has (4,1,2)=#, (4,2,2)=OU, (5,0,0)=PW, updater at (6,1,0) with face in [DOWN, EAST, SOUTH, NORTH], R at [5,4,0] / [5,3,-1] / [5,3,1] / [6,3,0]
    let mid_a = vec![
        ([4, 1, 0], Block::Sandstone),
        ([4, 2, 0], Block::Observer { looks: UP, powered: false }),
        ([4, 3, 0], trapdoor),
        ([3, 3, 0], Block::Slime),
        ([3, 3, 1], Block::Slime),
        ([3, 3, 2], Block::Glass),
    ];
    for &(r_pos, r_name) in &[([5, 4, 0], "R540"), ([5, 3, -1], "R53m1"), ([5, 3, 1], "R531"), ([6, 3, 0], "R630")] {
        for &(upd_pos, upd_face, u_name) in &[
            ([6, 1, 0], DOWN, "U610D"),
            ([5, 0, -1], SOUTH, "U50m1S"),
            ([5, 1, -1], DOWN, "U51m1D"),
        ] {
            archs.push(Arch {
                name: format!("FamA_{r_name}_{u_name}"),
                mid_extra: mid_a.clone(),
                east_fixed: vec![
                    ([4, 1, 2], Block::Sandstone),
                    ([4, 2, 2], Block::Observer { looks: UP, powered: false }),
                    ([5, 0, 0], Block::Piston { sticky: false, face: WEST, extended: false }),
                    (upd_pos, Block::Piston { sticky: false, face: upd_face, extended: false }),
                    (r_pos, Block::Redstone),
                ],
                east_must_slime: vec![[5, 1, 1]],
                east_max_total: 12,
            });
        }
    }

    // --- Family B: Middle shifted DOWN by 1 (only 9 blocks core!):
    // (4,0,0)=sandstone, (4,1,0)=OU, (4,2,0)=trapdoor  (NO (3,3,0)S needed because (3,2,0)S already glues (4,2,0)!)
    // Now Middle has 3 FREE blocks to reach East's 6gt observer!
    // Subfamily B1: East has SINGLE observer (4,1,2) facing=SOUTH (watches (4,1,3)), Middle reaches (3,1,3) via (3,2,1)S,(3,2,2)S,(3,2,3)G? No, (3,1,3) needs (3,0,2)?
    //   Wait: from (3,0,0)S: (3,-1,0)S -> no; from (3,2,0)S: (3,2,1)S -> (3,2,2)S -> (3,1,2)? No, (3,1,3) is distance 3 from (3,2,0) ONLY if going through (3,1,1) which is SPE!
    // Subfamily B2: East has (4,1,2)=# + (4,2,2)=OU watching (4,3,2), Middle reaches (3,3,2) via (3,3,0)S, (3,3,1)S, (3,3,2)G (total 12 blocks!)
    //   AND because trapdoor is at (4,2,0), R is at y=2 or y=3 (MUCH CLOSER to (5,1,1)!!)!
    let mid_b2 = vec![
        ([4, 0, 0], Block::Sandstone),
        ([4, 1, 0], Block::Observer { looks: UP, powered: false }),
        ([4, 2, 0], trapdoor),
        ([3, 3, 0], Block::Slime),
        ([3, 3, 1], Block::Slime),
        ([3, 3, 2], Block::Glass),
    ];
    for &(r_pos, r_name) in &[([5, 3, 0], "R530"), ([5, 2, -1], "R52m1"), ([5, 2, 1], "R521"), ([6, 2, 0], "R620")] {
        for &(upd_pos, upd_face, u_name) in &[
            ([6, 0, 0], DOWN, "U600D"),
            ([5, 0, -1], DOWN, "U50m1D"),
        ] {
            archs.push(Arch {
                name: format!("FamB2_{r_name}_{u_name}"),
                mid_extra: mid_b2.clone(),
                east_fixed: vec![
                    ([4, 1, 2], Block::Sandstone),
                    ([4, 2, 2], Block::Observer { looks: UP, powered: false }),
                    ([5, -1, 0], Block::Piston { sticky: false, face: WEST, extended: false }),
                    (upd_pos, Block::Piston { sticky: false, face: upd_face, extended: false }),
                    (r_pos, Block::Redstone),
                ],
                east_must_slime: vec![[5, 1, 1]],
                east_max_total: 12,
            });
        }
    }

    // --- Family B3: Middle shifted DOWN by 1 (9 blocks), PLUS (3,-1,0)S, (3,-1,1)S, (3,-1,2)G (12 blocks!)
    // East has (4,1,2)=# + (4,0,2)=OD watching (4,-1,2)!!
    // Now EVERYTHING on East is clustered around y=-1..2! Super compact!
    let mid_b3 = vec![
        ([4, 0, 0], Block::Sandstone),
        ([4, 1, 0], Block::Observer { looks: UP, powered: false }),
        ([4, 2, 0], trapdoor),
        ([3, -1, 0], Block::Slime),
        ([3, -1, 1], Block::Slime),
        ([3, -1, 2], Block::Glass),
    ];
    for &(r_pos, r_name) in &[([5, 3, 0], "R530"), ([5, 2, -1], "R52m1"), ([5, 2, 1], "R521"), ([6, 2, 0], "R620")] {
        archs.push(Arch {
            name: format!("FamB3_{r_name}"),
            mid_extra: mid_b3.clone(),
            east_fixed: vec![
                ([4, 1, 2], Block::Sandstone),
                ([4, 0, 2], Block::Observer { looks: DOWN, powered: false }),
                ([5, -1, 0], Block::Piston { sticky: false, face: WEST, extended: false }),
                ([6, 0, 0], Block::Piston { sticky: false, face: DOWN, extended: false }),
                (r_pos, Block::Redstone),
            ],
            east_must_slime: vec![[5, 1, 1]],
            east_max_total: 12,
        });
    }

    // --- Family C: Middle (4,1,0)=#, (4,2,0)=OU, (4,3,0)=trapdoor, (3,3,0)=S + (3,3,1)=G (11 blocks!)
    // East has SINGLE observer (4,2,1)=OU watching (4,3,1)! (NO (4,1,2)# or (4,2,2)OU -> SAVES 3 BLOCKS ON EAST!!)
    let mid_c = vec![
        ([4, 1, 0], Block::Sandstone),
        ([4, 2, 0], Block::Observer { looks: UP, powered: false }),
        ([4, 3, 0], trapdoor),
        ([3, 3, 0], Block::Slime),
        ([3, 3, 1], Block::Glass),
    ];
    for &(r_pos, r_name) in &[([5, 4, 0], "R540"), ([5, 3, -1], "R53m1"), ([6, 3, 0], "R630")] {
        archs.push(Arch {
            name: format!("FamC_{r_name}"),
            mid_extra: mid_c.clone(),
            east_fixed: vec![
                ([4, 2, 1], Block::Observer { looks: UP, powered: false }),
                ([5, 0, 0], Block::Piston { sticky: false, face: WEST, extended: false }),
                ([6, 1, 0], Block::Piston { sticky: false, face: DOWN, extended: false }),
                (r_pos, Block::Redstone),
            ],
            east_must_slime: vec![[5, 1, 1]],
            east_max_total: 12,
        });
    }

    // --- Family D: Middle uses (4,1,0)=note_block, (4,2,0)=sandstone, (4,3,0)=OU, (4,4,0)=trapdoor? Too big for Middle (13).
    // What about Family E: Middle (4,1,0)=# (or nb), (4,2,0)=OU facing NORTH (watches (4,2,-1) trapdoor)? No, OU must output DOWN!
    // What about Family F: Middle (4,1,0)=observer facing=SOUTH (watches (4,1,1)? No)!
    // What about Family G: East has (4,1,2)=observer facing=EAST? No, East is +x, we want output NORTH into (4,1,1) SPE -> facing=SOUTH!
    //   Wait: how can Middle reach (3,1,3) in 3 blocks from mid_b (9 blocks)?
    //   From (3,0,0)S -> (3,0,1) is SPW (not slime), so: (3,-1,0)S -> (3,-1,1)S -> (3,-1,2)S -> (3,-1,3)S (4 blocks).
    //   What about Middle having (4,1,0)=#, (4,2,0)=OU, (4,3,0)=trapdoor — NO, what about Middle having (4,1,2) watched by (4,0,2)OD:
    //   Already covered in FamB3!
    //   What about FamA with (4,1,2)=# + (4,0,2)=OD watching (4,-1,2) and Middle reaching (3,-1,2) via (3,0,0)S -> (3,-1,0)S -> (3,-1,1)S -> (3,-1,2)G (13 blocks, skip)
    //   WAIT! What about FamB2/B3 with Middle's (4,0,0) being note_block? Add note_block variant too!
    let mut mid_b2_nb = mid_b2.clone();
    mid_b2_nb[0].1 = noteblock;
    let mut mid_b3_nb = mid_b3.clone();
    mid_b3_nb[0].1 = noteblock;
    for (tag, mb) in [("FamB2nb", mid_b2_nb), ("FamB3nb", mid_b3_nb)] {
        for &(r_pos, r_name) in &[([5, 3, 0], "R530"), ([5, 2, -1], "R52m1"), ([5, 2, 1], "R521"), ([6, 2, 0], "R620")] {
            archs.push(Arch {
                name: format!("{tag}_{r_name}"),
                mid_extra: mb.clone(),
                east_fixed: vec![
                    ([4, 1, 2], Block::Sandstone),
                    ([4, if tag.contains("B2") { 2 } else { 0 }, 2], Block::Observer { looks: if tag.contains("B2") { UP } else { DOWN }, powered: false }),
                    ([5, -1, 0], Block::Piston { sticky: false, face: WEST, extended: false }),
                    ([6, 0, 0], Block::Piston { sticky: false, face: DOWN, extended: false }),
                    (r_pos, Block::Redstone),
                ],
                east_must_slime: vec![[5, 1, 1]],
                east_max_total: 12,
            });
        }
    }

    println!("Generating Steiner slime trees for {} architectures...", archs.len());

    for arch in &archs {
        let mut mid_all = mid_core.clone();
        mid_all.extend_from_slice(&arch.mid_extra);
        let mut fixed_map: HashMap<Pos, Block> = HashMap::new();
        for &(p, b) in west_mod.iter().chain(&mid_all).chain(&arch.east_fixed) {
            fixed_map.insert(p, b);
        }
        // Forbidden cells for East slime:
        // - any occupied cell
        // - any cell that would collide with Middle when East moves -1 in x (i.e. [x+1,y,z] where [x,y,z] is in mid_all)
        // - any cell that would collide with Middle when Middle moves +1 in x (same: [x+1,y,z])
        // - any cell adjacent to Middle's slime when East moves -1 or Middle moves +1 (wait: let's only forbid direct collisions + touching West/Mid at rest, and let jsim filter sticking!)
        let mut forbidden: HashSet<Pos> = fixed_map.keys().copied().collect();
        for &(p, _) in &mid_all {
            forbidden.insert([p[0] + 1, p[1], p[2]]); // collision on East -1 or Mid +1
        }
        // Also forbid x <= 4 for slime (except where needed), and keep piston fronts clear!
        // Specifically: [5,0,0] PW faces WEST into [4,0,0], [6,1,0] PD faces DOWN into [6,0,0] (and at t=4 into [5,0,0])
        for &(p, b) in &arch.east_fixed {
            if let Block::Piston { face, .. } = b {
                let s = jsim::STEP[face as usize];
                forbidden.insert([p[0] + s[0], p[1] + s[1], p[2] + s[2]]);
                // also at t=4 (shifted -1 in x):
                forbidden.insert([p[0] + s[0] + 1, p[1] + s[1], p[2] + s[2]]);
            }
        }
        // Allow must_slime
        for &ms in &arch.east_must_slime {
            forbidden.remove(&ms);
        }

        let terminals: Vec<Pos> = arch.east_fixed.iter().map(|&(p, _)| p).collect();
        let max_slime = arch.east_max_total.saturating_sub(terminals.len());
        let trees = find_slime_trees(
            &arch.east_must_slime,
            &terminals,
            &forbidden,
            ([4, 7], [-2, 5], [-2, 3]),
            max_slime,
            1500,
        );
        if !trees.is_empty() {
            println!("  {}: {} trees (max_slime={})", arch.name, trees.len(), max_slime);
        }
        for (ti, tree) in trees.into_iter().enumerate() {
            let mut blocks = west_mod.clone();
            blocks.extend_from_slice(&mid_all);
            blocks.extend_from_slice(&arch.east_fixed);
            for p in &tree {
                blocks.push((*p, Block::Slime));
            }
            candidates.push(Candidate {
                desc: format!("{}_t{}_e{}", arch.name, ti, terminals.len() + tree.len()),
                blocks,
            });
            // Also try honey_block variant for East slime? Only if slime didn't stick to Mid's slime!
            // Actually, let's include a honey_block copy for trees of size <= max_slime!
            let mut blocks_h = west_mod.clone();
            blocks_h.extend_from_slice(&mid_all);
            blocks_h.extend_from_slice(&arch.east_fixed);
            for p in &tree {
                blocks_h.push((*p, Block::Honey));
            }
            candidates.push(Candidate {
                desc: format!("{}_t{}_e{}_honey", arch.name, ti, terminals.len() + tree.len()),
                blocks: blocks_h,
            });
        }
    }

    println!("Total candidates to test at PL12 on 8 threads: {}", candidates.len());
    let cands = Arc::new(candidates);
    let idx = Arc::new(AtomicUsize::new(0));
    let found = Arc::new(AtomicBool::new(false));
    let found_count = Arc::new(AtomicUsize::new(0));

    let mut handles = Vec::new();
    for _ in 0..8 {
        let cands = Arc::clone(&cands);
        let idx = Arc::clone(&idx);
        let found = Arc::clone(&found);
        let found_count = Arc::clone(&found_count);
        handles.push(thread::spawn(move || {
            let mut sim = Sim::new();
            loop {
                let i = idx.fetch_add(1, Ordering::Relaxed);
                if i >= cands.len() {
                    break;
                }
                let c = &cands[i];
                if let Some((fw, fe)) = check_machine(&mut sim, &c.blocks, 12) {
                    let n = found_count.fetch_add(1, Ordering::SeqCst) + 1;
                    found.store(true, Ordering::SeqCst);
                    println!("!!! FOUND PL12 #{n}: {} ({} blocks) | W={:?} | E={:?}", c.desc, c.blocks.len(), fw, fe);
                    if n <= 10 {
                        let mw = Machine { blocks: c.blocks.clone(), start: vec![Trigger::Extend([3, 1, 1])], later: vec![] };
                        let me = Machine { blocks: c.blocks.clone(), start: vec![Trigger::Extend([3, 0, 1])], later: vec![] };
                        let _ = std::fs::write(format!("two_way_6_7/pl12_{n}_{}_west.txt", c.desc), mw.write());
                        let _ = std::fs::write(format!("two_way_6_7/pl12_{n}_{}_east.txt", c.desc), me.write());
                    }
                }
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("Done! Found {} PL12 solutions.", found_count.load(Ordering::SeqCst));
}
