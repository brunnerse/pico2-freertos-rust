#![crate_type = "staticlib"]
#![no_std]


// TODO For simplicity; remove later 
#![allow(static_mut_refs)]

// FreeRTOS stuff
use freertos_rust as FR;
use freertos_rust::FreeRtosUtils;

// Allocation stuff
extern crate alloc; 
use alloc::boxed::Box;

#[global_allocator]
static GLOBAL  : FR::FreeRtosAllocator = FR::FreeRtosAllocator;



// HAL stuff
use rp235x_hal::fugit::{MicrosDurationU32};
use rp235x_hal::timer::{Alarm};
use rp235x_hal as hal; 

use embedded_hal::digital::{OutputPin, StatefulOutputPin};
use embedded_hal::delay::{DelayNs};


use hal::gpio::{DynPinId, FunctionSioOutput, Pin, PullDown};


const XTAL_FREQ_HZ: u32 = 12_000_000u32;



// For Serial writing
use core::fmt::Write;
use heapless::String;
 
// Use stdio_putchar function from pico_stdlib
extern "C" { 
/// cbindgen:no-export
fn stdio_putchar_raw(c: i32);
}

macro_rules! print {
    ($($arg:tt)*) => {


        let mut text : String<256> = String::new();
        write!(&mut text, $($arg)*).expect("write! (inside print! macro) failed");
        for &c in text.as_bytes() {
            unsafe { stdio_putchar_raw(c as i32); }
        } 
    };
}


static mut LED_PIN: Option<Pin<DynPinId, FunctionSioOutput, PullDown>> = None; 
static mut ALARM : Option<hal::timer::Alarm0<hal::timer::CopyableTimer0>> = None;



#[no_mangle]
extern "C" fn rust_lib_main()  {

    let mut pac = hal::pac::Peripherals::take().unwrap();

 
   // Set up the watchdog driver - needed by the clock setup code
    let mut watchdog = hal::Watchdog::new(pac.WATCHDOG);

    /* 
        Note: The pico-sdk already configured the clocks, 
        but it is probably easiest to simply do it again here
     */
    // Configure the clocks
    let clocks = hal::clocks::init_clocks_and_plls(
        XTAL_FREQ_HZ,
        pac.XOSC,
        pac.CLOCKS,
        pac.PLL_SYS,
        pac.PLL_USB,
        &mut pac.RESETS,
        &mut watchdog,
    )
    .unwrap();
 
  
    let mut timer = hal::Timer::new_timer0(pac.TIMER0, &mut pac.RESETS, &clocks);

    // Delay to allow for the usb stdio connection to set up
    timer.delay_ms(2000);



   // The single-cycle I/O block controls our GPIO pins
    let sio = hal::Sio::new(pac.SIO);

    // Set the pins up according to their function on this particular board
    let pins = hal::gpio::Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );



    let temp_led_pin = pins.gpio25.into_push_pull_output();
    unsafe {
        LED_PIN = Some(temp_led_pin.into_dyn_pin());
    }



    // Start two FreeRTOS tasks
    print!("Creating tasks...\r\n");
    let _task1 = FR::Task::new().name("blink")
        .priority(FR::TaskPriority(2))
        .start(task_blink).unwrap();

    let _task2 = FR::Task::new().name("watchdog")
        .priority(FR::TaskPriority(3))
        .start(task_watchdog).unwrap();

    FreeRtosUtils::start_scheduler();
}


#[no_mangle]
extern "C" fn vApplicationTickHook() {

    let tick_count = FR::FreeRtosUtils::get_tick_count();
    print!("|Tick {tick_count}|\r\n");
}

/* 
#[no_mangle]
extern "C" fn vApplicationIdleHook() {
//    print!(".");
}
*/

 
fn task_watchdog(task : FR::Task)
{
    // Set up watchdog to reset after 1s
    // TODO first check if system was reset due to watchdog and do a print accordingly
    /* 
    watchdog.start(1000_u32.millis()); // TODO max duration??

    let name = task.get_name().unwrap();

    loop {
        watchdog.feed();
        // TODO delay between feeds?
    }
    */
}


fn task_blink(task : FR::Task) {

    let period = FR::Duration::ms(1000);
    let mut delay = FR::TaskDelay::new();


    loop {
        delay.delay_until(period);

        unsafe {LED_PIN.as_mut().unwrap().set_high();}

        unsafe {LED_PIN.as_mut().unwrap().toggle();}
    }
}

// TODO put panic handler and print! in separate module/file 
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
        match info.location() {
                Some(loc) => { print!("Panic '{}' at file {} line {}", info.message(), loc.file(), loc.line()); },
                _ => { print!("Panic '{}' (location unknown)", info.message()); }
        }

    loop{}
}


