#![no_std]
#![allow(unused)] 

// Custom print! and println! macros for Serial writing

macro_rules! print {
    ($($arg:tt)*) => {
        {
            let mut text : heapless::String<256> = heapless::String::new();

            {
                use core::fmt::Write;
                write!(&mut text, $($arg)*).expect("write! (inside print! macro) failed");
            }


            for &c in text.as_bytes() {

                // Use stdio_putchar function from pico_stdlib
                extern "C" { fn stdio_putchar_raw(c: i32); }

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

    mod test {

    #[panic_handler]
    fn panic(info: &core::panic::PanicInfo) -> ! {
            match info.location() {
                    Some(loc) => { print!("Panic '{}' at file {} line {}", info.message(), loc.file(), loc.line()); },
                    _ => { print!("Panic '{}' (location unknown)", info.message()); }
            }

        #[cfg(target_arch = "riscv32")]
        unsafe {core::arch::asm!("ebreak")};

        loop{}
    }
}
}

