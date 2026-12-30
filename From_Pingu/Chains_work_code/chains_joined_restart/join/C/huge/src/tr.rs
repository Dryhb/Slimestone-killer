//! tr FILE KICKS|- LIMIT TICKS : JSON trace with block identity.
use jsim::*; use std::collections::HashMap;
fn main(){ let a:Vec<String>=std::env::args().skip(1).collect();
 let m=Machine::load(&a[0]).unwrap(); let lim:usize=a[2].parse().unwrap(); let n:i32=a[3].parse().unwrap();
 let mut blocks=m.blocks.clone(); for t in &m.start { if let Trigger::Poke(p,Some(b))=t { blocks.push((*p,*b)); } }
 let mut sim=Sim::new(); sim.start(&m,lim).unwrap();
 let mut at:HashMap<Pos,usize>=blocks.iter().enumerate().map(|(i,b)|(b.0,i)).collect();
 if a[1]!="-" { for l in std::fs::read_to_string(&a[1]).unwrap().split_whitespace(){ let v:Vec<i32>=l.split(',').map(|x|x.parse().unwrap()).collect(); let p=[v[0],v[1],v[2]];
   match blocks[at[&p]].1 { Block::Piston{sticky,face,..}=>{ sim.push_event(Event{at:p,block:code(sticky),data:[0,face]}).unwrap(); } _=>panic!("kick no piston {p:?}") } } }
 print!("{{\"blocks\":["); for (i,(p,b)) in blocks.iter().enumerate(){ let k=match b{Block::Slime=>"S".into(),Block::Honey=>"H".into(),Block::Redstone=>"R".into(),Block::Piston{sticky,face,..}=>format!("{}{}",if *sticky{"Q"}else{"P"},face),Block::Terracotta(_)=>"T".into(),Block::Glass=>"G".to_string(),_=>"?".into()}; print!("{}[{},{},{},\"{}\"]",if i>0{","}else{""},p[0],p[1],p[2],k);} 
 print!("],\"strokes\":["); let mut first=true; let mut end=n;
 for t in 0..n { if sim.tick().is_err(){end=t;break;} for s in sim.strokes(){ let way=if s.extends{s.face}else{s.face^1}; let f=at.get(&s.piston).copied(); let ids:Vec<(Pos,usize)>=s.blocks.iter().filter_map(|p|at.remove(p).map(|i|(step(*p,way),i))).collect(); for &(p,i) in &ids{at.insert(p,i);} 
   print!("{}[{},{},{},{},{:?}]",if first{""}else{","},t,f.map_or(-1,|x|x as i32),s.extends as u8,way,ids.iter().map(|x|x.1).collect::<Vec<_>>()); first=false; } }
 println!("],\"end\":{end}}}"); }
fn code(sticky:bool)->u8{ let mut s=Sim::new(); s.start(&Machine{blocks:vec![([0,0,0],Block::Piston{sticky,face:5,extended:false}),([-1,0,0],Block::Redstone)],..Machine::default()},12).unwrap(); s.update([0,0,0]).unwrap(); s.events()[0].block }
