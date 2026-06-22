cmake_minimum_required(VERSION 3.12)


set(PICO_PLATFORM "rp2350")
set(PICO_BOARD "pico2")
#set(PICO_TOOLCHAIN_PATH "/home/severin/raspberry-pi-pico/toolchain_RISCV/RISCV_ZCB_RPI_2_2_0_3")
#set(PICO_GCC_TRIPLE "riscv32-unknown-elf")

#set(CMAKE_C_FLAGS   "${CMAKE_C_FLAGS} -march=rv32ima_zicsr_zifencei_zba_zbb_zbs_zbkb_zca_zcb -mabi=ilp32 -mno-relax")
#set(CMAKE_CXX_FLAGS "${CMAKE_CXX_FLAGS} -march=rv32ima_zicsr_zifencei_zba_zbb_zbs_zbkb_zca_zcb -mabi=ilp32 -mno-relax")
#set(CMAKE_ASM_FLAGS "${CMAKE_ASM_FLAGS} -march=rv32ima_zicsr_zifencei_zba_zbb_zbs_zbkb_zca_zcb -mabi=ilp32 -mno-relax")

add_compile_definitions(PUBLIC PICO_USE_SW_SPIN_LOCKS=0)#include build functions from Pico SDK
#include($ENV{PICO_SDK_PATH}/external/pico_sdk_import.cmake)
include(pico_sdk_import.cmake)


set(FREERTOS_KERNEL_PATH "/home/severin/Git/OpSrc/FreeRTOS/FreeRTOS/Source")
set(FREERTOS_CONFIG_FILE_DIRECTORY "${CMAKE_SOURCE_DIR}/../cfg") 


set(PROJECT_NAME "pico2_freertos_demo")
#set(COMPILER_ARCH_DIR "ThirdParty/Community-Supported-Ports/GCC/RP2350_RISC-V")
set(COMPILER_ARCH_DIR "ThirdParty/Community-Supported-Ports/GCC/RP2350_ARM_NTZ")


project(${PROJECT_NAME} C CXX ASM)
set(CMAKE_C_STANDARD 11)
set(CMAKE_CXX_STANDARD 17)


#include(${FREERTOS_KERNEL_PATH}/portable/${COMPILER_ARCH_DIR}/FreeRTOS_Kernel_import.cmake)
include(FreeRTOS_Kernel_import.cmake)

pico_sdk_init()



add_library(FreeRTOS_RP2350)
target_link_libraries(FreeRTOS_RP2350 PUBLIC 
	FreeRTOS-Kernel-Heap4

	pico_runtime
	pico_stdio
)

# include shim which the freertos-rust crate uses to call the FreeRTOS API 
# TODO better path??
target_sources(FreeRTOS_RP2350 PUBLIC 
	/home/severin/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/freertos-rust-0.2.0/src/freertos/shim.c
)

