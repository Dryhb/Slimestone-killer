use jsim::{fate, Block, Fate, Machine, Pos, Sim, Trigger, DOWN, EAST, NORTH, SOUTH, UP, WEST};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicUsize, Ordering};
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

fn load_fm1760_rotated() -> (Vec<(Pos, Block)>, Vec<(Pos, Block)>) {
    // Load FM-1760.1.txt and rotate (x,y,z) -> (z,y,x)
    // West module: x <= 2 except [2,2,1]R (which is Middle's R!)
    // Middle core: x == 3 plus [2,2,1]R (excluding [4,1,0]R which we replace!)
    // East module: x >= 4 (excluding [4,1,0]R) — we build East from scratch!
    let m = Machine::load("catalog/machines/FM-1760.1.txt").unwrap();
    let mut west = vec![];
    let mut mid = vec![];
    for (p, b) in m.blocks {
        let rp = [p[2], p[1], p[0]];
        let rb = rot_block(b);
        if rp == [4, 1, 0] || rp[0] >= 5 || rp == [4, 2, 3] {
            continue; // old East module + old (4,1,0) R
        }
        if rp[0] <= 2 && rp != [2, 2, 1] {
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
    let in_bounds = |p: Pos| {
        p[0] >= bounds.0[0] && p[0] <= bounds.0[1]
            && p[1] >= bounds.1[0] && p[1] <= bounds.1[1]
            && p[2] >= bounds.2[0] && p[2] <= bounds.2[1]
    };

    let mut start: Vec<Pos> = must_slime.to_vec();
    start.sort_unstable();
    seen.insert(start.clone());
    let mut q: VecDeque<Vec<Pos>> = VecDeque::new();
    q.push_back(start);

    while let Some(cur) = q.pop_front() {
        if results.len() >= max_results {
            break;
        }
        let cur_set: HashSet<Pos> = cur.iter().copied().collect();
        let mut uncovered: Vec<Pos> = Vec::new();
        for &t in terminals {
            if !neighbors(t).iter().any(|n| cur_set.contains(n)) {
                uncovered.push(t);
            }
        }
        if uncovered.is_empty() {
            // Check connected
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
        let target = *uncovered
            .iter()
            .max_by_key(|&&t| cur.iter().map(|&c| manhattan(c, t)).min().unwrap_or(99))
            .unwrap();
        let cur_dist = cur.iter().map(|&c| manhattan(c, target)).min().unwrap_or(99);

        let mut cands: HashSet<Pos> = HashSet::new();
        for &c in &cur {
            for n in neighbors(c) {
                if !cur_set.contains(&n) && !forbidden.contains(&n) && in_bounds(n) {
                    let nd = manhattan(n, target);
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
    results
}

fn check_machine(
    sim: &mut Sim,
    blocks: &[(Pos, Block)],
    trig_west: Pos,
    trig_east: Pos,
    limit: usize,
) -> Option<(Fate, Fate)> {
    let m_west = Machine {
        blocks: blocks.to_vec(),
        start: vec![Trigger::Extend(trig_west)],
        later: vec![],
    };
    let fw = fate(sim, &m_west, limit, 140, 2);
    if !matches!(fw, Fate::Flies { period: 7, by: [-1, 0, 0], .. }) {
        return None;
    }
    let m_east = Machine {
        blocks: blocks.to_vec(),
        start: vec![Trigger::Extend(trig_east)],
        later: vec![],
    };
    let fe = fate(sim, &m_east, limit, 140, 2);
    if !matches!(fe, Fate::Flies { period: 6, by: [1, 0, 0], .. }) {
        return None;
    }
    // Verify no blocks dropped
    for m in [&m_west, &m_east] {
        sim.start(m, limit).ok()?;
        for _ in 0..42 {
            sim.tick().ok()?;
        }
        if sim.cells().len() != blocks.len() {
            return None;
        }
    }
    Some((fw, fe))
}

#[derive(Clone)]
struct Candidate {
    desc: String,
    blocks: Vec<(Pos, Block)>,
    trig_west: Pos,
    trig_east: Pos,
}

fn main() {
    let (west_1760, mid_1760) = load_fm1760_rotated();
    println!("FM-1760 rotated: West={} blocks, Mid core={} blocks", west_1760.len(), mid_1760.len());
    for (p, b) in &mid_1760 {
        println!("  mid {:?} {:?}", p, b);
    }

    let trapdoor = Block::Other(13 | (WEST as u32) << 5);
    let mut candidates: Vec<Candidate> = Vec::new();

    // In FM-1760 rotated:
    // Middle core (7 blocks):
    //   [3,1,0]S, [3,1,1]S, [3,1,2]SPW, [2,2,1]R, [3,2,1]S, [3,2,2]SPE, [3,3,1]S
    // Triggers: West = [3,2,2] (SPE), East = [3,1,2] (SPW)
    // East anchor: [5,2,2]S (pulled by [3,2,2]SPE)
    //
    // East's 7gt West-pusher: [5,1,1]PW (lands at [4,1,1] pushing [3,1,1]S!)
    // Middle's 7gt relay powering [4,1,1]PW:
    //   Option M1: [4,1,0]=sandstone (glued to [3,1,0]S!), [4,2,0]=OU (glued via [3,2,0]S!), [4,3,0]=trapdoor (glued via [3,3,0]S? Or [4,2,0] watches [4,3,0] glued to [3,3,0]S)
    //     Wait: [4,1,0] is N of [4,1,1]PW -> neighbors of [4,1,0] in W,E,D,U,N,S order:
    //       E=[5,1,0] (2nd!), D=[4,0,0] (3rd!), S=[4,1,1] (6th!)
    //     So updater can be:
    //       - [5,0,0] facing=SOUTH (lands at [4,0,0]=D, head in [4,0,1] below [4,1,1]PW!)
    //       - [6,1,0] facing=SOUTH (lands at [5,1,0]=E, head in [5,1,1] east of [4,1,1]PW!)
    //   Option M2: [4,2,0]=sandstone? No, [4,1,0] is already next to [3,1,0]S (0 glue needed!)
    //   Option M3: [4,1,0]=sandstone, [4,0,0]=OD (observer facing=DOWN, outputs UP into [4,1,0]#!!), [4,-1,0]=trapdoor!
    //     Wait: then Middle's trapdoor is at [4,-1,0] (glued via [3,0,0]S, [3,-1,0]S -> 12 blocks? Wait: 7 + 5 = 12!)
    //   Option M4: [4,1,0]=sandstone, [4,1,-1]=ON (observer facing=NORTH, outputs SOUTH into [4,1,0]#!!), [4,1,-2]=trapdoor!
    //   Option M5: Put Middle's sandstone at [4,2,1]? No, [4,2,1] is ABOVE [4,1,1]PW!
    //     WAIT A SECOND! Check [4,2,1] = sandstone!!
    //       - Glued directly to [3,2,1]S (ALREADY ON MIDDLE!! 0 glue!!)
    //       - [4,3,1] = OU (glued directly to [3,3,1]S — ALREADY ON MIDDLE!! 0 glue!!)
    //       - [4,4,1] = trapdoor (needs ONLY [3,4,1]S -> Middle is ONLY 7 + 4 = 11 blocks, OR if [4,2,1] is powered by [4,2,0]ON watching [4,2,-1]trapdoor?!)
    //       - WAIT: check if [4,2,1]# touches [5,2,2]S in East mode!
    //         At t=5 East mode, [4,2,1] moves to [5,2,1] — adjacent to [5,2,2]S! (Only +1 if East <= 11!)
    //       - Check neighbors of [4,2,1]#: E=[5,2,1], D=[4,1,1]PW!!
    //
    // AND East's 6gt observer powering [4,2,2]SPE & [4,1,2]SPW:
    //   Obs1: [4,2,3]=sandstone + [4,3,3]=OU watching [4,4,3] -> Middle needs glass at [3,4,3]? Too far from [3,3,1]S!
    //   Obs2: [4,2,3]=sandstone + [4,1,3]=OD watching [4,0,3] -> Middle needs glass at [3,0,3]?
    //   Obs3: [4,2,3]=observer facing=SOUTH (watches [4,2,4], outputs NORTH directly into [4,2,2]SPE & Under [4,1,2]SPW!) -> ONLY 1 BLOCK ON EAST!!
    //   Obs4: [4,3,2]=observer facing=UP (watches [4,4,2], outputs DOWN directly into [4,2,2]SPE & Under [4,1,2]SPW!) -> ONLY 1 BLOCK ON EAST!!
    //     Middle reaches [3,4,2]G via [3,4,1]S -> [3,4,2]G (ONLY +2 BLOCKS FROM [3,3,1]S!!)
    //     Wait: in FM-1760, [4,3,2]OU moves to [3,3,2]OU in West mode — does [3,3,2] touch [3,3,1]S? YES, unless [3,3,1] is glass/sandstone? No, [3,3,1]S is pushed by West's [1,3,1]PS!
    //   Obs5: [4,2,3]=sandstone + [4,3,3]=OU? Wait: what about [4,3,3]=observer facing=WEST? No, must output into [4,2,3] or [4,2,2]!
    //   Obs6: [4,2,3]=observer facing=EAST? No, outputs WEST into [3,2,3]!
    //   Obs7: [4,2,3]=sandstone + [4,2,4]=observer facing=SOUTH? No, [4,2,3] is already observer facing=SOUTH!
    //   Obs8: [4,2,3]=sandstone + [5,2,3]=observer facing=EAST (watches [6,2,3]? No!)
    //   Obs9: [4,2,3]=sandstone + [4,3,3]=OU watching [4,4,3], OR [4,3,3] watching [4,3,2] (facing=NORTH -> outputs SOUTH, no)!
    //   Obs10: [4,3,2]=sandstone + [4,4,2]=OU (watches [4,5,2])?
    //   Obs11: [4,2,3]=sandstone + [4,3,3]=OU (watches [4,4,3]), Middle reaches [3,3,3]? Wait: [4,3,3]OU watches [4,4,3], so Middle needs [3,4,3]G!
    //     Wait: from [3,3,1]S: [3,3,2]S -> [3,3,3]S -> [3,4,3]G (3 blocks! If Middle relay is 3 blocks, 7+3+3=13 -> 1 over, UNLESS relay is 2 blocks!).
    //   WAIT A SECOND!! Check Obs12:
    //     [4,2,3] = sandstone, [4,2,2] is SPE!
    //     What is BELOW [4,2,3]? [4,1,3]!
    //     If [4,1,3] = observer facing=DOWN (outputs UP into [4,2,3] sandstone!), it watches [4,0,3]!
    //     How far is [3,0,3] from [3,1,1]S? [3,0,1]S -> [3,0,2]S -> [3,0,3]G (3 blocks!).
    //   WAIT A SECOND!! Check Obs13 (GENIUS!!):
    //     Put [4,2,3] = observer facing=SOUTH (outputs NORTH directly into [4,2,2]SPE & Under [4,1,2]SPW)!
    //     What does it watch? [4,2,4]!
    //     Wait: how far is [3,2,4] from [3,3,1]S? 4 blocks (too far).
    //     HOW ABOUT [4,1,2] = SPW, [4,2,2] = SPE -> Put [4,3,2] = observer facing=UP (watches [4,4,2]), AND change Middle's [3,3,1]S to [3,3,1]S + [3,4,1]S + [3,4,2]G, AND test with HONEY on East so [5,3,2]H doesn't stick to [3,3,1]S?!
    //     Wait: honey doesn't stick to SLIME, and [4,3,2]OU moving to [3,3,2] DOES stick to [3,3,1]S (because [3,3,1] is slime, and slime sticks to observer!).
    //     SO CHANGE [3,3,1] FROM SLIME TO HONEY? No, honey sticks to observer too!
    //     CHANGE [3,3,1] FROM SLIME TO SANDSTONE? Wait: in FM-1760, [3,3,1]S is pushed by West's [2,3,1]PS, and [3,2,1] is ALREADY SLIME!
    //     WAIT A SECOND!! In FM-1760, [3,3,1] is pushed by [2,3,1]PS -> if [3,3,1] is sandstone, [2,3,1]PS ONLY pushes [3,3,1], NOT [3,2,1]S!

    // Let's test ALL clean (Mid, East) architectures on FM-1760 (both 11-block and 12-block Middle & East)!
    struct Arch {
        name: String,
        mid_extra: Vec<(Pos, Block)>,
        east_fixed: Vec<(Pos, Block)>,
        east_must_slime: Vec<Pos>,
        east_max_total: usize,
    }
    let mut archs: Vec<Arch> = Vec::new();

    // First, check Middle relay options around [4,1,0]:
    // M_low: [4,1,0]=#, [4,2,0]=OU, [4,3,0]=trapdoor, [3,2,0]=S, [3,3,0]=S (5 blocks -> Mid = 7+5 = 12!)
    //   Wait: if Mid = 12 already, we have 0 blocks left for East's 6gt trigger block UNLESS one of Middle's EXISTING blocks triggers East's 6gt observer!!
    //   HOLD EVERYTHING!! READ THAT AGAIN!!
    //   WHAT EXISTING BLOCKS OF MIDDLE MOVE AT t=5 (EAST MODE) THAT EAST'S OBSERVER COULD WATCH WITH *ZERO* EXTRA BLOCKS ON MIDDLE?!
    //   Look at Middle's 7 EXISTING blocks (at x=3 -> move to x=4 at t=5!!):
    //     [3,1,0]S -> [4,1,0]
    //     [3,1,1]S -> [4,1,1]
    //     [3,1,2]SPW -> [4,1,2]
    //     [3,2,1]S -> [4,2,1]
    //     [3,2,2]SPE -> [4,2,2]
    //     [3,3,1]S -> [4,3,1]  <--- AT t=5, [3,3,1]S MOVES INTO [4,3,1]!!
    //   AND LOOK AT [4,3,1]!!
    //     [4,3,2] is RIGHT NEXT TO [4,3,1]!!
    //     AN OBSERVER AT [4,3,2] FACING NORTH WATCHES [4,3,1]!! (Outputs SOUTH into [4,3,3]!)
    //     PUT [4,2,3] = sandstone? No, [4,3,3] is above [4,2,3]!
    //     WAIT: [4,3,2] facing NORTH outputs SOUTH into [4,3,3] -> [4,3,3] sandstone? Doesn't reach [4,2,2]!
    //   WHAT ABOUT [4,2,2]SPE ITSELF MOVING INTO [4,2,2] AT t=5?!
    //     Wait: at t=5, [3,2,2]SPE moves into [4,2,2]!!
    //     AN OBSERVER AT [4,2,3] FACING NORTH WATCHES [4,2,2] -> outputs SOUTH into [4,2,4]! Doesn't power [4,2,2]!
    //   WHAT ABOUT [3,3,1]S MOVING INTO [4,3,1] WATCHED BY [4,2,1]? No!
    //   WHAT ABOUT [4,3,1] WATCHED BY [5,3,1] FACING WEST -> outputs EAST!
    //   WHAT ABOUT [3,1,2]SPW MOVING INTO [4,1,2] WATCHED BY [4,0,2] FACING UP -> outputs DOWN!
    //   WHAT ABOUT [3,2,2]SPE MOVING INTO [4,2,2], AND WE ADD *ONE* GLASS BLOCK TO MIDDLE AT [3,3,2]G (ONLY +1 BLOCK!!)?!
    //     Check [3,3,2]G: directly glued to [3,3,1]S (ALREADY ON MIDDLE!!)!
    //     At t=5, [3,3,2]G moves into [4,3,2]!
    //     An observer at [4,3,3] facing NORTH watches [4,3,2]? Outputs SOUTH.
    //     An observer at [4,2,3] facing UP? Watches [4,3,3] -> needs [3,3,3]G (2 blocks).
    //     WAIT: WHAT IF [3,2,1]S -> [4,2,1] IS WATCHED, OR WE PUT [4,2,3]=sandstone + [4,3,3]=OU watching [4,4,3], AND WE SAVE 1 BLOCK ON MIDDLE'S 7gt RELAY?!
    //     HOW TO DO MIDDLE'S 7gt RELAY IN ONLY 3 OR 4 BLOCKS (INSTEAD OF 5)?!
    //       Look at Middle's existing [3,1,0]S, [3,2,1]S, [3,3,1]S!
    //       M_4a: [4,1,0]=#, [4,2,0]=OU, [4,3,0]=trapdoor, [3,3,0]=S (ONLY 4 BLOCKS!! Because [4,2,0]OU is ALREADY glued by [3,3,0]S? No, [4,2,0] is not adjacent to [3,3,0], it's adjacent to [3,2,1]? No! [4,2,0] IS adjacent to [4,1,0]? Not slime! [4,2,0] needs [3,2,0]S!)
    //       M_3a: PUT THE RELAY AT z=1!!
    //         [3,2,1]S and [3,3,1]S ARE ALREADY THERE!!
    //         [4,2,1] = sandstone (glued to [3,2,1]S -> 0 extra slime!)
    //         [4,3,1] = OU (glued to [3,3,1]S -> 0 extra slime!)
    //         [4,4,1] = trapdoor + [3,4,1]S -> ONLY 4 BLOCKS TOTAL (Middle = 7+4 = 11!)
    //       M_3b: PUT THE RELAY AT y=0,1,2 AT z=1?!
    //         Wait: [3,1,1]S, [3,2,1]S, [3,3,1]S ARE ALL ALREADY SLIME ON MIDDLE!!
    //         CHECK THIS!!
    //         [4,1,1] = sandstone (glued directly to [3,1,1]S -> 0 extra slime!!)
    //         [4,2,1] = OU (glued directly to [3,2,1]S -> 0 extra slime!!)
    //         [4,3,1] = trapdoor (glued directly to [3,3,1]S -> 0 extra slime!!)
    //         TOTAL EXTRA BLOCKS ON MIDDLE = ONLY *THREE* BLOCKS (7 + 3 = 10 BLOCKS!!)!!
    //         Wait: then where does East's West-pusher go?!
    //         At D = [4,0,1] (rest: [5,0,1]PW, pushes [3,0,1]S? Middle needs [3,0,1]S -> 11 blocks!), OR at S = [4,1,2] (no, [4,1,2] is SPW!), OR at N = [4,1,0] (rest: [5,1,0]PW, pushes [3,1,0]S — ALREADY ON MIDDLE!!)!
    //         WAIT A SECOND!! STOP EVERYTHING!!
    //         CHECK [4,1,1] = sandstone, [4,2,1] = OU, [4,3,1] = trapdoor!!
    //         Neighbors of [4,1,1]# in W,E,D,U,N,S order:
    //           W=[3,1,1]S (Middle)
    //           E=[5,1,1] (2nd! UPDATER at rest [6,1,1] -> lands at [5,1,1]!)
    //           D=[4,0,1] (3rd! UPDATER at rest [5,0,1] -> lands at [4,0,1]!)
    //           U=[4,2,1]OU
    //           N=[4,1,0] (5th! PUSHER at rest [5,1,0]PW -> lands at [4,1,0], pushes [3,1,0]S!!)
    //         ZERO EXTRA SLIME ON MIDDLE!! MIDDLE IS ONLY *10 BLOCKS*!!
    //         SO MIDDLE HAS *TWO* FREE BLOCKS TO REACH [3,3,2]S -> [3,3,3]G (OR [3,4,2]S -> [3,4,3]G? Wait: [3,3,1]S -> [3,3,2]S -> [3,3,3]G IS ONLY 2 BLOCKS -> MIDDLE = 12 BLOCKS!!)
    //         WAIT: [3,3,3]G moves to [4,3,3] -> watched by [4,2,3]OU? No, [4,2,3]OU outputs DOWN into [4,1,3]# -> doesn't reach [4,2,2]SPE!
    //         What about [4,1,3]sandstone? Powers [4,1,2]SPW directly, NOT [4,2,2]SPE!
    //         What about [4,3,3]OU watching [4,4,3] -> needs [3,4,3]G (3 blocks from [3,3,1]S: [3,4,1]S, [3,4,2]S, [3,4,3]G -> 10+3 = 13!).
    //         WAIT: WHAT ABOUT [4,2,3] = sandstone, [4,2,4] = observer? No!
    //         WHAT ABOUT [4,2,3] = observer facing=UP? Outputs DOWN!
    //         WHAT ABOUT [4,2,3] = sandstone, [4,3,3] = observer facing=SOUTH (watches [4,3,4], outputs NORTH into [4,3,2]?!)?
    //         WAIT A SECOND!! [4,3,2] IS RIGHT ABOVE [4,2,2]SPE!!
    //         NO!! [4,3,2] = sandstone, [4,3,3] = observer facing=SOUTH? No, [4,3,2] moves to [3,3,2] next to [3,3,1]S!
    //         WAIT: [4,2,3] = sandstone, [4,2,2] is SPE!
    //         What observers can output DIRECTLY into [4,2,3] sandstone (which powers [4,2,2]SPE and QC [4,1,2]SPW)?
    //           1. [4,3,3] facing UP (watches [4,4,3])
    //           2. [4,1,3] facing DOWN (watches [4,0,3]) -> Middle reaches [3,0,3]G from [3,1,0]S or [3,1,1]S!
    //              From [3,1,1]S -> [3,0,1]S -> [3,0,2]S -> [3,0,3]G = 3 blocks (13).
    //           3. [4,2,4] facing SOUTH (watches [4,2,5]) -> too far.
    //           4. [5,2,3] facing EAST (watches [6,2,3]) -> Middle can't reach x=5.
    //           5. [3,2,3] facing WEST (watches [2,2,3]) -> collides with Middle at x=3.
    //         AND WHAT OBSERVERS CAN OUTPUT DIRECTLY INTO [4,2,2]SPE (NO SANDSTONE NEEDED!!)?
    //           1. [4,2,3] facing SOUTH (watches [4,2,4]) -> Middle needs [3,2,4]G (from [3,2,1]S: [3,2,2] is SPE, so [3,3,1]S->[3,3,2]S->[3,3,3]S->[3,3,4]? 4 blocks).
    //           2. [4,3,2] facing UP (watches [4,4,2]) -> Middle needs [3,4,2]G (ONLY 2 BLOCKS FROM [3,3,1]S: [3,4,1]S, [3,4,2]G -> Middle = 10+2 = 12 BLOCKS!!)
    //              WAIT A SECOND!! Check if [4,3,2]OU sticks to [3,3,1]S in West mode!
    //              In West mode, East moves -1 -> [4,3,2]OU moves to [3,3,2]OU, right next to [3,3,1]S!
    //              Wait: when Middle moves -1 at t=6 in West mode, [3,3,1]S IS MOVED, so [3,3,1]S WOULD pull [3,3,2]OU!
    //              UNLESS [3,3,1] IS *NOT* SLIME (wait: earlier we saw [3,3,1] IS pushed by West's [2,3,1]PS -> wait, in FM-1760 [2,3,1]PS pushes [3,3,1]S, which pushes [3,2,1]S -> [3,3,1] MUST be slime? Let's check!)
    //              OR UNLESS [3,3,1]S IS REPLACED BY [3,3,1]S + ... wait, let's test [4,3,2]OU and ALSO test FM-1756!

    // Let's build architectures for BOTH FM-1760 AND FM-1756 (with shifted z=-1 or y=2)!

    // --- FM-1760 Family 1: Relay at z=1 ([4,1,1]#, [4,2,1]OU, [4,3,1]trapdoor) -> ONLY 10 blocks on Middle!! ---
    // Pusher at [5,1,0]PW (lands at [4,1,0]=N of [4,1,1]#, pushes [3,1,0]S!)
    // Updater at [5,0,1]PN (lands at [4,0,1]=D of [4,1,1]#, head into [4,0,0] below [4,1,0]PW!)
    //   OR [6,1,1]PN (lands at [5,1,1]=E of [4,1,1]#, head into [5,1,0] east of [4,1,0]PW!)
    //   Wait: [5,0,1]PN is at z=1, right next to [5,0,2]S!
    // 6gt East observer: [4,3,2]OU (watches [4,4,2]) with Middle [3,4,1]S, [3,4,2]G (12 blocks total on Middle!)
    //   AND ALSO try replacing [3,3,1]S with [3,3,1]S (let jsim check!)
    let mid_1760_z1_obs432 = vec![
        ([4, 1, 1], Block::Sandstone),
        ([4, 2, 1], Block::Observer { looks: UP, powered: false }),
        ([4, 3, 1], trapdoor),
        ([3, 4, 1], Block::Slime),
        ([3, 4, 2], Block::Glass),
    ];
    for &(r_pos, r_name) in &[([5, 4, 1], "R541"), ([5, 3, 0], "R530"), ([6, 3, 1], "R631"), ([5, 3, 2], "R532")] {
        for &(upd_pos, upd_face, u_name) in &[
            ([5, 0, 1], NORTH, "U501N"),
            ([6, 1, 1], NORTH, "U611N"),
            ([5, 0, 1], WEST, "U501W"),
        ] {
            archs.push(Arch {
                name: format!("1760_z1_432_{r_name}_{u_name}"),
                mid_extra: mid_1760_z1_obs432.clone(),
                east_fixed: vec![
                    ([4, 3, 2], Block::Observer { looks: UP, powered: false }),
                    ([5, 1, 0], Block::Piston { sticky: false, face: WEST, extended: false }),
                    (upd_pos, Block::Piston { sticky: false, face: upd_face, extended: false }),
                    (r_pos, Block::Redstone),
                ],
                east_must_slime: vec![[5, 2, 2]],
                east_max_total: 12,
            });
        }
    }

    // --- FM-1760 Family 2: Relay at z=1 ([4,1,1]#, [4,2,1]OU, [4,3,1]trapdoor) ---
    // What if Middle's [3,3,1]S is moved? No, what if East's 6gt observer is at [4,2,3]sandstone + [4,3,3]OU?
    // To fit Middle in 12 blocks with [3,4,3]G, Middle needs 10 blocks + 2 blocks — can we reach [3,4,3] in 2 blocks from [3,3,1]S? No (dist 3).
    // CAN WE REACH [4,4,3] WITH A *1-BLOCK* OBSERVER TRIGGER? No, [4,3,3]OU watches [4,4,3].
    // WAIT: WHAT ABOUT [4,1,3] = sandstone? No, [4,2,2]SPE needs power at [4,2,3] or [4,3,2]!
    // WHAT ABOUT [4,2,3] = observer facing=UP? Outputs DOWN into [4,1,3]!
    //   Wait: if [4,2,3] is OU, it outputs DOWN into [4,1,3] sandstone -> powers [4,1,2]SPW directly, NOT [4,2,2]SPE!
    //   Wait: does [4,2,2]SPE need to be powered, OR what if we swap SPW and SPE? (In FM-1760, SPE is y=2, SPW is y=1!)

    // --- FM-1760 Family 3: Relay at y=0,1,2, z=1: [4,0,1]#, [4,1,1]OU, [4,2,1]trapdoor? ---
    // Wait: [4,1,1]OU watches [4,2,1]trapdoor (glued to [3,2,1]S!), [4,1,1]OU glued to [3,1,1]S!, [4,0,1]# glued via [3,0,1]S -> 4 blocks (Mid=11)
    // Doesn't help reach [3,4,3].

    // --- FM-1760 Family 4: Relay at z=0 ([4,1,0]#, [4,2,0]OU, [4,3,0]trapdoor), Pusher at [5,1,1]PW! ---
    // WAIT A SECOND!! Check Middle's [3,3,1]S + [3,3,0]S + [3,2,0]S = 12 blocks!
    // Wait: in Family 4, can East's 6gt observer watch [4,3,1] (which is Middle's EXISTING [3,3,1]S moving into [4,3,1] at t=5!!)??
    // CHECK THIS!!
    // At t=5, Middle's [3,3,1]S moves into [4,3,1]!!
    // Put an observer on East at [4,4,1] facing DOWN? Outputs UP into [4,5,1].
    // Put an observer on East at [4,3,2] facing NORTH (watches [4,3,1]!!)? Outputs SOUTH into [4,3,3]!
    // Put an observer on East at [4,2,1] facing UP (watches [4,3,1]!!)? Outputs DOWN into [4,1,1] (which is PW!).
    // WAIT A SECOND!! What about Middle's [3,2,2]SPE moving into [4,2,2] at t=5?!
    //   Nothing can both watch [4,2,2] AND output into [4,2,2].
    // What about Middle's [3,1,2]SPW moving into [4,1,2] at t=5?!
    //   Observer at [4,1,3] facing NORTH watches [4,1,2], outputs SOUTH.
    // What about Middle's [3,2,1]S moving into [4,2,1] at t=5?!
    //   Observer at [4,2,2]? Occupied by SPE!

    // --- NOW CHECK FM-1756 ROTATED (OUR PROVEN proto22 PL14/15 BASE!!) ---
    // Remember WHY proto22 was PL14 (West) / PL15 (East):
    //   West = 10 blocks!
    //   Middle = 12 blocks!
    //   East = 14 blocks (and 15 in East mode because [4,1,0]# stuck to [5,1,1]S!)
    // WAIT A SECOND!!
    // In proto22, look at WHY East had 14 blocks:
    //   1. [5,1,1]S (anchor)
    //   2. [5,0,1]S + [5,0,0]PW (pusher: 2 blocks)
    //   3. [5,1,2]S + [4,1,2]# + [5,2,2]S + [4,2,2]OU (6gt observer: 4 blocks!)
    //   4. [6,1,1]S + [6,1,0]PD (updater: 2 blocks)
    //   5. [6,2,1]S + [6,3,1]S + [6,4,1]S + [5,4,1]S + [5,4,0]R (redstone block: 5 blocks!!)
    // TOTAL = 1 + 2 + 4 + 2 + 5 = 14 blocks!
    //
    // LOOK AT ITEM 5 (5 blocks!!) AND ITEM 3 (4 blocks!!):
    // What if in FM-1756 rotated, we test ALL placements of Middle's relay (e.g. [4,1,0]#, [4,2,0]OU, [4,3,0]trapdoor -> NO, what if [4,2,0] faces NORTH watching [4,2,-1]trapdoor? No, outputs SOUTH into [4,2,1]!)
    // WAIT A SECOND!!
    // WHAT IF [4,1,0] IS *NOT* POWERED FROM ABOVE BY [4,2,0]OU —
    // WHAT IF [4,1,0] IS POWERED FROM *NORTH* BY [4,1,-1] observer facing=NORTH (outputs SOUTH into [4,1,0] sandstone!!), WATCHING [4,1,-2] trapdoor? (Same block count, AND trapdoor is at y=1 -> R is at y=1, right next to [6,1,0]PD?! Wait: [6,1,-2]R is 2 blocks from [6,1,0]PD, SAME y=1 -> ZERO QC!!)
    // OH!!!! MY!!!! GOD!!!! STOP EVERYTHING!!!!
    // CHECK THAT!!
    // IF MIDDLE HAS:
    //   [4,1,0] = sandstone (glued to [3,1,0]S)
    //   [4,1,-1] = observer facing=NORTH (outputs SOUTH into [4,1,0]#!! Glued to [3,1,-1]S!)
    //   [4,1,-2] = iron_trapdoor (glued to [3,1,-2]S!)
    //   -> That's 5 blocks (Mid = 6 + 5 + 2? Wait: 6+5=11, only 1 left for G!)
    // WAIT: WHAT IF [4,1,0] = sandstone, [4,2,0] = OU, [4,3,0] = trapdoor, AND WE PUT EAST'S R AT [5,4,0] OR [5,3,-1] OR [6,3,0] WITH *HONEY* OR *SLIME*,
    // AND WE MOVE EAST'S UPDATER FROM [6,1,0]PD TO [5,0,-1] OR [5,1,-1] OR [6,0,0]?!
    // Wait: why did [6,3,0]R fail earlier in proto21?!
    // ONLY because [6,3,0]R was 2 blocks above [6,1,0]PD!!
    // WHAT IF EAST'S UPDATER IS AT [5,1,0] (no, collides with [4,1,0]) —
    // WHAT IF WE PUT MIDDLE'S [4,1,0] = sandstone, [4,2,0] = OU, [4,3,0] = trapdoor,
    // AND WE PUT EAST'S [6,1,0] UPDATER AT [5,0,0] = PW (pusher) AND [5,0,-1] = UPDATER?!
    // Wait: earlier we checked W,E,D,U,N,S: N is AFTER D, so [5,0,-1] would NOT fire before [4,0,0]!
    // WHAT ABOUT PUTTING EAST'S PUSHER AT [5,1,-1] (lands at [4,1,-1] = N of [4,1,0]# -> 5th in W,E,D,U,N,S!!)
    // AND EAST'S UPDATER AT [5,0,0] (lands at [4,0,0] = D of [4,1,0]# -> 3rd in W,E,D,U,N,S!!)?!
    // OH!! MY!! GOD!!
    // CHECK THAT!!
    //   - Updater at [5,0,0] facing=NORTH (lands at [4,0,0]=D [3rd!], head extends into [4,0,-1] directly BELOW [4,1,-1]PW!!)
    //   - Pusher at [5,1,-1] facing=WEST (lands at [4,1,-1]=N [5th!], pushes Middle's [3,1,-1]S!!)
    //   - AND NOW [6,1,0] IS EMPTY AIR!!
    //   - SO [6,3,0]R HAS *ZERO* QC ON ANY PISTON!!
    //   - AND [6,1,1]S IS NOT NEEDED!!
    //   - WAIT: let's also check Middle's [4,1,0]#, [4,2,0]OU, [4,3,0]trapdoor -> DOES [6,3,0]R (lands at [5,3,0]) QC-POWER [4,1,-1]PW? NO! [4,0,0]PN? NO!

    // Let's also check: in FM-1756 rotated, we can replace [4,1,2]# + [4,2,2]OU + [5,2,2]S (3 blocks) with [4,1,2] observer facing=SOUTH (1 block!!)
    // IF Middle can reach [3,1,3]G in <= 2 blocks? No, [3,1,3] is 3 blocks from [3,1,0]S or [3,2,0]S...
    // UNLESS we replace [3,1,0]S -> ... wait: Middle core is 6 blocks:
    //   [3,0,0]S, [3,1,0]S, [2,1,0]R, [3,0,1]SPW, [3,2,0]S, [3,1,1]SPE
    // Can Middle reach [3,1,3]G? [3,0,2]S? Not attached to [3,0,1]SPW!
    // Can Middle reach [3,2,3]? [3,2,1]S -> [3,2,2]S -> [3,2,3]S -> [3,1,3]G (4 blocks).

    // Let's test ALL FM-1760 architectures we just added first, PLUS FM-1756 with:
    //   1) [4,1,0]# + [4,2,0]OU + [4,3,0]trapdoor, pusher=[5,1,-1]PW, updater=[5,0,0]PN! (And Middle adds [3,1,-1]S? Wait: Middle has 12 blocks already, can we move [3,0,0]S? No, [3,0,1]SPW needs it!)
    //   2) FM-1760 with [4,2,0]=sandstone? Let's test FM-1760 with ALL combinations of relay + 6gt observer!

    // Also add FM-1760 Family 5:
    // In FM-1760 rotated, West's pusher is at [1,3,1]PS (pushes [3,3,1]S at [2,3,1]?).
    // Actually let's check FM-1760's exact West pusher! It's [1,3,1] -> rotated [1,3,1]PE! Pushes [3,3,1]S (after West moves +1 to [2,3,1]PE)!
    // What if in FM-1760 we use [4,1,1]#, [4,2,1]OU, [4,3,1]trapdoor (10 blocks on Middle!),
    // AND for East's 6gt observer we put [4,2,3]sandstone + [4,1,3]OD (watches [4,0,3]) -> Middle adds [3,0,1]S, [3,0,2]S, [3,0,3]G? (10+3=13 -> 1 over!)
    // Wait: WHAT IF [4,1,1]#, [4,2,1]OU, [4,3,1]trapdoor uses ONLY 10 blocks on Middle, AND East's 6gt observer is at [4,2,3]sandstone + [4,3,3]OU watching [4,4,3]? Still 3 blocks from [3,3,1]S ([3,4,1]S, [3,4,2]S, [3,4,3]G = 13).
    // WAIT A SECOND!! WHAT IF [4,3,3] IS *NOT* OU — WHAT IF [4,3,3] FACES *WEST*?!
    //   NO! Observer at [4,3,3] facing UP outputs DOWN into [4,2,3]#.
    //   CAN AN OBSERVER OUTPUT INTO [4,2,3]# FROM *NORTH* ([4,2,2] is SPE), *SOUTH* ([4,2,4]), *UP* ([4,3,3]), *DOWN* ([4,1,3]), *EAST* ([5,2,3]), *WEST* ([3,2,3])?
    //   Wait: [3,2,3] is at x=3! When East moves -1 in West mode, [3,2,3] moves to [2,2,3] (EMPTY AIR! West has [1,2,3]S, [2,2,3] is air!!).
    //   WAIT A SECOND!! STOP EVERYTHING!!
    //   LOOK AT [3, 2, 3] IN FM-1760 (ROTATED)!!
    //   At rest, West has blocks at x=0,1,2 (`z=0..3`):
    //     Let's check what West has at z=3! [1,1,3]S, [1,2,3]S, [1,3,3]S, [2,2,3]R!! (Oh, [2,2,3] is West's R!).
    //   What about [4, 2, 3] = observer facing=UP? No, outputs DOWN.
    //   What about [4, 1, 2] = SPW, [4, 2, 2] = SPE ->
    //     In FM-1760 rotated, West has [2,2,3]R (at z=3) and [2,2,1]R (Middle's R at z=1)!
    //     Wait: what about [4, 3, 2] = observer facing=UP (watches [4, 4, 2], Middle adds [3, 4, 1]S + [3, 4, 2]G = 12 blocks!!) — we ALREADY added that in `1760_z1_432`!
    //     Let's ALSO add a variant where [3, 3, 1]S is replaced by [3, 3, 1]Honey (wait: honey sticks to OU too) OR where [3, 3, 2] is NOT touched because we shift Middle's [3, 3, 1]S? No, [2,3,1]PE pushes [3,3,1]S!

    // --- ALSO ADD FM-1756 ROTATED WITH RELAY AT z=-1 / y=0..2 AND ALL UPDATER POSITIONS! ---
    // Wait: let's load FM-1756 rotated too and test [4,1,0]# with East's [5,1,1]S -> [5,1,1]S is at z=1!
    // In FM-1756 rotated (proto22!), East was 14 blocks ONLY because R=[5,4,0] needed 5 blocks!
    // What if in proto22 we put R at [5,3,-1] (NEEDS ONLY [6,1,0]PD -> no, from [5,0,0]PW? No, [5,1,1]S -> [5,1,0] is forbidden!)?
    // Wait: why did `FamA_R53m1_U610D` have 0 trees in `find_pl12`?!
    // BECAUSE `max_slime` was 7 (total 12), and connecting [5,1,1]S to [4,1,2]#, [4,2,2]OU, [5,0,0]PW, [6,1,0]PD, [5,3,-1]R needed 8 slime!
    // Let's check if ANY arch in `1760_z1_432` passes PL12 RIGHT NOW!

    for arch in &archs {
        let mut mid_all = mid_1760.clone();
        mid_all.extend_from_slice(&arch.mid_extra);
        let mut fixed_map: HashMap<Pos, Block> = HashMap::new();
        for &(p, b) in west_1760.iter().chain(&mid_all).chain(&arch.east_fixed) {
            fixed_map.insert(p, b);
        }
        let mut forbidden: HashSet<Pos> = fixed_map.keys().copied().collect();
        for &(p, _) in &mid_all {
            forbidden.insert([p[0] + 1, p[1], p[2]]);
        }
        for &(p, b) in &arch.east_fixed {
            if let Block::Piston { face, .. } = b {
                let s = jsim::STEP[face as usize];
                forbidden.insert([p[0] + s[0], p[1] + s[1], p[2] + s[2]]);
                forbidden.insert([p[0] + s[0] + 1, p[1] + s[1], p[2] + s[2]]);
            }
        }
        for &ms in &arch.east_must_slime {
            forbidden.remove(&ms);
        }

        let terminals: Vec<Pos> = arch.east_fixed.iter().map(|&(p, _)| p).collect();
        let max_slime = arch.east_max_total.saturating_sub(terminals.len());
        let trees = find_slime_trees(
            &arch.east_must_slime,
            &terminals,
            &forbidden,
            ([4, 7], [-1, 5], [-1, 4]),
            max_slime,
            800,
        );
        if !trees.is_empty() {
            println!("  {}: {} trees (max_slime={})", arch.name, trees.len(), max_slime);
        }
        for (ti, tree) in trees.into_iter().enumerate() {
            for &glue in &[Block::Slime, Block::Honey] {
                let mut blocks = west_1760.clone();
                blocks.extend_from_slice(&mid_all);
                blocks.extend_from_slice(&arch.east_fixed);
                for p in &tree {
                    blocks.push((*p, glue));
                }
                candidates.push(Candidate {
                    desc: format!(
                        "{}_t{}_e{}{}",
                        arch.name,
                        ti,
                        terminals.len() + tree.len(),
                        if glue == Block::Honey { "_H" } else { "" }
                    ),
                    blocks,
                    trig_west: [3, 2, 2],
                    trig_east: [3, 1, 2],
                });
            }
        }
    }

    println!("Testing {} FM-1760 candidates at PL12 on 8 threads...", candidates.len());
    let cands = Arc::new(candidates);
    let idx = Arc::new(AtomicUsize::new(0));
    let found_count = Arc::new(AtomicUsize::new(0));

    let mut handles = Vec::new();
    for _ in 0..8 {
        let cands = Arc::clone(&cands);
        let idx = Arc::clone(&idx);
        let found_count = Arc::clone(&found_count);
        handles.push(thread::spawn(move || {
            let mut sim = Sim::new();
            loop {
                let i = idx.fetch_add(1, Ordering::Relaxed);
                if i >= cands.len() {
                    break;
                }
                let c = &cands[i];
                if let Some((fw, fe)) = check_machine(&mut sim, &c.blocks, c.trig_west, c.trig_east, 12) {
                    let n = found_count.fetch_add(1, Ordering::SeqCst) + 1;
                    println!("!!! FOUND PL12 #{n}: {} ({} blocks) | W={:?} | E={:?}", c.desc, c.blocks.len(), fw, fe);
                    if n <= 10 {
                        let mw = Machine { blocks: c.blocks.clone(), start: vec![Trigger::Extend(c.trig_west)], later: vec![] };
                        let me = Machine { blocks: c.blocks.clone(), start: vec![Trigger::Extend(c.trig_east)], later: vec![] };
                        let _ = std::fs::write(format!("two_way_6_7/pl12_1760_{n}_{}_west.txt", c.desc), mw.write());
                        let _ = std::fs::write(format!("two_way_6_7/pl12_1760_{n}_{}_east.txt", c.desc), me.write());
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
