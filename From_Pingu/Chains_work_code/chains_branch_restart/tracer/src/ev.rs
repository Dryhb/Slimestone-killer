//! ev FILE KICKS LIMIT TICKS: per tick, waiting events by the block's index in the file (identity kept).
use jsim::*; use std::collections::HashMap;
fn code(sticky:bool)->u8{ let mut s=Sim::new(); s.start(&Machine{blocks:vec![([0,0,0],Block::Piston{sticky,face:5,extended:false}),([-1,0,0],Block::Redstone)],..Machine::default()},12).unwrap(); s.update([0,0,0]).unwrap(); s.events()[0].block }
fn main(){ let a:Vec<String>=std::env::args().skip(1).collect(); let m=Machine::load(&a[0]).unwrap(); let mut sim=Sim::new(); sim.start(&m,a[2].parse().unwrap()).unwrap();
 let mut at:HashMap<Pos,usize>=m.blocks.iter().enumerate().map(|(i,b)|(b.0,i)).collect();
 for l in std::fs::read_to_string(&a[1]).unwrap().split_whitespace(){ let v:Vec<i32>=l.split(',').map(|x|x.parse().unwrap()).collect(); let p=[v[0],v[1],v[2]]; if let Block::Piston{sticky,face,..}=m.blocks[at[&p]].1{ sim.push_event(Event{at:p,block:code(sticky),data:[0,face]}).unwrap(); } }
 for t in 0..a[3].parse::<i32>().unwrap(){ if sim.tick().is_err(){break;} for s in sim.strokes(){ let w=if s.extends{s.face}else{s.face^1}; let ids:Vec<(Pos,usize)>=s.blocks.iter().filter_map(|p|at.remove(p).map(|i|(step(*p,w),i))).collect(); for (p,i) in ids{at.insert(p,i);} }
  let e=sim.events(); if !e.is_empty(){ println!("{} {}",t+1,e.iter().map(|e|format!("{}:{}",at.get(&e.at).map_or(-1,|x|*x as i32),e.data[0])).collect::<Vec<_>>().join(" ")); } } }
