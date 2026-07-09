# ==========
# Build all examples defined in rust_lib/examples

set(RUST_LIB_EXAMPLE_PATH "${RUST_LIB_PATH}/examples")

list(APPEND EXAMPLES alarm_irq alloc freertos_queue watchdog)




# Add target which builds all examples
add_custom_target(examples
    DEPENDS ${EXAMPLES} 
    COMMENT "Building examples..."
)

foreach(example IN LISTS EXAMPLES)

    add_executable(${example} EXCLUDE_FROM_ALL
        ${CMAKE_SOURCE_DIR}/src/main.c 
    )

    target_link_libraries(${example} PUBLIC
        FreeRTOS_RP2350
        pico_stdlib
        lib${example}.a
    )

    target_link_directories(${example} PUBLIC
        ${RUST_LIB_EXAMPLE_PATH}
    )

    # Simply re-use the header from the main build
    target_include_directories(${example} PUBLIC
        ${RUST_LIB_HEADER_PATH}
    ) 


    pico_enable_stdio_usb(${example} 1)


    # Custom target to run picotool for flashing
    add_custom_target(run-example-${example}
        COMMAND picotool load ${CMAKE_CURRENT_BINARY_DIR}/${example}.elf -t elf --verify --execute --force
        DEPENDS ${example} 
    )

    # Custom target to build 
    add_custom_target(example-${example}
        DEPENDS ${example} 
    )
    

    # TODO rebuild example if file.rs changes 

    add_custom_command(
        TARGET ${example} 
        PRE_LINK
        COMMAND 
            CARGO_BUILD_TARGET=${CARGO_BUILD_TARGET}
            CARGO_BUILD_TARGET_DIR=${CARGO_BUILD_TARGET_DIR}
            RUST_LIB_HEADER=${RUST_LIB_HEADER}
            cargo build --example ${example} ${CARGO_BUILD_ARG}
        WORKING_DIRECTORY "${CMAKE_SOURCE_DIR}/rust_lib/"
        COMMENT "Building Rust library for example ${example}..."
    )



endforeach()

