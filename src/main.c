/* Standard includes. */
#include <stdio.h>
#include "pico/stdlib.h"

#include "rust_lib.h"

int main(void)
{
    stdio_init_all();

    rust_lib_main();
 
    return 1;
}


// Provide weak implementations for the hooks, so they can be optionally implemented in lib.rs
void __attribute__((weak)) vApplicationTickHook() {}
void __attribute__((weak)) vApplicationIdleHook() {}