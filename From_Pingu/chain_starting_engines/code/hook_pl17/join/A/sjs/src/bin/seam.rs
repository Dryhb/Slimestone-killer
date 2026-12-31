use sj::{join::*, norm::*, *};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let limit: usize = a.first().map_or(12, |x| x.parse().unwrap());
    let names = ["0", "7", "9", "1", "2"]; let ch: Vec<Norm> = names.iter().map(|n| Norm::load(n)).collect(); let codes = codes();
    // Controls: A to the same A.
    let mut sim = Sim::new();
    let native = |c: &Norm| { let p = c.anchor.pos(c.side, 1); let q = c.anchor.pos(c.side, 0); [p[0] - q[0], p[1] - q[1], 0] };
    for i in 0..5 { for from_b in [0u8, 15, 5] { let j = Join { a: i, b: i, ob: 0, off: native(&ch[i]), from_b, k: 20, lo: 0, hi: 40, swap: false }; let c = cells(&ch, &j).expect("control"); let bl: Vec<_> = c.iter().map(|c| (c.at, c.block)).collect(); let o = orders(&ch[i])[0].clone(); let ks = kicks(&ch, &j, &c, &o, &o, 2);
        let (h, _) = run(&mut sim, codes, &bl, &ks, 12, 200); let t = table(&c, &h, 0, 40); println!("control {} from_b {from_b}: score {:?} moves at joint {:?}", names[i], score(&t, &j, 60, 3), (17..23).map(|l| t[l].len()).collect::<Vec<_>>()); if from_b == 0 { println!("   layer 30 {:?}\n   expect   {:?}", t[20], expected(20, 0, 120)); } } }
    if a.get(1).is_none() { return; }
    let pairs: Vec<(usize, usize, i32)> = (17..22).flat_map(|k| [(0, 3), (3, 0), (1, 3), (3, 1), (2, 3), (3, 2), (0, 4), (4, 0), (1, 4), (4, 1), (2, 4), (4, 2)].map(|(a, b)| (a, b, k))).collect();
    let next = std::sync::atomic::AtomicUsize::new(a.get(2).map_or(0, |x| x.parse().unwrap()));
    std::thread::scope(|s| { for _ in 0..6 { s.spawn(|| { let mut sim = Sim::new(); loop { let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if n >= pairs.len() { break; } let (x, y, k) = pairs[n];
        let (mut res, mut tried, mut runs) = (vec![], 0, 0);
        for ob in 0..2 { for dx in -3..=3 { for dy in -4..=4 { for dz in -2..=2 { for from_b in 0..16u8 {
            let j = Join { a: x, b: y, ob, off: [dx, dy, dz], from_b, k, lo: 0, hi: k + 17, swap: false }; let Some(c) = cells(&ch, &j) else { continue }; tried += 1; let bl: Vec<_> = c.iter().map(|c| (c.at, c.block)).collect();
            let mut best = (0, 0, 0, 0, 0);
            for mode in 0..3 { if best.0 == 0 || best.0 < best.1 { try_start(&mut sim, codes, &ch, &j, &c, &bl, limit, (0, 0, mode), &mut best); runs += 1; } }
            res.push((best, j));
        } } } } }
        res.sort_by_key(|r: &((usize, usize, usize, usize, usize), Join)| std::cmp::Reverse(r.0 .0));
        for r in res.iter_mut().take(300) { let c = cells(&ch, &r.1).unwrap(); let bl: Vec<_> = c.iter().map(|c| (c.at, c.block)).collect(); for ia in 0..orders(&ch[x]).len() { for ib in 0..orders(&ch[y]).len() { for mode in 0..3 { if r.0 .0 < r.0 .1 { runs += 1; try_start(&mut sim, codes, &ch, &r.1, &c, &bl, limit, (ia, ib, mode), &mut r.0); } } } } }
        res.sort_by_key(|r| std::cmp::Reverse(r.0 .0));
        let full = res.iter().filter(|r| r.0 .0 == r.0 .1).count();
        let mut out = format!("{} -> {} k {k}: {tried} places, {runs} runs, full {full}\n", names[x], names[y]); for r in res.iter().take(6.max(full.min(12))) { out += &format!("   {:?} ob {} off {:?} from_b {:04b} (bits U2 U1 P2 P1)\n", r.0, r.1.ob, r.1.off, r.1.from_b); } print!("{out}");
    } }); } });
}

#[allow(clippy::too_many_arguments)]
fn try_start(sim: &mut Sim, codes: [u8; 2], ch: &[Norm], j: &Join, c: &[Cellx], bl: &[(Pos, Block)], limit: usize, (ia, ib, mode): (usize, usize, usize), best: &mut (usize, usize, usize, usize, usize)) {
    let ks = kicks(ch, j, c, &orders(&ch[j.a])[ia], &orders(&ch[j.b])[ib], mode); let (h, _) = run(sim, codes, bl, &ks, limit, 45 + 3 * (j.k - 17)); let t = table(c, &h, 0, j.hi); let sc = score(&t, j, 36 + 3 * (j.k - 17), 2); if sc.0 > best.0 || best.1 == 0 { *best = (sc.0, sc.1, ia, ib, mode); }
}
