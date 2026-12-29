//! The engine here against what fmdb saw in its own copy, for all known machines.
use jsim::Sim;
use slimestone_tools::catalog::{self, Seen};

#[test]
fn known_machines_fly_as_fmdb_saw() {
    let (mut sim, mut same, mut odd) = (Sim::new(), 0, vec![]);
    for known in catalog::all().unwrap() {
        // The largest machines take long.
        if !known.in26 || known.blocks > 1000 { continue; }
        match known.check(&mut sim, 12, 6000).unwrap() {
            Seen::Same { .. } | Seen::Other { .. } => same += 1,
            Seen::Blocks => {}
            Seen::Differs(_) => odd.push(known.title()),
        }
    }
    // FM-2001 rises 9 in 153 gt here (and in Core_slimestone's unchanged driver);
    // FM-863, FM-903, FM-1789, FM-1998 are newly runnable on Core_tnt (detector rails / walls / sand) and differ from fmdb.
    assert_eq!(odd, ["FM-863", "FM-903", "FM-1789", "FM-1998", "FM-2001"]);
    assert!(same >= 325, "{same}");
}

#[test]
fn a_timed_start_is_written_and_read() {
    let machine = catalog::find("FM-1974").unwrap().machine().unwrap();
    assert!(!machine.later.is_empty());
    assert_eq!(jsim::Machine::read(&machine.write(), "").unwrap(), machine);
}
