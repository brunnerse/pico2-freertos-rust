cmake_minimum_required(VERSION 3.12)


set(PICO_PLATFORM "rp2350-riscv")
set(PICO_BOARD "pico2")
set(PICO_TOOLCHAIN_PATH "/home/severin/raspberry-pi-pico/toolchain_RISCV/RISCV_ZCB_RPI_2_2_0_3")
set(PICO_GCC_TRIPLE "riscv32-unknown-elf")

#include build functions from Pico SDK
#include($ENV{PICO_SDK_PATH}/external/pico_sdk_import.cmake)
include(pico_sdk_import.cmake)


set(FREERTOS_KERNEL_PATH "/home/severin/Git/OpSrc/FreeRTOS/FreeRTOS/Source")
set(FREERTOS_CONFIG_FILE_DIRECTORY "${CMAKE_SOURCE_DIR}/../cfg") 


set(PROJECT_NAME "pico2_freertos_demo")
set(COMPILER_ARCH_DIR "ThirdParty/Community-Supported-Ports/GCC/RP2350_RISC-V")


project(${PROJECT_NAME} C CXX ASM)
set(CMAKE_C_STANDARD 11)
set(CMAKE_CXX_STANDARD 17)


#include(${FREERTOS_KERNEL_PATH}/portable/${COMPILER_ARCH_DIR}/FreeRTOS_Kernel_import.cmake)
include(FreeRTOS_Kernel_import.cmake)

pico_sdk_init()



add_library(FreeRTOS_RP2350)
target_link_libraries(FreeRTOS_RP2350 PUBLIC 
	FreeRTOS-Kernel-Heap4

    pico_multicore

    hardware_riscv_platform_timer
    hardware_exception


    hardware_adc
    hardware_base
    hardware_claim
    hardware_clocks
    hardware_dma
    hardware_flash
    hardware_gpio
    hardware_i2c
    hardware_interp
    hardware_irq
    hardware_pio
    hardware_pll
    hardware_pwm
    hardware_resets
    hardware_spi
    hardware_sync
    hardware_timer
    hardware_uart
    hardware_vreg
    hardware_watchdog


)
target_sources(FreeRTOS_RP2350 PUBLIC 
	/home/severin/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/freertos-rust-0.2.0/src/freertos/shim.c
)


#target_include_directories(FreeRTOS_RP2350 PUBLIC 
#	${FREERTOS_CONFIG_FILE_DIRECTORY}
##	${FREERTOS_KERNEL_PATH}/portable/${COMPILER_ARCH_DIR}/include
#)

