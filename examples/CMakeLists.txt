# ==========
# Build all examples defined in rust_lib/examples

set(RUST_LIB_EXAMPLE_PATH "${RUST_LIB_PATH}/examples")

list(APPEND EXAMPLES alarm_irq alloc queue_and_notification watchdog_and_led_mutex)




# Add target which builds all examples
add_custom_target(examples
    DEPENDS ${EXAMPLES} 
    COMMENT "Building examples..."
)

foreach(example IN LISTS EXAMPLES)
    
    # TODO somehow not clutter the make <example> ?? 
    add_executable(${example} EXCLUDE_FROM_ALL
        ${CMAKE_SOURCE_DIR}/c-src/main.c 
    )

    # Simply re-use the header from the main build
    target_include_directories(${example} PUBLIC
        ${RUST_LIB_HEADER_PATH}
    ) 

    target_link_libraries(${example} PUBLIC
        FreeRTOS_RP2350
        pico_stdlib
	    # By linking the full path to the library, we ensure that
	    # the executable is linked again if the library changes
	    "${RUST_FULL_BUILD_PATH}/examples/lib${example}.a"
    )

    add_dependencies(${example}
        cargo-build-${example} 
    )

    pico_enable_stdio_usb(${example} 1)


    # Custom target to build 
    add_custom_target(example-${example}
        DEPENDS ${example} 
    )

    # Custom target to run picotool for flashing
    add_custom_target(run-example-${example}
        COMMAND picotool load ${CMAKE_CURRENT_BINARY_DIR}/${example}.elf -t elf --verify --execute --force
        DEPENDS ${example} 
    )

    # Custom target which executes cargo build for the example
    add_custom_target( cargo-build-${example}
        COMMAND 
            CARGO_BUILD_TARGET=${CARGO_BUILD_TARGET}
            CARGO_BUILD_TARGET_DIR=${CARGO_BUILD_TARGET_DIR}
            RUST_LIB_HEADER=${RUST_LIB_HEADER}
            cargo build --example ${example} ${CARGO_BUILD_ARG}
        BYPRODUCTS "${RUST_LIB_HEADER}" "${RUST_FULL_BUILD_PATH}/examples/lib${example}.a"
        WORKING_DIRECTORY "${CMAKE_SOURCE_DIR}/rust-src/"
        COMMENT "Building Rust library for example ${example}..."
    )




endforeach()

