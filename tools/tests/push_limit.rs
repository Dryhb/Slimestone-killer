//! What the graph says about the push limit of a machine, against what the engine needs.
use slimestone_tools::entry::{brought, measure, parts};

#[test]
fn graph_gives_the_push_limit_of_the_engine() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../search/imported");
    let mut wrong = vec![];
    for (file, ending) in [("23_4.5_bps_all_slime_and_2_more", "bundle"), ("slimenet_3", "txt")] {
        let text = std::fs::read_to_string(format!("{folder}/{file}.{ending}")).expect("a file");
        for (name, is_layout, text) in parts(file, ending, &text).expect("parts") {
            let (_, pl, layout) = measure(&brought(&text, is_layout).expect("a machine")).expect("it flies");
            if layout.limit() != pl {
                wrong.push(format!("{name}: graph {}, engine {pl}", layout.limit()));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
