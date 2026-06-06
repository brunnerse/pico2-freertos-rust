use std::env;
use std::path::Path;

fn main() {

/* 
    let mut b = freertos_cargo_build::Builder::new();
    // Configure FreeRTOS
    let freertos_path = env::var_os("FREERTOS_PATH").unwrap().into_string().unwrap();
    let freertos_port = env::var_os("FREERTOS_PORT").unwrap().into_string().unwrap();

    let riscv_toolchain_path = env::var_os("RISCV_TOOLCHAIN_PATH").unwrap().into_string().unwrap();
    let compiler_path = riscv_toolchain_path + "/bin/riscv32-unknown-elf-gcc";

    b.get_cc().compiler(compiler_path);
    b.get_cc().include(freertos_path.clone() + "/portable/" + freertos_port.as_str() + "/include");

    b.freertos(&freertos_path);
    b.freertos_config("src");       // Location of `FreeRTOSConfig.h`
    b.freertos_port(&freertos_port); // Port dir relativ to 'FreeRTOS-Kernel/portable'
    b.heap("heap_4.c");             // Set the heap_?.c allocator to use from
                                    // 'FreeRTOS-Kernel/portable/MemMang' (Default: heap_4.c)

    // b.get_cc().file("More.c");   // Optional additional C-Code to be compiled


    b.compile().unwrap_or_else(|e| { panic!("{}", e.to_string()) });
*/
    let  cwd = std::env::current_dir().unwrap();
    let project_base_path  = cwd.as_path().to_str().unwrap();


    println!("cargo:warning=Base path is {project_base_path:?}");
    println!("cargo::rustc-link-search={project_base_path}/cmake-freertos-lib/build/");
    println!("cargo:rustc-link-lib=FreeRTOS_RP2350"); // File is libFreeRTOS_RP2350.a

/* 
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
*/

    // The file `rp235x_riscv.x` is what we specify in `.cargo/config.toml` for
    // RISC-V builds
    /* 
    let rp235x_riscv_x = include_bytes!("rp235x_riscv.x");
    let mut f = File::create(out.join("rp235x_riscv.x")).unwrap();
    f.write_all(rp235x_riscv_x).unwrap();
    println!("cargo:rerun-if-changed=rp235x_riscv.x");

    println!("cargo:rerun-if-changed=build.rs");
*/

}