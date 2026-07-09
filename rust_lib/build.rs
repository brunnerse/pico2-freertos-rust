/*
* Runs Cbindgen which generates a header file with the callable extern "C" functions inside the library 
*/

use std::path::{Path, PathBuf};
use std::env;

extern crate cbindgen;



fn main() {

    let crate_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let target_dir = env::var("CARGO_BUILD_TARGET_DIR").map_or_else(
       |_| PathBuf::from(env::var("OUT_DIR").unwrap()),
       |s| PathBuf::from(s)); 

    let header_file = env::var("RUST_LIB_HEADER").map_or_else(
        |_| target_dir.join(Path::new("rust_lib.h")),
        |s| PathBuf::from(s)
    );

    // cbindgen write_to_file() only writes to file if the content is different
    let header_updated = cbindgen::Builder::new()
        .with_crate(crate_dir)
        .with_language(cbindgen::Language::C)
        .generate()
        .expect("Unable to generate bindings")
        .write_to_file(&header_file); 

    if header_updated {
        println!("cargo::warning=Generated {} via cbindgen", header_file.display());
    }
}
