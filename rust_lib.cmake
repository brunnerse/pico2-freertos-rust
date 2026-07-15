# =========
# Rust build via Cargo
# Provide a library rust_lib_interface for building and linking the rust code
#
# A header file rust_lib.h is generated to enable calling rust code;
# it is also used to trigger the linking of the executable each time after running cargo
# =========

# Cargo build directory definitions
set(CARGO_BUILD_TARGET_DIR "${CMAKE_BINARY_DIR}/rust_target")

if(PICO_PLATFORM MATCHES "^.*-riscv$")
	set(CARGO_BUILD_TARGET "riscv32imac-unknown-none-elf")
else()
	set(CARGO_BUILD_TARGET "thumbv8m.main-none-eabihf")

	# main-none-eabihf requires that the pico-sdk uses hard float (-mfloat-abi=hard)
	# Note: Another solution would be to use thumbv8m.main-none-eabi (without float),
	#  however currently the rp235x-hal cargo package does not compile with that setting.
	set(PICO_HARD_FLOAT_ABI 1)
	# Check the SDK version: The pico-sdk must support PICO_HARD_FLOAT_ABI
	if (PICO_SDK_VERSION_STRING VERSION_LESS "2.3.0")
    	message(FATAL_ERROR "Raspberry Pi Pico SDK version 2.3.0 (or later) required. Your version is ${PICO_SDK_VERSION_STRING}")
	endif()
endif()



if(CMAKE_BUILD_TYPE MATCHES "Release")
	set(CARGO_BUILD_TYPE "release")
	set(CARGO_BUILD_ARG "--release")
else()
	set(CARGO_BUILD_TYPE "debug")
	set(CARGO_BUILD_ARG "") 
endif()




# =========
# Cargo build library paths

set(RUST_FULL_BUILD_PATH "${CARGO_BUILD_TARGET_DIR}/${CARGO_BUILD_TARGET}/${CARGO_BUILD_TYPE}")
set(RUST_LIB_HEADER_PATH "${CARGO_BUILD_TARGET_DIR}")
set(RUST_LIB_HEADER "${RUST_LIB_HEADER_PATH}/rust_lib.h")
set(RUST_LIB_NAME "rust_lib")

# This library serves the purpose of calling "cargo build" whenever a rust source file changes 
add_library(rust_lib INTERFACE
	${RUST_LIB_HEADER}
)

add_dependencies(rust_lib
	cargo-build
)
target_include_directories(rust_lib INTERFACE 
	${RUST_LIB_HEADER_PATH}
)
target_link_libraries(rust_lib INTERFACE 
	# By linking the full path to the library, we ensure that
	# the executable is linked again if the library changes
	"${RUST_FULL_BUILD_PATH}/lib${RUST_LIB_NAME}.a"
)

# Custom target which executes cargo build
add_custom_target( cargo-build
	COMMAND 
		CARGO_BUILD_TARGET=${CARGO_BUILD_TARGET}
		CARGO_BUILD_TARGET_DIR=${CARGO_BUILD_TARGET_DIR}
		RUST_LIB_HEADER=${RUST_LIB_HEADER}
		cargo build ${CARGO_BUILD_ARG} 
	# cargo build runs cbindgen to generate the RUST_LIB_HEADER file rust_lib.h 
    BYPRODUCTS "${RUST_LIB_HEADER}" "${RUST_FULL_BUILD_PATH}/lib${RUST_LIB_NAME}.a"
	WORKING_DIRECTORY "${CMAKE_SOURCE_DIR}/rust-src/"
	COMMENT "Building Rust library..."
)