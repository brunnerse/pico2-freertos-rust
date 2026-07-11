/*
* Rust FreeRTOS example:  
* Start an Alarm ...
*/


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
use rp235x_hal::fugit::{MicrosDurationU32};
use rp235x_hal::timer::{Alarm};
use rp235x_hal as hal; 

use embedded_hal::digital::{OutputPin};
use embedded_hal::delay::{DelayNs};


use hal::gpio::{DynPinId, FunctionSioOutput, Pin, PullDown};


const XTAL_FREQ_HZ: u32 = 12_000_000u32;



// Use print! and println! macros from pico_sdk_utils, as well as the panic handler
#[macro_use]
pub mod pico_sdk_utils;




// TODO protect via Mutex?
static mut LED_PIN: Option<Pin<DynPinId, FunctionSioOutput, PullDown>> = None; 

// TODO protect via Mutex?
static mut ALARM : Option<hal::timer::Alarm0<hal::timer::CopyableTimer0>> = None;


// This function calls the pico-sdk irq functions to set and enable the interrupt handler
fn set_irq_handler_and_enable(irq_num : u32, handler : extern "C" fn() -> ()) {
    extern "C" {
        fn irq_set_exclusive_handler(num : u32, handler : extern "C" fn() -> ());
        fn irq_set_enabled(irq_num : u32);
    }

    unsafe {
        irq_set_exclusive_handler(irq_num, handler);
        irq_set_enabled(irq_num);
    }
}


#[no_mangle]
extern "C" fn alarm0_irq_handler() {
    print!("<Inside alarm0 ISR!>\r\n");
    if let Some(alarm) = unsafe {ALARM.as_mut()} {
        alarm.clear_interrupt();
        let _ = alarm.schedule(MicrosDurationU32::millis(2000));
    }
}


#[no_mangle]
extern "C" fn rust_ib_main()  {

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



    // Create alarm and configure it as a periodic interrupt
    // TODO get the IRQ number from somewhere
    // TODO link page of rp2350 reference
    set_irq_handler_and_enable(0, alarm0_irq_handler);

    let mut alarm0 = timer.alarm_0().expect("Failed to take timer alarm_0");
    alarm0.enable_interrupt();
    alarm0.schedule(MicrosDurationU32::secs(2)).expect("Failed to schedule alarm0");
    unsafe {
        ALARM = Some(alarm0);
    }


    // Start two FreeRTOS tasks
    println!("Creating tasks...");
    let _task1 = FR::Task::new().name("blink")
        .priority(FR::TaskPriority(2))
        .start(task_blink).unwrap();


    FreeRtosUtils::start_scheduler();
}


#[no_mangle]
extern "C" fn vApplicationTickHook() {

    let tick_count = FR::FreeRtosUtils::get_tick_count();
    println!("|Tick {tick_count}|");
}


fn task_blink(task : FR::Task) {

    let period = FR::Duration::ms(3000);
    let mut delay = FR::TaskDelay::new();

    let name = task.get_name().unwrap();

    loop {
        delay.delay_until(period);

        unsafe {LED_PIN.as_mut().unwrap().set_high();}

        println!("[Task {name}]: Active");

        FR::CurrentTask::delay(FR::Duration::ticks(1));
        unsafe {LED_PIN.as_mut().unwrap().set_low();}
    }

}

