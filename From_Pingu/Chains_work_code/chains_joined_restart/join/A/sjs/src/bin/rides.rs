#![allow(dead_code)]
include!("tri_lib.rs");
fn main() { for n in ["4", "yours"] { let t = tpl(n); println!("{n}: body {:?}\n v {:?} d {:?}", t.body, t.v, t.d); for i in &t.items { println!("  own {} {} b {:?} f {:?} rides with the front body in slots {:?}, with the back body in its slots {:?}", i.own + 1, i.kind as char, i.b, i.f, i.hang_b, i.hang_f); } } }
