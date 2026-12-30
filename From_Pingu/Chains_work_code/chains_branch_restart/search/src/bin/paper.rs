//! Which bodies can be the fork layer? F: pulled by a front P1,P2; pushed by U1,U2 behind; carries the pullers of two next bodies (P1a P2a P1b P2b).
//! Hard duties only: glue in the lanes, a contact in every slot in which a piston rides with F, power in the firing slot, no two blocks in one place.
#![allow(warnings)]
use sj::{*,csp::*,hyb::*,norm::*,lk::*,join::*}; use std::collections::HashSet;
fn main(){ let a:Vec<String>=std::env::args().skip(1).collect(); let max:usize=a[0].parse().unwrap(); let nb:usize=a[1].parse().unwrap(); // pullers of arm B
 for name in ["1","2"] { let t=tpl(&Norm::load(name),&Norm::load(name));
  println!("mode {name}: want {:?} hang_p {:?} hang_u {:?}\n p_b {:?}\n u_b {:?}\n p_f {:?}\n u_f {:?}",t.want,t.hang_p,t.hang_u,t.p_b,t.u_b,t.p_f,t.u_f);
  let sh:Vec<Vec<Pos>>=shapes(max-1); let mut tot=std::collections::BTreeMap::new(); let mut shown=0;
  for g in &sh { let ring=round(g); let gs:HashSet<Pos>=g.iter().copied().collect();
   // lanes behind
   let mut us:[Vec<Pat>;2]=[vec![],vec![]]; for i in 0..2 { for &u in g { let p=at(&t.u_b[i],u); if p.iter().all(|x|!gs.contains(x)) { us[i].push(p); } } }
   let mut ps:[Vec<Pat>;2]=[vec![],vec![]]; for i in 0..2 { let mut c=HashSet::new(); for &q in &ring { for s in 0..5 { c.insert(sub(q,t.p_b[i][s])); } } for v in c { let p=at(&t.p_b[i],v); if p.iter().all(|x|!gs.contains(x)) && t.hang_p[i].iter().all(|&s|near(g,p[s])) { ps[i].push(p); } } }
   let mut fs:[Vec<Pat>;2]=[vec![],vec![]]; for i in 0..2 { for &u in g { let p=at(&t.p_f[i],u); if p.iter().all(|x|!gs.contains(x)) { fs[i].push(p); } } }
   if us.iter().chain(&ps).chain(&fs).any(|v|v.is_empty()) { continue; }
   let rmax=max-g.len(); let pw=|r:Pos,p:&Pat,back:bool,s:usize|{ let mut z=[[[999;3];5];4]; z[if back {0} else {2}]=*p; power(r,&z)>>(5*(if back{0}else{2})+s)&1==1 };
   let mut sets:Vec<Vec<Pos>>=ring.iter().map(|&r|vec![r]).collect(); if rmax>1 { for i in 0..ring.len(){for j in 0..i { sets.push(vec![ring[i],ring[j]]); } } } if rmax>2 { for i in 0..ring.len(){for j in 0..i {for k in 0..j { sets.push(vec![ring[i],ring[j],ring[k]]); } } } }
   for red in &sets { let free=|p:&Pat|p.iter().all(|x|!red.contains(x)); let w=t.want.map(|x|x as usize);
     let f=[0,1].map(|i|fs[i].iter().filter(|p|free(p)).collect::<Vec<_>>()); let u=[0,1].map(|i|us[i].iter().filter(|p|free(p)&&red.iter().any(|&r|pw(r,p,false,w[2+i]))).collect::<Vec<_>>()); let p=[0,1].map(|i|ps[i].iter().filter(|p|free(p)&&red.iter().any(|&r|pw(r,p,true,w[i]))).collect::<Vec<_>>());
     let ok=|x:&Pat,y:&Pat|(0..5).all(|s|x[s]!=y[s]); 
     let mut roles:Vec<&Vec<&Pat>>=vec![&f[0],&f[1],&u[0],&u[1],&p[0],&p[1]]; if nb>0 { roles.push(&p[0]); } if nb>1 { roles.push(&p[1]); }
     let mut n=0usize; let mut st:Vec<&Pat>=vec![]; let mut first=None;
     fn go<'a>(roles:&[&Vec<&'a Pat>],st:&mut Vec<&'a Pat>,n:&mut usize,first:&mut Option<Vec<Pat>>,ok:&dyn Fn(&Pat,&Pat)->bool){ if *n>=50 {return;} let d=st.len(); if d==roles.len(){ *n+=1; if first.is_none(){*first=Some(st.iter().map(|p|**p).collect());} return; } for &p in roles[d]{ if st.iter().all(|q|ok(p,q)){ st.push(p); go(roles,st,n,first,ok); st.pop(); } } }
     go(&roles,&mut st,&mut n,&mut first,&ok); if n>0 { *tot.entry((g.len(),red.len())).or_insert(0)+=1; if shown<4 && g.len()+red.len()<=max { shown+=1; println!("  ex g {g:?} r {red:?} at slot0 {:?}",first.unwrap().iter().map(|p|p[0]).collect::<Vec<_>>()); } } } }
  println!("bodies of at most {max} blocks (glue, redstone) -> number: {tot:?}"); } }
