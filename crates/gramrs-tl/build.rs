use std::fs;
use std::path::Path;

use gramrs_tl_gen::{extract_layer, generate_to_dir, parse_tl_file};

fn main() {
    println!("cargo:rerun-if-changed=tl/api.tl");
    println!("cargo:rerun-if-changed=build.rs");

    let contents = fs::read_to_string("tl/api.tl").expect("failed to read tl/api.tl");
    let layer = extract_layer(&contents).expect("missing '// LAYER <N>' header in tl/api.tl");
    let defs = parse_tl_file(&contents).expect("failed to parse tl/api.tl");

    generate_to_dir(Path::new("src/generated"), &defs, layer)
        .expect("failed to generate split Rust TL modules");
}
