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
