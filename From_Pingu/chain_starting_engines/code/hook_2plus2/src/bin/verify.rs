use hook_2plus2::*;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("Usage: verify PREFIX [TICKS] [PL_LO] [PL_HI]");
        return;
    }
    let prefix = &args[0];
    let ticks: i32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(900);
    let lo: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(14);
    let hi: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(26);
    let (ps, ks) = load_machine(prefix);
    println!("Verifying {prefix}: {} blocks, {} kicks, {ticks} gt, PL {lo}..={hi}", ps.len(), ks.len());
    let mut oks = Vec::new();
    for pl in lo..=hi {
        let (ok, ft, bad, mst, by_tag) = verify_full(&ps, &ks, pl, ticks);
        if ok {
            oks.push(pl);
            println!("  PL{pl:2}: OK {ticks}gt  max_st={mst}  by_tag(fe,fa,ch,re,ra)={by_tag:?}");
        } else {
            println!("  PL{pl:2}: FAIL @t={ft} bad={bad}  max_st={mst}  by_tag={by_tag:?}");
        }
    }
    println!("PASSING: {oks:?}");
}
