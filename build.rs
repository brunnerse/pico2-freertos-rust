#![allow(unused)]


use std::env;
use std::path::Path;


use cmake;

use std::io::{self, Write};
use std::process::Command;


fn main() {

    let project_base_path = std::env::current_dir().unwrap();
//    let project_base_path  = cwd.as_path().to_str().unwrap();
    let cmake_proj_dir = project_base_path.join("cmake-freertos-lib");

    let cmake_build_dir = cmake_proj_dir.join("build"); 

/* 
    // TODO build via CMake
    // Current problem: 

    let mut cmake_cfg = cmake::Config::new(cmake_proj_dir);
    cmake_cfg.generator("Unix Makefiles");
    cmake_cfg.no_build_target(true);
    cmake_cfg.very_verbose(true);

    println!("cargo:warning=Running Cmake");
    cmake_cfg.build();

    // Stop for testing purposes
    println!("cargo::error=Aborting");
*/


    // Configure FreeRTOS
    /* 
    let mut b = freertos_cargo_build::Builder::new();

    let freertos_path = env::var_os("FREERTOS_PATH").unwrap().into_string().unwrap();
    let freertos_port = env::var_os("FREERTOS_PORT").unwrap().into_string().unwrap();

    let riscv_toolchain_path = env::var_os("RISCV_TOOLCHAIN_PATH").unwrap().into_string().unwrap();
    let compiler_path = riscv_toolchain_path + "/bin/riscv32-unknown-elf-gcc";

    b.get_cc().compiler(compiler_path);
    b.get_cc().include(freertos_path.clone() + "/portable/" + freertos_port.as_str() + "/include");

    b.freertos(&freertos_path);
    b.freertos_config("cfg");       // Location of `FreeRTOSConfig.h`
    b.freertos_port(&freertos_port); // Port dir relativ to 'FreeRTOS-Kernel/portable'
    b.heap("heap_4.c");             // Set the heap_?.c allocator to use from
                                    // 'FreeRTOS-Kernel/portable/MemMang' (Default: heap_4.c)

    // b.get_cc().file("More.c");   // Optional additional C-Code to be compiled


    b.compile().unwrap_or_else(|e| { panic!("{}", e.to_string()) });
    */



    println!("cargo:warning={}", "/home/test"); 
    println!("cargo:rustc-link-search={}", cmake_build_dir.as_path().display()); // File is libFreeRTOS_RP2350.a
    println!("cargo:rustc-link-lib=FreeRTOS_RP2350"); // File is libFreeRTOS_RP2350.a

    let link_flags = [
        "--wrap=malloc",
        "--wrap=calloc",
        "--wrap=realloc",
        "--wrap=free",
        "--wrap=printf",
        "--wrap=vprintf",
        "--wrap=puts",
        "--wrap=putchar",
        "--wrap=getchar",
        "--gc-sections",
    ];

    for link_flag in link_flags {
        if !link_flag.trim().is_empty() {
           println!("cargo:rustc-link-arg={link_flag}");
        }
    }



    println!("cargo:rerun-if-changed=build.rs");

}
