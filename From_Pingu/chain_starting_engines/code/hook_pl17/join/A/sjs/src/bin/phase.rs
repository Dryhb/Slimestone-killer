//! phase A B FILE: joints again at all five phases with all starts.
use sj::{edit::*, join::*, norm::*, *};
fn main() { let a: Vec<String> = std::env::args().skip(1).collect(); let ch = vec![Norm::load(&a[0]), Norm::load(&a[1])]; let mut sim = Sim::new(); let codes = codes(); let mut out = vec![];
    for l in std::fs::read_to_string(&a[2]).unwrap().lines().filter(|l| l.contains("J ")) { let base = parse(l.split_once("J ").unwrap().1); let mut best = (0f64, 0, 0, 0, base.clone()); let mut row = vec![];
        for k in 17..22 { let mut b = (0f64, 0, 0); for x in 0..orders(&ch[0]).len() { for y in 0..orders(&ch[1]).len() { for m in 0..3 { let mut j = base.clone(); j.start = (x, y, m); if let Some((s, all)) = judge(&mut sim, codes, &ch, &j, k, k - 16, k + 10, 3 * k - 15, 3) { let f = s as f64 / all as f64; if f > b.0 { b = (f, s, all); } if f > best.0 { best = (f, s, all, k, j); } } } } } row.push(format!("{}/{}", b.1, b.2)); }
        out.push((best, row)); }
    out.sort_by(|a, b| b.0 .0.total_cmp(&a.0 .0)); for (b, r) in out.iter().take(5) { println!("best {}/{} at k {} phases {} J {}", b.1, b.2, b.3, r.join(" "), text(&b.4)); } }
