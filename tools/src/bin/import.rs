//! For the local website (`py/serve.py`): a `.layout` or machine `.txt` file to one entry of `MACHINES`, flown in the engine.
//!
//!     import FILE NAME NOTE
use slimestone_tools::entry::{brought, entry, measure, remark};
use slimestone_tools::pl;

fn run(file: &str, name: &str, note: &str) -> Result<String, String> {
    let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    let (machine, limit, layout) = measure(&brought(&text, file.ends_with(".layout"))?)?;
    Ok(entry(name, &remark(&machine, limit, note), "imported", &layout, &pl::of_machine(&machine, &layout)))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [file, name, note] = &args[..] else { eprintln!("usage: import FILE NAME NOTE"); std::process::exit(2) };
    match run(file, name, note) {
        Ok(json) => println!("{json}"),
        Err(why) => { eprintln!("{why}"); std::process::exit(1) }
    }
}
