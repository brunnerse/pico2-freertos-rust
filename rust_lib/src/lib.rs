#![crate_type = "staticlib"]
#![no_std]


// TODO For simplicity; remove later 
#![allow(static_mut_refs)]

// FreeRTOS stuff
use freertos_rust as FR;
use freertos_rust::FreeRtosUtils;

// Allocation stuff
extern crate alloc; 

#[global_allocator]
static GLOBAL  : FR::FreeRtosAllocator = FR::FreeRtosAllocator;



// HAL stuff
use rp235x_hal as hal; 

use embedded_hal::digital::{StatefulOutputPin};
use embedded_hal::delay::{DelayNs};

use hal::gpio::{DynPinId, FunctionSioOutput, Pin, PullDown};


const XTAL_FREQ_HZ: u32 = 12_000_000u32;


// Use print! and println! macros from pico_sdk_utils, as well as the panic handler
#[macro_use]
pub mod pico_sdk_utils;
//use crate::pico_sdk_utils;

pub fn lib_any() {

}


 


static mut LED_PIN: Option<Pin<DynPinId, FunctionSioOutput, PullDown>> = None; 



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
    println!("Creating task...");
    let _task1 = FR::Task::new().name("example")
        .priority(FR::TaskPriority(2))
        .start(task_example).unwrap();


    FreeRtosUtils::start_scheduler();
}


#[no_mangle]
extern "C" fn vApplicationTickHook() {

    let tick_count = FR::FreeRtosUtils::get_tick_count();
    print!("|Tick {tick_count}|\r\n");
}



fn task_example(task : FR::Task) {

    let name = task.get_name().unwrap();

    let period = FR::Duration::ms(3000);
    let mut delay = FR::TaskDelay::new();

    loop {
        delay.delay_until(period);
        print!("[Task {name}]: Running...\r\n");

        unsafe {LED_PIN.as_mut().unwrap().toggle();}
    }
}




