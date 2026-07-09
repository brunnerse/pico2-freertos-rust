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


# =========
# Cargo build library paths

set(RUST_LIB_PATH "${CARGO_BUILD_TARGET_DIR}/${CARGO_BUILD_TARGET}/${CARGO_BUILD_TYPE}")
set(RUST_LIB_HEADER_PATH "${CARGO_BUILD_TARGET_DIR}")
set(RUST_LIB_HEADER "${RUST_LIB_HEADER_PATH}/rust_lib.h")

# This library serves the purpose of calling "cargo build" whenever a rust source file changes 
add_library(rust_lib_interface INTERFACE)
target_sources(rust_lib_interface INTERFACE 
	${RUST_LIB_HEADER}
)
target_include_directories(rust_lib_interface INTERFACE 
	${RUST_LIB_HEADER_PATH}
)
target_link_libraries(rust_lib_interface INTERFACE 
	rust_lib
)
target_link_directories(rust_lib_interface INTERFACE 
	${RUST_LIB_PATH}
)



# List of files that should trigger "cargo build" whenever they change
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