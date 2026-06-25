/* Standard includes. */
#include <stdio.h>
#include "pico/stdlib.h"

#include "rust_lib.h"




int main(void)
{

    stdio_init_all();
    sleep_ms(1000);


    printf("Calling rust-main\n");

    rust_main();
 

    return 1;
}
