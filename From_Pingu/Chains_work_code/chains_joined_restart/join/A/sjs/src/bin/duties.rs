use sj::{csp::*, hyb::body, norm::*};
fn main() { for n in ["0", "7", "9", "1", "2"] { let c = Norm::load(n); let g = body(&c, false); let (f, b) = duties(&c); println!("== chain {n}: glue {g:?} redstone {:?}", body(&c, true));
    for (w, d) in [("front", &f), ("back", &b)] { println!("  {w}: moved at {:?}", d.face); for (n, v) in &d.touch { println!("     {n}: touches {:?}", v.iter().filter(|p| g.contains(p)).collect::<Vec<_>>()); } } } }
