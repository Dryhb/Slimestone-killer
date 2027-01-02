//! What every pass shares: the test that a machine moves B blocks in T gt, and the numbers by which it is judged.
use jsim::{fate, Fate, Machine, Sim};
pub mod ring;

/// The game's push limit.
pub const LIMIT: usize = 12;

/// How many blocks per cycle the targets have: set once at the start (--moves).
pub static MOVES: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(1);

pub fn moves() -> i32 {
    MOVES.load(std::sync::atomic::Ordering::Relaxed)
}

/// Does it fly straight and level at `moves()` blocks in `t` gt, at this push limit? The engine decides.
pub fn flies(sim: &mut Sim, machine: &Machine, t: i32, limit: usize) -> bool {
    match fate(sim, machine, limit, 20 * t + 1000, 3) {
        Fate::Flies { period, by, .. } => {
            let blocks = by[0].abs() + by[1].abs() + by[2].abs();
            by[1] == 0 && blocks > 0 && period * moves() == t * blocks
        }
        _ => false,
    }
}

/// The lowest push limit at which it still does, from `from` down.
pub fn lowest(sim: &mut Sim, machine: &Machine, t: i32, from: usize) -> usize {
    let mut limit = from;
    while limit > 1 && flies(sim, machine, t, limit - 1) {
        limit -= 1;
    }
    limit
}

/// The size of the box around the blocks at rest.
pub fn size(machine: &Machine) -> [i32; 3] {
    [0, 1, 2].map(|a| {
        let all = || machine.blocks.iter().map(|b| b.0[a]);
        all().max().unwrap_or(0) - all().min().unwrap_or(0) + 1
    })
}

/// Lower is better: blocks, then push limit, then the volume of the box.
pub fn rank(machine: &Machine, pl: usize) -> (usize, usize, i32) {
    let s = size(machine);
    (machine.blocks.len(), pl, s[0] * s[1] * s[2])
}
