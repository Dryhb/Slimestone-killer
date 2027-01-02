//! swap FILE : every honey block as honey, slime or glazed terracotta: which mixes still fly both ways at push limit 12, with the least honey.
use diagonal::*;
use jsim::{fate, Block, Fate, Machine, Pos, Sim, Trigger};
fn main() {
    let base = Machine::load(&std::env::args().nth(1).expect("a file")).unwrap();
    let honey: Vec<usize> = (0..base.blocks.len()).filter(|&i| base.blocks[i].1 == Block::Honey).collect();
    let other = [Block::Honey, Block::Slime, Block::Terracotta(2)];
    let mut sim = Sim::new();
    // Per number of honey blocks left: (mixes that fly both ways, mixes that fly one way only)
    let mut count = vec![(0, 0); honey.len() + 1];
    let mut shown = vec![false; honey.len() + 1];
    let turned: Vec<(String, Machine)> = orientations(&base).into_iter().filter(|o| o.0.ends_with("+y+x") || o.0.ends_with("+y+z") || o.0.ends_with("+y-x") || o.0.ends_with("+y-z")).collect();
    for mix in 0..3usize.pow(honey.len() as u32) {
        let (mut best, mut how) = (0, String::new());
        let kind = |k: usize| other[mix / 3usize.pow(k as u32) % 3];
        let left = (0..honey.len()).filter(|&k| kind(k) == Block::Honey).count();
        for (name, t) in &turned {
            let mut m = t.clone();
            for (k, &i) in honey.iter().enumerate() { m.blocks[i].1 = kind(k); }
            let mut ways: Vec<Pos> = vec![];
            for &(p, b) in &m.blocks {
                if !matches!(b, Block::Observer { .. }) { continue; }
                if let Fate::Flies { by, .. } = fate(&mut sim, &with(&m, &[(0, Trigger::Update(p))]), 12, 600, 20) { ways.push(by); }
            }
            let both = ways.iter().any(|a| ways.iter().any(|b| (0..3).all(|k| a[k] == -b[k] && a[k] != 0)));
            let score = if both { 2 } else { usize::from(!ways.is_empty()) };
            if score > best { best = score; how = name.clone(); }
        }
        if best == 2 {
            count[left].0 += 1;
            if !shown[left] {
                shown[left] = true;
                let list: Vec<String> = (0..honey.len()).map(|k| format!("{:?}{}", base.blocks[honey[k]].0, match kind(k) { Block::Honey => "=honey", Block::Slime => "=slime", _ => "=terracotta" })).collect();
                println!("both ways with {left} honey ({how}): {}", list.join(" "));
            }
        } else if best == 1 { count[left].1 += 1; }
    }
    for (left, (two, one)) in count.iter().enumerate() { println!("{left} honey left: {two} mixes fly both ways, {one} one way only"); }
}
