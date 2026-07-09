cmake_minimum_required(VERSION 3.12)

# Specify toolchain paths
# TODO how to make these non-specific to my setup? 
set(FREERTOS_KERNEL_PATH "~/Git/OpSrc/FreeRTOS/FreeRTOS/Source")
# Set toolchain path if necessary
set(PICO_TOOLCHAIN_PATH "~/raspberry-pi-pico/toolchain_RISCV/RISCV_ZCB_RPI_2_2_0_3") 

set(PROJECT_NAME "rp2350_freertos")  
set(EXECUTABLE_NAME "main")


# Pico SDK settings 
set(PICO_BOARD "pico2")
set(PICO_PLATFORM "rp2350-riscv")

include(pico_sdk_import.cmake)


project(${PROJECT_NAME} C CXX ASM)
set(CMAKE_C_STANDARD 11)
set(CMAKE_CXX_STANDARD 17)

# FreeRTOS settings & import

set(FREERTOS_CONFIG_FILE_DIRECTORY "${CMAKE_SOURCE_DIR}/cfg") 
#set(COMPILER_ARCH_DIR "ThirdParty/Community-Supported-Ports/GCC/RP2350_RISC-V")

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



add_executable(${EXECUTABLE_NAME}
	src/main.c
)

target_link_libraries(${EXECUTABLE_NAME} PUBLIC
	FreeRTOS_RP2350
	pico_stdlib 
	rust_lib_interface
)

pico_enable_stdio_usb(${EXECUTABLE_NAME} 1)

# Custom target to run picotool for flashing
add_custom_target(run
    COMMAND picotool load ${CMAKE_CURRENT_BINARY_DIR}/${EXECUTABLE_NAME}.elf -t elf --verify --execute --force
	DEPENDS ${EXECUTABLE_NAME} 
	VERBATIM
)


include(rust_lib.cmake)

add_subdirectory(examples)



