//! F of at most MAX blocks. which of (front seam, arm A seam) can be a known family, with arm B's pullers in free lanes (NB of them)?
#![allow(warnings)]
use sj::{*,csp::*,hyb::*,norm::*,lk::*,join::*,fork::*}; use std::collections::{HashSet,BTreeMap};
fn main(){ let a:Vec<String>=std::env::args().skip(1).collect(); let max:usize=a[0].parse().unwrap(); let nb:Vec<usize>=a[1].split(',').filter(|x|*x!="-").map(|x|x.parse().unwrap()).collect(); let cat=catalog(); let t=[tpl(&Norm::load("1"),&Norm::load("1")),tpl(&Norm::load("2"),&Norm::load("2"))];
 let mut fams:Vec<String>=cat.iter().map(|c|c.fam.clone()).collect(); fams.sort(); fams.dedup(); let reps:Vec<usize>=fams.iter().map(|f|cat.iter().position(|c|c.fam==*f).unwrap()).collect();
 let (mut nn,mut nf,mut fnn)=(BTreeMap::<(i32,i32),usize>::new(),BTreeMap::<i32,usize>::new(),BTreeMap::<i32,usize>::new());
 for g in shapes(max-1) { let gs:HashSet<Pos>=g.iter().copied().collect(); let ring=round(&g); let out0=|p:&Pat|p.iter().all(|x|!gs.contains(x)); let near2=|p:&Pat,h:&Vec<usize>|h.iter().all(|&s|near(&g,p[s]));
  let rm=max-g.len(); let mut sets:Vec<Vec<Pos>>=vec![]; for i in 0..ring.len(){ sets.push(vec![ring[i]]); if rm>1 {for j in 0..i{sets.push(vec![ring[i],ring[j]]); if rm>2{for l in 0..j{sets.push(vec![ring[i],ring[j],ring[l]]);}}}} }
  for m in 0..2usize { let tt=&t[m]; let lane=|pt:&Pat,h:&Vec<usize>|{let mut c=HashSet::new(); for &q in &ring{for s in 0..5{c.insert(sub(q,pt[s]));}} c.into_iter().map(|v|at(pt,v)).filter(|p|out0(p)&&near2(p,h)).collect::<Vec<Pat>>()};
   let on=|pt:&Pat|g.iter().map(|&u|at(pt,u)).filter(|p|out0(p)).collect::<Vec<Pat>>(); let pb=[0,1].map(|i|lane(&tt.p_b[i],&tt.hang_p[i])); 
   let mut fr:Vec<(i32,Vec<Pat>)>=vec![]; let mut ar:Vec<(i32,Vec<Pat>)>=vec![];
   for (f,&c) in reps.iter().enumerate(){ let c=&cat[c]; if c.two as usize!=m{continue;} let v=c.w.b.v; for &q in &g { let u=v.map(|p|add(p,sub(q,v[0]))); if gs.contains(&u[1]){ let ps=before(tt,&u); if ps.iter().all(out0)&&(0..2).all(|i|near2(&ps[2+i],&tt.hang_u[i])){fr.push((f as i32,ps.to_vec()));} } let u=v.map(|p|add(p,sub(q,v[2]))); if gs.contains(&u[3]){ let ps=behind(tt,&u); if ps.iter().all(out0)&&(0..2).all(|i|near2(&ps[i],&tt.hang_p[i])){ar.push((f as i32,ps.to_vec()));} } } }
   let clash=|x:&Pat,y:&Pat|(0..5).any(|s|x[s]==y[s]); let w=tt.want.map(|x|x as usize);
   for red in &sets { let fre=|p:&Pat|!p.iter().any(|x|red.contains(x)); let on2=|p:&Pat,i:usize|fre(p)&&red.iter().any(|&r|pw(r,p,i<2,w[i]));
    let b:[Vec<&Pat>;2]=[0,1].map(|i|pb[i].iter().filter(|p|on2(p,i)).collect()); if nb.iter().any(|&i|b[i].is_empty()){continue;}
    let bfit=|used:&Vec<Pat>|->bool{ fn go(nb:&[usize],b:&[Vec<&Pat>;2],u:&mut Vec<Pat>)->bool{ if nb.is_empty(){return true;} for p in &b[nb[0]]{ if u.iter().all(|q|(0..5).all(|s|p[s]!=q[s])){u.push(**p); let r=go(&nb[1..],b,u); u.pop(); if r{return true;}} } false } go(&nb,&b,&mut used.clone()) };
    let fo:Vec<_>=fr.iter().filter(|x|x.1.iter().all(fre)).collect(); let ao:Vec<_>=ar.iter().filter(|x|x.1.iter().enumerate().all(|(i,p)|on2(p,i))).collect();
    for x in &ao { if bfit(&x.1){*nf.entry(x.0).or_insert(0)+=1;} for f in &fo { if f.1.iter().any(|p|x.1.iter().any(|q|clash(p,q))){continue;} let mut u=x.1.clone(); u.extend(f.1.iter().copied()); if bfit(&u){*nn.entry((f.0,x.0)).or_insert(0)+=1;} } }
    // native front, free arm A
    if fo.len()>0 { let u1=on(&tt.u_b[0]); let u2=on(&tt.u_b[1]); let (u1,u2):(Vec<_>,Vec<_>)=(u1.into_iter().filter(|p|on2(p,2)).collect(),u2.into_iter().filter(|p|on2(p,3)).collect()); for f in &fo { let mut hit=false; 'z: for x in &u1{for y in &u2{ if clash(x,y)||f.1.iter().any(|p|clash(p,x)||clash(p,y)){continue;} for p in &b[0]{for q in pb[1].iter().filter(|p|on2(p,1)){ let mut u=f.1.clone(); u.extend([*x,*y]); if u.iter().any(|z|clash(z,p)||clash(z,q))||clash(p,q){continue;} u.extend([**p,*q]); if bfit(&u){hit=true;break 'z;} }} }} if hit{*fnn.entry(f.0).or_insert(0)+=1;} } }
   } } }
 println!("max {max} B pullers {nb:?}\n front and A native: {nn:?}\n A native, front free: {nf:?}\n front native, A free: {fnn:?}"); }
