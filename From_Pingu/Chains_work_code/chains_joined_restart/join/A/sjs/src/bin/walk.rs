//! walk A B SECONDS SEED [first joint file]: edits one joint until the layers around it move as in the pure chains.
use sj::{edit::*, hyb::{add, body}, join::*, norm::*, *};
struct R(u64); impl R { fn n(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as usize % n } fn f(&mut self) -> f64 { self.n(1 << 30) as f64 / (1u64 << 30) as f64 } }
const K: i32 = 17; const HI: i32 = 27; const LO: i32 = 1;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let ch = vec![Norm::load(&a[0]), Norm::load(&a[1])]; let secs: u64 = a[2].parse().unwrap(); let seed: u64 = a[3].parse().unwrap(); let codes = codes(); let t0 = std::time::Instant::now();
    let given: Vec<Joint> = a.get(4).map_or(vec![], |f| std::fs::read_to_string(f).unwrap().lines().filter(|l| l.contains('|')).map(|l| parse(l.split_once("J ").map_or(l, |x| x.1))).collect());
    std::thread::scope(|s| { for w in 0..2u64 { let (ch, given, a) = (&ch, &given, &a); s.spawn(move || {
        let mut r = R(0x9E37_79B9_7F4A_7C15 ^ (seed * 2 + w + 1).wrapping_mul(0xD134_2543_DE82_EF95)); let mut sim = Sim::new(); let mut top = 0; let (mut runs, mut walks) = (0u64, 0);
        let mut eval = |j: &Joint, runs: &mut u64| -> Option<(f64, usize, usize)> { *runs += 1; let (g, all) = judge(&mut sim, codes, ch, j, K, LO, HI, 36, 3)?; Some((g as f64, g, all)) };
        while t0.elapsed().as_secs() < secs { walks += 1;
            // A first joint: glue of A's body or of B's, B's redstone.
            let mut j; let mut now; loop {
                if !given.is_empty() { j = given[r.n(given.len())].clone(); } else {
                    let ob = r.n(2); let off = [r.n(5) as i32 - 2, r.n(9) as i32 - 4, r.n(3) as i32 - 1]; let to = |v: Vec<Pos>| v.into_iter().map(|p| add(orient(ob, p), off)).collect::<Vec<_>>();
                    let mut b: Vec<(Pos, u8)> = vec![]; let ga = body(&ch[0], false); let gb = to(body(&ch[1], false)); let red = to(body(&ch[1], true)); let which = r.n(3); if which != 1 { b.extend(ga.iter().map(|&p| (p, b'g'))); } if which != 0 { for &p in &gb { if !b.iter().any(|x| x.0 == p) { b.push((p, b'g')); } } } b.retain(|x| !red.contains(&x.0)); b.extend(red.iter().map(|&p| (p, b'r')));
                    if b[0].1 != b'g' { continue; }
                    j = Joint { ob, off, first: vec![], body: b, front: native_sticky(&ch[0]).map(|s| ([0; 3], s)), back: native_sticky(&ch[1]).map(|s| ([0; 3], s)), start: (0, 0, 2) }; }
                if let Some(v) = eval(&j, &mut runs) { now = v; break; } }
            let mut best = now; let steps = 1500;
            for i in 0..steps { let temp = 0.45 * (1.0 - i as f64 / steps as f64) + 0.12; let mut q = j.clone();
                for _ in 0..1 + r.n(3) { match r.n(18) {
                    0..=3 => { let x = r.n(q.body.len()); let p = jsim::step(q.body[x].0, r.n(6) as u8); if q.body.iter().any(|b| b.0 == p) { continue; } if q.body.len() < 11 { q.body.push((p, b"ggrf"[r.n(4)])); } }
                    4..=6 => { if q.body.len() > 4 { let x = r.n(q.body.len()); q.body.remove(x); } }
                    7 => { let x = r.n(q.body.len()); q.body[x].1 = b"grf"[r.n(3)]; }
                    8 => { let x = r.n(q.body.len()); let p = jsim::step(q.body[x].0, r.n(6) as u8); if !q.body.iter().any(|b| b.0 == p) { q.body[x].0 = p; } }
                    9 | 10 => { let x = r.n(4); let d = r.n(6) as u8; let m = r.n(2); let s = if m == 0 { &mut q.front } else { &mut q.back }; s[x].0 = jsim::step(s[x].0, d); }
                    11 => { let x = 2 + r.n(2); if r.n(2) == 0 { q.front[x].1 ^= true } else { q.back[x].1 ^= true } }
                    12 => { q.off = jsim::step(q.off, r.n(6) as u8); }
                    14 | 15 if !q.first.is_empty() => { let x = r.n(q.first.len()); let p = jsim::step(q.first[x].0, r.n(6) as u8); if q.first.iter().any(|b| b.0 == p) { if q.first.len() > 5 && x > 0 { q.first.remove(x); } } else if r.n(2) == 0 && x > 0 { q.first[x].0 = p; } else if q.first.len() < 10 { q.first.push((p, b"ggrf"[r.n(4)])); } }
                    16 if !q.first.is_empty() => { let x = r.n(q.first.len()); if x > 0 { if r.n(2) == 0 { q.first[x].1 = b"grf"[r.n(3)]; } else { q.first.remove(x); } } }
                    _ => { q.start = (r.n(orders(&ch[0]).len()), r.n(orders(&ch[1]).len()), r.n(3)); } } }
                if q == j || q.front.iter().chain(&q.back).any(|p| p.0.iter().map(|v| v.abs()).sum::<i32>() > 8) { continue; }
                // The first block of the body is glue and all of it hangs together by glue.
                let Some(g) = q.body.iter().position(|b| b.1 == b'g') else { continue }; q.body.swap(0, g);
                { let mut seen = vec![q.body[0].0]; let mut x = 0; while x < seen.len() { let p = seen[x]; x += 1; let glue = q.body.iter().any(|b| b.0 == p && b.1 == b'g'); if !glue { continue; } for d in 0..6 { let n = jsim::step(p, d); if !seen.contains(&n) && q.body.iter().any(|b| b.0 == n) { seen.push(n); } } } if seen.len() < q.body.len() { continue; } }
                let Some(v) = eval(&q, &mut runs) else { continue };
                if v.0 >= now.0 || r.f() < ((v.0 - now.0) / temp).exp() { j = q; now = v; }
                if now.1 > best.1 { best = now; if best.1 > top || best.1 == best.2 { top = top.max(best.1); println!("{} -> {} t{} {}/{} J {}", a[0], a[1], t0.elapsed().as_secs(), best.1, best.2, text(&j)); } }
                if now.1 == now.2 { break; } if t0.elapsed().as_secs() >= secs { break; }
            }
        }
        println!("worker {w}: {runs} runs, {walks} walks, best {top}");
    }); } });
}
