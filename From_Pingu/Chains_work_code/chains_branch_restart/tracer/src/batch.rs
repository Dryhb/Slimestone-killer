//! batch THREADS TICKS WAY < lines. A line: LIMIT|x,y,z,code,tag ...|kick x,y,z ...|tag:t,t,t ...   code: S H R G T4.. P5 Q4 etc; tag -1 = not scored.
//! Answers per line: loss per tag that is wanted (sum of symmetric difference), max stroke, strokes with two groups. Tag: arm*1000+layer.
use jsim::*; use std::collections::HashMap; use std::io::*; use std::sync::{Arc,Mutex};
fn blk(s:&str)->Block{ let d=||s[1..].parse::<u8>().unwrap(); match &s[..1]{"S"=>Block::Slime,"H"=>Block::Honey,"R"=>Block::Redstone,"G"=>Block::Glass,"O"=>Block::Sandstone,"T"=>Block::Terracotta(d()),"P"=>Block::Piston{sticky:false,face:d(),extended:false},"Q"=>Block::Piston{sticky:true,face:d(),extended:false},_=>panic!("{s}")}}
fn code(sticky:bool)->u8{ let mut s=Sim::new(); s.start(&Machine{blocks:vec![([0,0,0],Block::Piston{sticky,face:5,extended:false}),([-1,0,0],Block::Redstone)],..Machine::default()},12).unwrap(); s.update([0,0,0]).unwrap(); s.events()[0].block }
fn p3(s:&str)->Pos{ let v:Vec<i32>=s.split(',').take(3).map(|x|x.parse().unwrap()).collect(); [v[0],v[1],v[2]] }
fn main(){ let a:Vec<usize>=std::env::args().skip(1).map(|x|x.parse().unwrap()).collect(); let (th,ticks,way)=(a[0],a[1] as i32,a[2] as u8); let codes=[code(false),code(true)];
 let inp=Arc::new(Mutex::new(BufReader::new(stdin()).lines().enumerate())); let out=Arc::new(Mutex::new(BufWriter::new(stdout())));
 let hs:Vec<_>=(0..th).map(|_|{let (inp,out)=(inp.clone(),out.clone()); std::thread::spawn(move||{ let mut sim=Sim::new(); loop{ let Some((n,l))=inp.lock().unwrap().next() else{break}; let l=l.unwrap(); let f:Vec<&str>=l.split('|').collect(); let lim:usize=f[0].parse().unwrap();
   let mut m=Machine::default(); let mut tag=vec![]; for b in f[1].split(' '){ let w:Vec<&str>=b.split(',').collect(); m.blocks.push((p3(b),blk(w[3]))); tag.push(w[4].parse::<i32>().unwrap()); }
   let mut at:HashMap<Pos,usize>=m.blocks.iter().enumerate().map(|(i,b)|(b.0,i)).collect(); let mut size:HashMap<i32,usize>=HashMap::new(); for &t in &tag{*size.entry(t).or_insert(0)+=1;}
   if sim.start(&m,lim).is_err(){ writeln!(out.lock().unwrap(),"{n} X").unwrap(); continue; }
   for k in f[2].split(' '){ let p=p3(k); if let Block::Piston{sticky,face,..}=m.blocks[at[&p]].1{ let _=sim.push_event(Event{at:p,block:codes[sticky as usize],data:[0,face]}); } }
   let mut hit:HashMap<(i32,i32),i32>=HashMap::new(); let (mut big,mut mixed)=(0,0);
   for t in 0..ticks{ if sim.tick().is_err(){break;} for s in sim.strokes(){ let w=if s.extends{s.face}else{s.face^1}; let ids:Vec<(Pos,usize)>=s.blocks.iter().filter_map(|p|at.remove(p).map(|i|(step(*p,w),i))).collect(); big=big.max(s.blocks.len()); let mut arms=0u8; for &(p,i) in &ids{ at.insert(p,i); if tag[i]>=0{ *hit.entry((tag[i],t)).or_insert(0)+=if w==way{1}else{100}; arms|=1<<(tag[i]/1000); } } if arms.count_ones()>1{mixed+=1;} } }
   let mut loss=[0;4]; let mut near=0;
   for w in f[3].split(' '){ let (g,ts)=w.split_once(':').unwrap(); let g:i32=g.parse().unwrap(); let arm=(g/1000) as usize; let want:Vec<i32>=ts.split(',').filter(|x|!x.is_empty()).map(|x|x.parse().unwrap()).filter(|&t|t<ticks).collect(); let sz=size.get(&g).copied().unwrap_or(0) as i32;
     for t in 0..ticks{ let h=hit.get(&(g,t)).copied().unwrap_or(0); let ok=h==sz&&sz>0; if ok!=want.contains(&t)|| (h>0&&!ok){ loss[arm]+=1; } } let _=&mut near; }
   writeln!(out.lock().unwrap(),"{n} {} {} {} {} {big} {mixed}",loss[0]+loss[1]+loss[2],loss[0],loss[1],loss[2]).unwrap(); }})}).collect(); for h in hs{h.join().unwrap();} }
