cmake_minimum_required(VERSION 3.12)


set(PICO_PLATFORM "rp2350-riscv")
set(PICO_BOARD "pico2")
set(PICO_GCC_TRIPLE "riscv32-unknown-elf")
# Set toolchain path if necessary
set(PICO_TOOLCHAIN_PATH "~/raspberry-pi-pico/toolchain_RISCV/RISCV_ZCB_RPI_2_2_0_3")



include(pico_sdk_import.cmake)


set(FREERTOS_KERNEL_PATH "/home/severin/Git/OpSrc/FreeRTOS/FreeRTOS/Source")
set(FREERTOS_CONFIG_FILE_DIRECTORY "${CMAKE_SOURCE_DIR}/cfg") 


set(PROJECT_NAME "pico2_freertos_demo")
set(COMPILER_ARCH_DIR "ThirdParty/Community-Supported-Ports/GCC/RP2350_RISC-V")


project(${PROJECT_NAME} C CXX ASM)
set(CMAKE_C_STANDARD 11)
set(CMAKE_CXX_STANDARD 17)


include(FreeRTOS_Kernel_import.cmake)

pico_sdk_init()



add_library(FreeRTOS_RP2350)
target_link_libraries(FreeRTOS_RP2350 PUBLIC 
	FreeRTOS-Kernel-Heap4 
	pico_runtime
)

# include shim which the freertos-rust crate uses to call the FreeRTOS API 
# TODO better path
target_sources(FreeRTOS_RP2350 PUBLIC 
    ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/freertos-rust-0.2.0/src/freertos/shim.c
)



add_executable(pico2-freertos 
	src/main.c
)

target_link_libraries(pico2-freertos PUBLIC
	FreeRTOS_RP2350
	pico_stdlib
	rust_lib_interface
)

pico_enable_stdio_usb(pico2-freertos 1)

# Custom target to run picotool for flashing
add_custom_target(run
	COMMAND picotool load pico2-freertos.elf -t elf --verify --execute --force
	DEPENDS pico2-freertos
	VERBATIM
)

# =========
# Rust build via Cargo
# Provide a library rust_lib_interface for building and linking the rust code
#
# A header file rust_lib.h is generated to enable calling rust code;
# it is also used to trigger the linking of the executable each time after running cargo
# =========

# Cargo build directory definitions
set(CARGO_BUILD_TARGET_DIR "${CMAKE_BINARY_DIR}/rust_target")
set(CARGO_BUILD_TARGET "riscv32imac-unknown-none-elf")
set(CARGO_BUILD_TYPE "debug")
set(CARGO_BUILD_ARG "") # E.g. for --release

set(RUST_LIB_PATH "${CARGO_BUILD_TARGET_DIR}/${CARGO_BUILD_TARGET}/${CARGO_BUILD_TYPE}/")
set(RUST_LIB_HEADER_PATH "${CARGO_BUILD_TARGET_DIR}")
set(RUST_LIB_HEADER "${RUST_LIB_HEADER_PATH}/rust_lib.h")

# This library serves the purpose of calling "cargo build" whenever a rust source file changes 
add_library(rust_lib_interface INTERFACE)
target_sources(rust_lib_interface INTERFACE ${RUST_LIB_HEADER})
target_include_directories(rust_lib_interface INTERFACE ${RUST_LIB_HEADER_PATH})
target_link_libraries(rust_lib_interface INTERFACE rust_lib)
target_link_directories(rust_lib_interface INTERFACE ${RUST_LIB_PATH})


# Generate list of files that should trigger "cargo build" whenever they change
file(GLOB_RECURSE cargo_dependencies rust_lib/src/* rust_lib/*.toml rust_lib/build.rs)

# Run cargo build whenever one of the cargo dependencies changes
add_custom_command(
	OUTPUT ${RUST_LIB_HEADER}
	# cargo build runs cbindgen to generate the RUST_LIB_HEADER file rust_lib.h 
	COMMAND 
		CARGO_BUILD_TARGET=${CARGO_BUILD_TARGET}
		CARGO_BUILD_TARGET_DIR=${CARGO_BUILD_TARGET_DIR}
		RUST_LIB_HEADER=${RUST_LIB_HEADER}
		cargo build ${CARGO_BUILD_ARG} 
	# Cargo only modifies rust_lib.h if required
	# -> Still need to touch rust_lib.h so the modification date is correct
	#		(otherwise cargo build is run twice sometimes)  
	COMMAND touch ${RUST_LIB_HEADER}
	WORKING_DIRECTORY "${CMAKE_SOURCE_DIR}/rust_lib/"
	DEPENDS "${cargo_dependencies}"
	COMMENT "Building Rust library..."
)



