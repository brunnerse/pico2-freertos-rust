/* Based on GCC ARM embedded samples.
   Defines the following symbols for use by code:
    __exidx_start
    __exidx_end
    __etext
    __data_start__
    __preinit_array_start
    __preinit_array_end
    __init_array_start
    __init_array_end
    __fini_array_start
    __fini_array_end
    __data_end__
    __bss_start__
    __bss_end__
    __end__
    end
    __HeapLimit
    __StackLimit
    __StackTop
    __stack (== StackTop)
*/

PROVIDE(__data_start__ =  __sdata);
PROVIDE(__data_end__ = __edata);

PROVIDE(__bss_start__ =  _sbss);
PROVIDE(__bss_end__ = _ebss);

PROVIDE(__StackTop = _sstack);

/* Stack for core 1; does not matter since we only use core 0 */
PROVIDE(__StackOneTop = _sstack);

/*
PROVIDE(__scratch_x_start__ = ORIGIN(SRAM8));
PROVIDE(__scratch_x_end__ = ORIGIN(SRAM8) + LENGTH(SRAM8));

PROVIDE(__scratch_y_start__ = ORIGIN(SRAM9));
PROVIDE(__scratch_y_end__ = ORIGIN(SRAM9) + LENGTH(SRAM9));
*/

SECTIONS
{

    /* Start and end symbols must be word-aligned */
    .scratch_x : {
        __scratch_x_start__ = .;
        *(.scratch_x.*)
        . = ALIGN(4);
        __scratch_x_end__ = .;

    } > SRAM4 AT > FLASH
    __scratch_x_source__ = LOADADDR(.scratch_x);

    .scratch_y : {
        __scratch_y_start__ = .;
        *(.scratch_y.*)
        . = ALIGN(4);
        __scratch_y_end__ = .;
    } > SRAM5 AT > FLASH
    __scratch_y_source__ = LOADADDR(.scratch_y);
}

