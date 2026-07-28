cmake_minimum_required(VERSION 3.12)


set(PROJECT_NAME "rp2350_freertos")  
set(EXECUTABLE_NAME "main")


# Pico SDK settings 
set(PICO_BOARD "pico2")
# Define the pico platform. Use rp2350-riscv for RISC-V, and rp2350 (or rp2350-arm-s) for ARM
set(PICO_PLATFORM "rp2350-riscv" CACHE STRING "rp2350-riscv or rp2350-arm-s")

# Specify toolchain paths
# set FREERTOS_KERNEL_PATH if required 
#set(FREERTOS_KERNEL_PATH "" CACHE STRING "FreeRTOS Source location")
set(FREERTOS_CONFIG_FILE_DIRECTORY "${CMAKE_SOURCE_DIR}/cfg") 


if(PICO_PLATFORM MATCHES "^.*-riscv$")
	message(WARN "env $ENV{PICO_TOOLCHAIN_PATH}")
	# Set pico toolchain path if necessary
	set(PICO_TOOLCHAIN_PATH "$ENV{PICO_RISCV_TOOLCHAIN_PATH}" CACHE STRING "Path to the RISC-V toolchain") 
endif()

set(FREERTOS_RUST_CRATE_PATH 
	"~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/freertos-rust-0.2.0/" CACHE STRING 
	"Path to the freertos_rust crate") 


include(pico_sdk_import.cmake)
include(rust_lib.cmake)
include(FreeRTOS_Kernel_import.cmake)


project(${PROJECT_NAME} C CXX ASM)
set(CMAKE_C_STANDARD 11)
set(CMAKE_CXX_STANDARD 17)

set(CMAKE_BUILD_TYPE Debug)
set(CMAKE_VERBOSE_MAKEFILE false)
# FreeRTOS settings & import


pico_sdk_init()


add_library(FreeRTOS_RP2350)
target_link_libraries(FreeRTOS_RP2350 PUBLIC 
	FreeRTOS-Kernel-Heap4 
	pico_runtime
)

# include shim which the freertos-rust crate uses to call the FreeRTOS API 
target_sources(FreeRTOS_RP2350 PUBLIC 
	"${FREERTOS_RUST_CRATE_PATH}/src/freertos/shim.c")



add_executable(${EXECUTABLE_NAME}
	c-src/main.c
)

target_link_libraries(${EXECUTABLE_NAME} PUBLIC
	FreeRTOS_RP2350
	pico_stdlib 
	rust_lib
)

pico_enable_stdio_usb(${EXECUTABLE_NAME} 1)

# Custom target to run picotool for flashing
add_custom_target(run
    COMMAND picotool load ${CMAKE_CURRENT_BINARY_DIR}/${EXECUTABLE_NAME}.elf -t elf --verify --execute --force
	DEPENDS ${EXECUTABLE_NAME} 
	VERBATIM
)


add_subdirectory(examples)



