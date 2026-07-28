#![no_std]
#![allow(unused)] 

/* Custom print! and println! macros for Serial writing */

macro_rules! print {
    ($($arg:tt)*) => {
        {
            let mut text : heapless::String<256> = heapless::String::new();

            {
                use core::fmt::Write;
                if write!(&mut text, $($arg)*).is_err() {
                    // Ignore if write failed; probably because string is too long
                    // .expect("write! (inside print! macro) failed");
                }
            }

            // Use stdio_putchar function from pico_stdlib
            extern "C" { fn stdio_putchar_raw(c: i32); }

            for &c in text.as_bytes() {
                unsafe { stdio_putchar_raw(c as i32); }
            } 
        }
    };
}

macro_rules! println {
    ($($arg:tt)*) => {
        {
            print!($($arg)*);
            print!("\r\n");
        }
    }
}


// This function calls the pico-sdk irq functions to set and enable the interrupt handler
pub fn set_irq_handler_and_enable(irq_num : u32, handler : extern "C" fn() -> ()) {
    extern "C" {
        fn irq_set_exclusive_handler(num : u32, handler : extern "C" fn() -> ());
        fn irq_set_enabled(irq_num : u32);
    }

    unsafe {
        irq_set_exclusive_handler(irq_num, handler);
        irq_set_enabled(irq_num);
    }
}


// TODO possibly to not always use this panic handler? 
mod panic_print {

    #[panic_handler]
    fn panic(info: &core::panic::PanicInfo) -> ! {
            match info.location() {
                    Some(loc) => { println!("\r\n*** PANIC ***\r\n '{}' at {}:{}", info.message(), loc.file(), loc.line()); },
                    _ => { println!("\r\n*** PANIC ***\r\n '{}' (location unknown)", info.message()); }
            }

        #[cfg(target_arch = "riscv32")]
        unsafe {core::arch::asm!("ebreak")};

        loop{}
    }

    use core::ffi::{c_char, CStr};

    /*
     * A primitive wrapper function to be able to call panic! from C code
     * Declaration:
     * void panic_from_c(const char* file, unsigned line, const char *function);
     */
    #[no_mangle]
    extern "C" fn panic_from_c(file : *const c_char, line : usize, function : *const c_char) {
        let file_str = unsafe {CStr::from_ptr(file).to_str().unwrap()};
        let function_str = unsafe {CStr::from_ptr(function).to_str().unwrap()};

        panic!("At {}:{} in {}()", file_str, line, function_str); 
    }
}

