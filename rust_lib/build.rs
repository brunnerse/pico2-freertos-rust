/*
* Runs Cbindgen which generates a header file with the callable extern "C" functions inside the library 
*/

use std::path::Path;
use std::env;

extern crate cbindgen;



fn main() {

    let crate_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
	let header_file = Path::new("c-src/rust_lib.h");

    let _written =     cbindgen::Builder::new()
        .with_crate(crate_dir)
        .with_language(cbindgen::Language::C)
        .generate()
        .expect("Unable to generate bindings")
        .write_to_file(header_file); // TODO when does this return TRUE??

    if _written {
        println!("cargo::warning=Generated {} via cbindgen", header_file.display());
    } 
}
