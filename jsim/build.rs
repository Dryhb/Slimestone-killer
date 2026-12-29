//! Compiles the C engine with gcc. No crates needed.
use std::{env, path::Path, process::Command};
fn main() {
    let (root, out) = (Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/c"), env::var("OUT_DIR").unwrap());
    let run = |tool: &str, args: &[&str]| assert!(Command::new(tool).args(args).status().expect(tool).success(), "{tool} {args:?}");
    let (source, object, library) = (root.join("jsim.c"), format!("{out}/jsim.o"), format!("{out}/libjsim.a"));
    run("gcc", &["-O3", "-march=native", "-fPIC", "-c", source.to_str().unwrap(), "-o", &object]);
    let _ = std::fs::remove_file(&library);
    run("ar", &["crs", &library, &object]);
    println!("cargo:rustc-link-search=native={out}\ncargo:rustc-link-lib=static=jsim\ncargo:rustc-link-lib=m");
    for file in ["jsim.c", "engine/umengine.h", "engine/ument.h", "engine/umvox.h", "engine/blockshapes.h", "engine/mthtables.h"] {
        println!("cargo:rerun-if-changed={}", root.join(file).display());
    }
}
