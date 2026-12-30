use sj::{edit::*, norm::*, *};
fn main() { let ch = vec![Norm::load("1"), Norm::load("0")]; let j = parse("1 | -2 0 0 | g-2,0,0 g-2,1,0 g-2,2,0 g-2,3,0 r-2,2,-1 f-2,-1,0 g-1,0,-1 g-2,0,-1 g-2,1,-1 | s0,0,0 s0,0,0 p0,0,0 s0,0,1 | s0,0,0 s-1,0,0 s0,0,0 s0,0,0 | 0 2 0"); let codes = codes(); let mut sim = Sim::new();
 let t = std::time::Instant::now(); let mut c = build(&ch[0], &ch[1], &j, 17, 1, 27).unwrap(); for _ in 0..1000 { c = build(&ch[0], &ch[1], &j, 17, 1, 27).unwrap(); } println!("build {:?}", t.elapsed() / 1000);
 let bl: Vec<_> = c.iter().map(|c| (c.at, c.block)).collect(); let t = std::time::Instant::now(); for _ in 0..200 { let _ = run(&mut sim, codes, &bl, &[], 12, 0); } println!("start {:?}", t.elapsed() / 200);
 for n in [1, 4, 10, 40] { let t = std::time::Instant::now(); for _ in 0..200 { play(&mut sim, codes, &ch, &j, &c, 17, 1, 27, 12, n); } println!("{n} ticks {:?}", t.elapsed() / 200); } }
